use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, Stream, StreamConfig};

use crate::decoder::{AudioInfo, Decoder};
use crate::error::{MusicError, Result};
use crate::source::AudioSource;
use crate::waveform::WaveformWriter;

/// 播放缓冲区最多缓冲的 PCM 样本数（interleaved f32，约 4 秒立体声 44.1kHz）。
const BUFFER_MAX_SAMPLES: usize = 44100 * 2 * 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaybackState {
    Stopped,
    Playing,
    Paused,
}

impl From<PlaybackState> for u8 {
    fn from(s: PlaybackState) -> u8 {
        match s {
            PlaybackState::Stopped => 0,
            PlaybackState::Playing => 1,
            PlaybackState::Paused => 2,
        }
    }
}

impl From<u8> for PlaybackState {
    fn from(v: u8) -> Self {
        match v {
            1 => PlaybackState::Playing,
            2 => PlaybackState::Paused,
            _ => PlaybackState::Stopped,
        }
    }
}

/// 线程间共享的播放状态与数据缓冲。
struct Shared {
    decoder: Mutex<Option<Decoder>>,
    /// 已解码但尚未被 cpal 回调消费的 PCM 帧（interleaved f32）
    buffer: Mutex<Vec<f32>>,
    cond: Condvar,
    state: AtomicU8,
    sample_rate: u32,
    channels: u16,
    samples_played: AtomicU64,
}

/// 音乐播放器。基于 cpal 输出流 + symphonia 解码。
///
/// 使用示例：
/// ```no_run
/// use music_engine::{Player, AudioSource};
///
/// let mut player = Player::new()?;
/// player.load(AudioSource::from_path("music.mp3"))?;
/// player.play()?;
/// // ...
/// player.pause();
/// player.resume();
/// player.seek(std::time::Duration::from_secs(30));
/// let waveform = player.waveform(); // 可视化用
/// # Ok::<(), music_engine::MusicError>(())
/// ```
pub struct Player {
    shared: Arc<Shared>,
    stream: Option<Stream>,
    sample_rate: u32,
    channels: u16,
    decode_thread: Option<JoinHandle<()>>,
    stop_decode: Arc<AtomicBool>,
    waveform: WaveformWriter,
    loaded: bool,
}

impl Player {
    pub fn new() -> Result<Self> {
        Ok(Self {
            shared: Arc::new(Shared {
                decoder: Mutex::new(None),
                buffer: Mutex::new(Vec::new()),
                cond: Condvar::new(),
                state: AtomicU8::new(PlaybackState::Stopped as u8),
                sample_rate: 44100,
                channels: 2,
                samples_played: AtomicU64::new(0),
            }),
            stream: None,
            sample_rate: 44100,
            channels: 2,
            decode_thread: None,
            stop_decode: Arc::new(AtomicBool::new(false)),
            waveform: WaveformWriter::new(512, 44100),
            loaded: false,
        })
    }

    /// 加载音频源并打开 cpal 输出流（流初始处于暂停状态）。
    pub fn load(&mut self, source: AudioSource) -> Result<AudioInfo> {
        if self.loaded {
            return Err(MusicError::AlreadyLoaded);
        }

        let mut decoder = Decoder::from_source(source)?;
        let sample_rate = decoder.sample_rate();
        let channels = decoder.channels();
        let duration = decoder.info().duration.clone();

        let host = cpal::default_host();
        let device = host
            .default_output_device()
            .ok_or(MusicError::NoOutputDevice)?;
        let config = device
            .default_output_config()
            .map_err(|e| MusicError::Internal(e.to_string()))?;

        if config.sample_format() != SampleFormat::F32 {
            return Err(MusicError::UnsupportedSampleFormat(config.sample_format()));
        }

        let stream_config: StreamConfig = config.into();

        // 将解码器输出采样率重采样到声卡采样率，避免文件采样率与声卡不一致
        // 导致播放变快/变慢（慢放）或音高失真。
        decoder.set_output_sample_rate(stream_config.sample_rate);

        let new_shared = Arc::new(Shared {
            decoder: Mutex::new(Some(decoder)),
            buffer: Mutex::new(Vec::new()),
            cond: Condvar::new(),
            state: AtomicU8::new(PlaybackState::Stopped as u8),
            sample_rate,
            channels,
            samples_played: AtomicU64::new(0),
        });
        let shared = Arc::clone(&new_shared);
        let waveform = self.waveform.clone();

        let stream = device
            .build_output_stream(
                &stream_config,
                move |data: &mut [f32], _info: &cpal::OutputCallbackInfo| {
                    let mut buf = match shared.buffer.lock() {
                        Ok(g) => g,
                        Err(_) => return,
                    };
                    let needed = data.len();
                    let have = buf.len().min(needed);
                    data[..have].copy_from_slice(&buf[..have]);
                    if have < needed {
                        data[have..].fill(0.0);
                    }
                    buf.drain(..have);
                    drop(buf);

                    let frames = have as u64 / shared.channels as u64;
                    shared.samples_played.fetch_add(frames, Ordering::Release);

                    // 波形采样：本次块的混声峰值（0.0 ~ 1.0）
                    let peak = data.iter().map(|s| s.abs()).fold(0.0f32, f32::max);
                    waveform.push(peak);
                },
                move |err| {
                    eprintln!("cpal output stream error: {err}");
                },
                None,
            )
            .map_err(MusicError::StreamBuild)?;

        self.shared = new_shared;
        self.stream = Some(stream);
        self.sample_rate = sample_rate;
        self.channels = channels;
        self.waveform.set_sample_rate(sample_rate);
        self.loaded = true;

        Ok(AudioInfo {
            sample_rate,
            channels,
            duration,
        })
    }

    /// 开始/继续播放。
    pub fn play(&mut self) -> Result<()> {
        let cur = self.shared.state.load(Ordering::Acquire);
        if cur == PlaybackState::Playing as u8 {
            return Ok(());
        }
        self.shared
            .state
            .store(PlaybackState::Playing as u8, Ordering::Release);
        self.stream
            .as_ref()
            .ok_or(MusicError::NotLoaded)?
            .play()
            .map_err(|e| MusicError::StreamControl(e.to_string()))?;
        self.ensure_decode_thread();
        Ok(())
    }

    /// 暂停播放（解码线程继续运行并填满缓冲区，直到满为止）。
    pub fn pause(&mut self) -> Result<()> {
        self.shared
            .state
            .store(PlaybackState::Paused as u8, Ordering::Release);
        self.stream
            .as_ref()
            .ok_or(MusicError::NotLoaded)?
            .pause()
            .map_err(|e| MusicError::StreamControl(e.to_string()))?;
        Ok(())
    }

    /// 从暂停继续播放（等价于 play）。
    pub fn resume(&mut self) -> Result<()> {
        self.play()
    }

    /// 停止播放并停止解码线程。
    pub fn stop(&mut self) -> Result<()> {
        self.shared
            .state
            .store(PlaybackState::Stopped as u8, Ordering::Release);
        if let Some(s) = self.stream.as_ref() {
            let _ = s.pause();
        }
        self.stop_decode.store(true, Ordering::Release);
        self.shared.cond.notify_all();
        if let Some(h) = self.decode_thread.take() {
            let _ = h.join();
        }
        self.stop_decode.store(false, Ordering::Release);
        let mut buf = self.shared.buffer.lock().unwrap();
        buf.clear();
        self.shared.samples_played.store(0, Ordering::Release);
        Ok(())
    }

    /// Seek 到绝对时间。Seek 后缓冲区会被清空，解码器从新位置开始解码。
    pub fn seek(&mut self, duration: Duration) -> Result<()> {
        {
            let mut dec = self.shared.decoder.lock().unwrap();
            dec.as_mut().unwrap().seek(duration)?;
        }
        {
            let mut buf = self.shared.buffer.lock().unwrap();
            buf.clear();
        }
        // 将 samples_played 设为 seek 位置对应的样本数，这样 position()
        // 会返回正确的 seek 后位置，并继续累加，不会回到 0:00
        let frames = (duration.as_secs_f64()
            * self.shared.sample_rate as f64
            * self.shared.channels as f64) as u64;
        self.shared.samples_played.store(frames, Ordering::Release);
        self.shared.cond.notify_all();
        Ok(())
    }

    pub fn state(&self) -> PlaybackState {
        self.shared.state.load(Ordering::Acquire).into()
    }

    /// 当前播放位置（仅为估算，基于已送入声卡的样本数）。
    pub fn position(&self) -> Duration {
        let shared = &self.shared;
        let frames = shared.samples_played.load(Ordering::Acquire) / shared.channels as u64;
        let secs = frames as f64 / shared.sample_rate as f64;
        Duration::from_secs_f64(secs)
    }

    /// 总时长，未知时返回 None。
    pub fn duration(&self) -> Option<Duration> {
        self.shared
            .decoder
            .lock()
            .ok()
            .and_then(|g| g.as_ref().map(|d| d.info().duration.clone()))
            .flatten()
    }

    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    pub fn channels(&self) -> u16 {
        self.channels
    }

    /// 是否已加载音频源。
    pub fn is_loaded(&self) -> bool {
        self.loaded
    }

    /// 获取用于音频可视化的波形快照（振幅包络，0.0 ~ 1.0）。
    pub fn waveform(&self) -> crate::waveform::WaveformSnapshot {
        self.waveform.snapshot()
    }

    /// 确保后台解码线程在运行。
    fn ensure_decode_thread(&mut self) {
        if self.decode_thread.is_some() {
            return;
        }
        let shared = Arc::clone(&self.shared);
        let stop = Arc::clone(&self.stop_decode);

        let handle = std::thread::spawn(move || {
            loop {
                if stop.load(Ordering::Relaxed) {
                    return;
                }

                let frame = {
                    let mut dec = match shared.decoder.lock() {
                        Ok(g) => g,
                        Err(_) => return,
                    };
                    let dec = dec.as_mut().unwrap();
                    match dec.decode_frame() {
                        Ok(Some(f)) => f,
                        Ok(None) => {
                            // 文件结束
                            shared
                                .state
                                .store(PlaybackState::Stopped as u8, Ordering::Release);
                            return;
                        }
                        Err(e) => {
                            eprintln!("music_engine decode error: {e}");
                            shared
                                .state
                                .store(PlaybackState::Stopped as u8, Ordering::Release);
                            return;
                        }
                    }
                };

                let mut buf = match shared.buffer.lock() {
                    Ok(g) => g,
                    Err(_) => return,
                };
                while buf.len() + frame.len() > BUFFER_MAX_SAMPLES {
                    if stop.load(Ordering::Relaxed) {
                        return;
                    }
                    let (guard, _) = shared
                        .cond
                        .wait_timeout(buf, Duration::from_millis(10))
                        .unwrap();
                    buf = guard;
                }
                if stop.load(Ordering::Relaxed) {
                    return;
                }
                buf.extend_from_slice(&frame);
                drop(buf);
                shared.cond.notify_all();
            }
        });
        self.decode_thread = Some(handle);
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}
