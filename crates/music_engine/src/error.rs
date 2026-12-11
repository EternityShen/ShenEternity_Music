use std::io;
use std::path::PathBuf;

/// music_engine 所有可恢复/不可恢复错误的统一枚举。
#[derive(Debug, thiserror::Error)]
pub enum MusicError {
    #[error("no default output audio device found")]
    NoOutputDevice,
    #[error("unsupported output stream config: {0}")]
    UnsupportedStreamConfig(String),
    #[error("cpal stream error: {0}")]
    StreamBuild(#[from] cpal::BuildStreamError),
    #[error("cpal stream play/pause error: {0}")]
    StreamControl(String),
    #[error("symphonia error: {0}")]
    Symphonia(#[from] symphonia::core::errors::Error),
    #[error("io error: {0}")]
    Io(#[from] io::Error),
    #[error("the audio source is not seekable: {0:?}")]
    NotSeekable(PathBuf),
    #[error("no audio track found in the source")]
    NoTrackFound,
    #[error("unsupported sample format: {0:?}")]
    UnsupportedSampleFormat(cpal::SampleFormat),
    #[error("player is not loaded with any source")]
    NotLoaded,
    #[error("already loaded with a source, call stop() or create a new player")]
    AlreadyLoaded,
    #[error("invalid seek position: {0}")]
    InvalidPosition(String),
    #[error("internal: {0}")]
    Internal(String),
}

pub type Result<T> = std::result::Result<T, MusicError>;
