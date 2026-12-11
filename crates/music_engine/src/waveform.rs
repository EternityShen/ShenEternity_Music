use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Mutex;

/// 最近一段时间的音频波形快照（振幅包络，每个点取值 0.0 ~ 1.0）。
#[derive(Debug, Clone)]
pub struct WaveformSnapshot {
    /// 归一化后的振幅样本，长度等于 `points`
    pub samples: Vec<f32>,
    pub sample_rate: u32,
    /// 采样点数
    pub points: usize,
}

/// 固定容量的波形峰值环形缓冲，由 cpal 回调线程写入，由 UI 线程读取。
#[derive(Debug)]
pub struct WaveformRing {
    ring: Vec<f32>,
    write_pos: usize,
    filled: usize,
}

impl WaveformRing {
    pub fn new(capacity: usize) -> Self {
        Self {
            ring: vec![0.0; capacity],
            write_pos: 0,
            filled: 0,
        }
    }

    /// 写入一个峰值（0.0 ~ 1.0）。
    pub fn push(&mut self, peak: f32) {
        let peak = peak.clamp(0.0, 1.0);
        self.ring[self.write_pos] = peak;
        self.write_pos = (self.write_pos + 1) % self.ring.len();
        self.filled = self.filled.min(self.ring.len() - 1) + 1;
    }

    /// 导出当前快照，长度固定为 `capacity`，最旧的数据在开头，最新的在末尾。
    pub fn snapshot(&self) -> Vec<f32> {
        let cap = self.ring.len();
        let mut out = vec![0.0; cap];
        let n = self.filled.min(cap);
        if n == 0 {
            return out;
        }
        // 最旧的未读数据位于 (write_pos - filled) 处，环绕后取最旧到最新
        let start = (self.write_pos + cap - n) % cap;
        for i in 0..n {
            out[i] = self.ring[(start + i) % cap];
        }
        out
    }
}

/// 全局波形写入句柄，可跨线程 clone。
pub struct WaveformWriter {
    inner: std::sync::Arc<Mutex<WaveformRing>>,
    sample_rate: AtomicU32,
}

impl Clone for WaveformWriter {
    fn clone(&self) -> Self {
        Self {
            inner: std::sync::Arc::clone(&self.inner),
            sample_rate: AtomicU32::new(self.sample_rate.load(Ordering::Relaxed)),
        }
    }
}

impl std::fmt::Debug for WaveformWriter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WaveformWriter")
            .field("inner", &self.inner)
            .field("sample_rate", &self.sample_rate.load(Ordering::Relaxed))
            .finish()
    }
}

impl WaveformWriter {
    pub fn new(capacity: usize, sample_rate: u32) -> Self {
        Self {
            inner: std::sync::Arc::new(Mutex::new(WaveformRing::new(capacity))),
            sample_rate: AtomicU32::new(sample_rate),
        }
    }

    pub fn push(&self, peak: f32) {
        if let Ok(mut ring) = self.inner.lock() {
            ring.push(peak);
        }
    }

    pub fn snapshot(&self) -> WaveformSnapshot {
        let samples = self
            .inner
            .lock()
            .map(|ring| ring.snapshot())
            .unwrap_or_default();
        let points = samples.len();
        WaveformSnapshot {
            samples,
            sample_rate: self.sample_rate.load(Ordering::Relaxed),
            points,
        }
    }

    pub fn set_sample_rate(&self, rate: u32) {
        self.sample_rate.store(rate, Ordering::Relaxed);
    }
}

impl Default for WaveformWriter {
    fn default() -> Self {
        Self::new(512, 44100)
    }
}
