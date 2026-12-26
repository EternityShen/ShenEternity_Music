use std::time::Duration;

use symphonia::core::audio::{Audio, AudioBuffer, GenericAudioBufferRef};
use symphonia::core::codecs::audio::{AudioDecoder, AudioDecoderOptions};
use symphonia::core::codecs::CodecParameters;
use symphonia::core::formats::{FormatOptions, FormatReader, SeekMode, SeekTo, TrackType};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::formats::probe::Hint;
use symphonia::core::units::Time;
use symphonia::core::meta::RawValue;
use symphonia::core::audio::sample::{i24, Sample};
use symphonia::default::{get_codecs, get_probe};

use crate::error::{MusicError, Result};
use crate::source::AudioSource;

/// 解码后音频的基本信息。
#[derive(Debug, Clone)]
pub struct AudioInfo {
    pub sample_rate: u32,
    pub channels: u16,
    /// 总时长（部分格式/流媒体可能无法获取，则为 `None`）
    pub duration: Option<Duration>,
}

/// 单次解码返回的一帧 PCM 数据（interleaved f32，float 范围 -1.0 ~ 1.0）。
pub type DecodedFrame = Vec<f32>;

/// 线性插值重采样：将按 `from_rate` 采样率的 interleaved PCM 重采样到 `to_rate`，
/// 保持交错（interleaved）布局。
fn resample_linear(samples: &[f32], from_rate: u32, to_rate: u32, channels: usize) -> Vec<f32> {
    if from_rate == to_rate || samples.is_empty() {
        return samples.to_vec();
    }
    let ratio = from_rate as f64 / to_rate as f64;
    let frames = samples.len() / channels;
    if frames == 0 {
        return Vec::new();
    }
    let out_frames = ((frames as f64 - 1.0) / ratio).ceil() as usize + 1;
    let mut out = Vec::with_capacity(out_frames * channels);
    for i in 0..out_frames {
        let pos = i as f64 * ratio;
        let idx0 = pos as usize;
        if idx0 >= frames - 1 {
            // 边界：复制最后一帧填充剩余
            for c in 0..channels {
                out.push(samples[(frames - 1) * channels + c]);
            }
            break;
        }
        let idx1 = idx0 + 1;
        let frac = pos - idx0 as f64;
        for c in 0..channels {
            let v0 = samples[idx0 * channels + c] as f64;
            let v1 = samples[idx1 * channels + c] as f64;
            out.push((v0 + (v1 - v0) * frac) as f32);
        }
    }
    out
}

/// 将任意采样格式的 `AudioBuffer` 转成 interleaved f32 PCM（-1.0 ~ 1.0）。
fn audio_buffer_to_f32<T: Sample + Copy>(buf: &AudioBuffer<T>, conv: impl Fn(T) -> f32) -> Vec<f32> {
    let frames = buf.frames();
    let planes = buf.num_planes();
    let mut out = Vec::with_capacity(frames * planes.max(2));

    if planes <= 1 {
        // 交错（interleaved）布局：plane(0) 包含全部声道交错数据，
        // 直接整体复制，避免只取前 frames 个样本导致声道数据丢失。
        if let Some(ch) = buf.plane(0) {
            out.extend(ch.iter().copied().map(&conv));
        }
    } else {
        // 非交错（planar）布局：每个声道一个 plane，按帧交错输出。
        for i in 0..frames {
            for p in 0..planes {
                if let Some(ch) = buf.plane(p) {
                    out.push(conv(ch[i]));
                }
            }
        }
    }

    out
}

/// 基于 symphonia 的音频解码器。
///
/// 负责把 `AudioSource` 解码成 `f32` PCM 帧，并支持按时间 Seek。
pub struct Decoder {
    format: Box<dyn FormatReader>,
    track_id: u32,
    decoder: Box<dyn AudioDecoder>,
    info: AudioInfo,
    /// 目标输出采样率。若与文件原始采样率不同，`decode_frame` 会自动做线性重采样。
    target_sample_rate: Option<u32>,
}

impl Decoder {
    /// 从音频源打开并准备解码。
    pub fn from_source(source: AudioSource) -> Result<Self> {
        let source = source.open()?;
        let mss = MediaSourceStream::new(source, Default::default());

        let hint = Hint::new();
        let probe = get_probe();
        let mut format = probe
            .probe(
                &hint,
                mss,
                FormatOptions::default(),
                MetadataOptions::default(),
            )
            .map_err(MusicError::Symphonia)?;

        let track = format
            .default_track(TrackType::Audio)
            .ok_or(MusicError::NoTrackFound)?;
        let track_id = track.id;
        let codec_params = track
            .codec_params
            .as_ref()
            .ok_or_else(|| MusicError::Internal("track has no codec params".into()))?;

        let params = match codec_params {
            CodecParameters::Audio(params) => params,
            _ => return Err(MusicError::Internal("track is not an audio track".into())),
        };

        let sample_rate = params
            .sample_rate
            .ok_or_else(|| MusicError::Internal("missing sample rate".into()))?;
        let channels = params
            .channels
            .as_ref()
            .map(|layout| layout.count() as u16)
            .unwrap_or(1);

        let registry = get_codecs();
        let registered = registry
            .get_audio_decoder(params.codec)
            .ok_or_else(|| MusicError::Internal(format!("no decoder for codec {:?}", params.codec)))?;
        let decoder = (registered.factory)(params, &AudioDecoderOptions::default())
            .map_err(MusicError::Symphonia)?;

        // 时长从容器元资料的 duration 标签中获取
        let duration = format.metadata().current().and_then(|rev| {
            rev.media.tags.iter().find_map(|tag| {
                let key = tag.raw.key.to_lowercase();
                if key == "duration" || key == "length" || key == "tlen" {
                    match &tag.raw.value {
                        RawValue::UnsignedInt(secs) => Some(Duration::from_secs(*secs)),
                        RawValue::SignedInt(secs) if *secs > 0 => {
                            Some(Duration::from_secs(*secs as u64))
                        }
                        RawValue::Float(secs) => Some(Duration::from_secs_f64(*secs)),
                        RawValue::String(s) => {
                            s.trim().parse::<f64>().ok().map(Duration::from_secs_f64)
                        }
                        _ => None,
                    }
                } else {
                    None
                }
            })
        });

        Ok(Self {
            format,
            track_id,
            decoder,
            info: AudioInfo {
                sample_rate,
                channels,
                duration,
            },
            target_sample_rate: None,
        })
    }

    pub fn info(&self) -> &AudioInfo {
        &self.info
    }

    pub fn sample_rate(&self) -> u32 {
        self.info.sample_rate
    }

    pub fn channels(&self) -> u16 {
        self.info.channels
    }

    /// 设置输出采样率。若与文件原始采样率不同，`decode_frame` 会自动做线性重采样。
    pub fn set_output_sample_rate(&mut self, rate: u32) {
        self.target_sample_rate = Some(rate);
    }

    /// 解码下一帧 PCM（interleaved f32）。文件结束返回 `Ok(None)`。
    pub fn decode_frame(&mut self) -> Result<Option<DecodedFrame>> {
        loop {
            let packet = match self.format.next_packet() {
                Ok(Some(packet)) => packet,
                Ok(None) => return Ok(None),
                Err(e) => return Err(MusicError::Symphonia(e)),
            };

            if packet.track_id != self.track_id {
                continue;
            }

            let buf = self.decoder.decode(&packet).map_err(MusicError::Symphonia)?;

            // 将任意采样格式（F32/F64/S16/S24/S32）统一转成 interleaved f32 PCM
            let samples = match buf {
                GenericAudioBufferRef::F32(buf) => audio_buffer_to_f32(buf, |s| s),
                GenericAudioBufferRef::F64(buf) => audio_buffer_to_f32(buf, |s| s as f32),
                GenericAudioBufferRef::S16(buf) => {
                    let scale = i16::MAX as f32;
                    audio_buffer_to_f32(buf, |s| s as f32 / scale)
                }
                GenericAudioBufferRef::S32(buf) => {
                    let scale = i32::MAX as f32;
                    audio_buffer_to_f32(buf, |s| s as f32 / scale)
                }
                GenericAudioBufferRef::S24(buf) => {
                    let scale = i24::MAX.0 as f32;
                    audio_buffer_to_f32(buf, |s| s.0 as f32 / scale)
                }
                // symphonia 还可能产出 U8/S8/U24/U32 等极少见格式，暂不处理：
                _ => Vec::new(),
            };

            // 若设置了目标采样率且与文件原始采样率不同，做线性重采样，
            // 避免采样率不匹配导致播放变快/变慢（慢放）或音高失真。
            let mut samples = samples;
            if let Some(target) = self.target_sample_rate {
                if target != self.info.sample_rate {
                    let channels = self.info.channels as usize;
                    samples = resample_linear(&samples, self.info.sample_rate, target, channels);
                }
            }

            if !samples.is_empty() {
                return Ok(Some(samples));
            }

            if !samples.is_empty() {
                return Ok(Some(samples));
            }
        }
    }

    /// 按绝对时间 Seek。Seek 后会重置解码器内部状态；已解码但未播放的
    /// 数据需由上层（Player）自行丢弃。
    pub fn seek(&mut self, duration: Duration) -> Result<()> {
        let secs = duration.as_secs_f64();
        let time = Time::try_from_secs_f64(secs)
            .ok_or_else(|| MusicError::InvalidPosition(format!("{secs} seconds")))?;
        self.format
            .seek(SeekMode::Accurate, SeekTo::Time { time, track_id: None })
            .map_err(MusicError::Symphonia)?;
        self.decoder.reset();
        Ok(())
    }
}
