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

/// 将任意采样格式的 `AudioBuffer` 转成 interleaved f32 PCM（-1.0 ~ 1.0）。
fn audio_buffer_to_f32<T: Sample + Copy>(buf: &AudioBuffer<T>, conv: impl Fn(T) -> f32) -> Vec<f32> {
    let frames = buf.frames();
    let planes = buf.num_planes();
    let mut out = Vec::with_capacity(frames * planes);
    for i in 0..frames {
        for p in 0..planes {
            if let Some(ch) = buf.plane(p) {
                out.push(conv(ch[i]));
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
