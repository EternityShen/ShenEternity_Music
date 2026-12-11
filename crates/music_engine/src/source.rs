use std::path::{Path, PathBuf};

use crate::error::{MusicError, Result};
use symphonia::core::io::MediaSource as SymMediaSource;

/// 任何实现 `Read + Seek + Send + Sync` 的类型都可以作为音频源。
///
/// 此 trait 是 symphonia `MediaSource` 的子 trait，可直接传给 symphonia 解码器。
pub trait MediaSource: SymMediaSource + 'static {}
impl<T: SymMediaSource + 'static> MediaSource for T {}

/// 音频数据来源：磁盘文件、内存字节，或任意可读可寻的 reader。
pub enum AudioSource {
    /// 本地文件路径
    File(PathBuf),
    /// 内存中的音频字节（例如从网络下载后的 `Vec<u8>`）
    Bytes(Vec<u8>),
    /// 自定义 reader（需 `Read + Seek + Send + Sync + 'static`）
    Custom(Box<dyn MediaSource>),
}

impl AudioSource {
    /// 从磁盘文件创建音频源。
    pub fn from_path<P: AsRef<Path>>(path: P) -> Self {
        Self::File(path.as_ref().to_path_buf())
    }

    /// 从内存字节创建音频源（例如 `reqwest` 下载后的 `Vec<u8>`）。
    pub fn from_bytes(bytes: impl Into<Vec<u8>>) -> Self {
        Self::Bytes(bytes.into())
    }

    /// 从 `&[u8]` 切片创建音频源（会拷贝一份到内存）。
    pub fn from_slice(bytes: &[u8]) -> Self {
        Self::Bytes(bytes.to_vec())
    }

    /// 从任意 `Read + Seek` reader 创建音频源。
    pub fn from_reader<R: SymMediaSource + 'static>(reader: R) -> Self {
        Self::Custom(Box::new(reader))
    }

    /// 打开为 trait 对象，交给解码器读取。
    pub fn open(self) -> Result<Box<dyn MediaSource>> {
        match self {
            AudioSource::File(path) => {
                let file = std::fs::File::open(&path).map_err(|e| MusicError::Io(e))?;
                Ok(Box::new(file))
            }
            AudioSource::Bytes(bytes) => Ok(Box::new(std::io::Cursor::new(bytes))),
            AudioSource::Custom(reader) => Ok(reader),
        }
    }
}
