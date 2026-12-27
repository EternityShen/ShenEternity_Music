use iced::Subscription;
use iced::time::{self, Duration as IcedDuration};
use music_engine::{AudioSource, PlaybackState, Player};
use std::path::Path;
use std::time::{Duration as StdDuration, Instant};

#[derive(Debug, Clone)]
pub enum PlayerMessage {
    Tick,
    RhythmTick,
}

pub struct MusicPlayer {
    inner: Option<Player>,
    state: PlaybackState,
    /// 基于墙上时钟的播放位置，不依赖 cpal 回调的 samples_played，
    /// 避免解码缓冲区 + cpal 输出缓冲区导致的 8~10 秒滞后。
    position: StdDuration,
    /// 播放开始时刻（用于墙上时钟计算）
    play_start: Option<Instant>,
    /// 播放开始时的位置（seek 后更新）
    play_start_position: StdDuration,
    duration: Option<StdDuration>,
}

impl MusicPlayer {
    pub fn new() -> Result<Self, String> {
        match Player::new() {
            Ok(inner) => Ok(Self {
                inner: Some(inner),
                state: PlaybackState::Stopped,
                position: StdDuration::ZERO,
                play_start: None,
                play_start_position: StdDuration::ZERO,
                duration: None,
            }),
            Err(e) => Err(format!("music_engine init failed: {e}")),
        }
    }

    pub fn disabled() -> Self {
        Self {
            inner: None,
            state: PlaybackState::Stopped,
            position: StdDuration::ZERO,
            play_start: None,
            play_start_position: StdDuration::ZERO,
            duration: None,
        }
    }

    pub fn load(&mut self, path: &Path, duration: Option<StdDuration>) -> Result<(), String> {
        let mut new_player = Player::new().map_err(|e| e.to_string())?;
        new_player
            .load(AudioSource::from_path(path))
            .map_err(|e| e.to_string())?;
        self.inner = Some(new_player);
        self.state = PlaybackState::Stopped;
        self.position = StdDuration::ZERO;
        self.play_start = None;
        self.play_start_position = StdDuration::ZERO;
        self.duration = duration;
        Ok(())
    }

    pub fn play(&mut self) -> Result<(), String> {
        let Some(player) = &mut self.inner else {
            return Err("player not available".into());
        };
        player.play().map_err(|e| e.to_string())?;
        self.state = PlaybackState::Playing;
        // 记录墙上时钟，用于后续位置计算
        self.play_start = Some(Instant::now());
        self.play_start_position = self.position;
        Ok(())
    }

    pub fn pause(&mut self) -> Result<(), String> {
        let Some(player) = &mut self.inner else {
            return Err("player not available".into());
        };
        player.pause().map_err(|e| e.to_string())?;
        self.state = PlaybackState::Paused;
        // 暂停时将当前墙上时钟位置固化，避免继续累加
        self.position = self.compute_position();
        self.play_start = None;
        self.play_start_position = self.position;
        Ok(())
    }

    pub fn resume(&mut self) -> Result<(), String> {
        let Some(player) = &mut self.inner else {
            return Err("player not available".into());
        };
        player.resume().map_err(|e| e.to_string())?;
        self.state = PlaybackState::Playing;
        self.play_start = Some(Instant::now());
        self.play_start_position = self.position;
        Ok(())
    }

    pub fn seek(&mut self, duration: StdDuration) -> Result<(), String> {
        let Some(player) = &mut self.inner else {
            return Err("player not available".into());
        };
        player.seek(duration).map_err(|e| e.to_string())?;
        self.position = duration;
        self.play_start_position = duration;
        if self.state == PlaybackState::Playing {
            self.play_start = Some(Instant::now());
        } else {
            self.play_start = None;
        }
        Ok(())
    }

    /// 相对 Seek：向前或向后跳转指定秒数
    pub fn seek_offset(&mut self, offset_seconds: f64) -> Result<(), String> {
        let current = self.position().as_secs_f64();
        let new_pos = (current + offset_seconds).max(0.0);
        self.seek(StdDuration::from_secs_f64(new_pos))
    }

    pub fn stop(&mut self) -> Result<(), String> {
        let Some(player) = &mut self.inner else {
            return Err("player not available".into());
        };
        player.stop().map_err(|e| e.to_string())?;
        self.state = PlaybackState::Stopped;
        self.position = StdDuration::ZERO;
        self.play_start = None;
        self.play_start_position = StdDuration::ZERO;
        Ok(())
    }

    pub fn waveform(&self) -> Result<Vec<f32>, String> {
        let Some(player) = &self.inner else {
            return Err("player not available".into());
        };

        let data = player.waveform();
        Ok(data.samples)
    }

    pub fn toggle_play_pause(&mut self) -> Result<(), String> {
        match self.state {
            PlaybackState::Playing => self.pause(),
            PlaybackState::Paused => self.resume(),
            PlaybackState::Stopped => self.play(),
        }
    }

    /// 基于墙上时钟计算当前播放位置。
    fn compute_position(&self) -> StdDuration {
        match self.play_start {
            Some(start) => {
                let elapsed = start.elapsed();
                self.play_start_position + elapsed
            }
            None => self.play_start_position,
        }
    }

    pub fn state(&self) -> PlaybackState {
        self.state
    }

    pub fn position(&self) -> StdDuration {
        self.compute_position()
    }

    pub fn duration(&self) -> Option<StdDuration> {
        self.duration
    }

    pub fn is_playing(&self) -> bool {
        self.state == PlaybackState::Playing
    }

    pub fn subscription(&self) -> Subscription<PlayerMessage> {
        Subscription::batch(vec![
            time::every(IcedDuration::from_millis(100)).map(|_| PlayerMessage::Tick),
            time::every(IcedDuration::from_millis(50)).map(|_| PlayerMessage::RhythmTick),
        ])
    }

    /// 每帧 tick 调用，仅同步播放状态（位置已由墙上时钟计算）。
    pub fn tick(&mut self) {
        if let Some(player) = &self.inner {
            self.state = player.state();
            // 位置由 compute_position() 实时计算，不再依赖 player.position()
            if self.duration.is_none() {
                self.duration = player.duration();
            }
        }
    }
}

impl Default for MusicPlayer {
    fn default() -> Self {
        match Self::new() {
            Ok(p) => p,
            Err(e) => {
                eprintln!("{e}");
                Self::disabled()
            }
        }
    }
}
