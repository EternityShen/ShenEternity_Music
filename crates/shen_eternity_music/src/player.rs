use iced::time::{self, Duration as IcedDuration};
use iced::Subscription;
use music_engine::{AudioSource, Player, PlaybackState};
use std::path::Path;
use std::time::Duration as StdDuration;

#[derive(Debug, Clone)]
pub enum PlayerMessage {
    Tick,
}

pub struct MusicPlayer {
    inner: Option<Player>,
    state: PlaybackState,
    position: StdDuration,
    duration: Option<StdDuration>,
}

impl MusicPlayer {
    pub fn new() -> Result<Self, String> {
        match Player::new() {
            Ok(inner) => Ok(Self {
                inner: Some(inner),
                state: PlaybackState::Stopped,
                position: StdDuration::ZERO,
                duration: None,
            }),
            Err(e) => Err(format!("music_engine init failed: {e}")),
        }
    }

    /// 创建一个不可用的播放器（cpal 初始化失败时降级）。
    pub fn disabled() -> Self {
        Self {
            inner: None,
            state: PlaybackState::Stopped,
            position: StdDuration::ZERO,
            duration: None,
        }
    }

    /// 加载歌曲。`duration` 由外部（如 lofty 解析的文件元数据）提供，避免依赖
    /// music_engine 内部可能不准确的 duration。
    pub fn load(&mut self, path: &Path, duration: Option<StdDuration>) -> Result<(), String> {
        // music_engine::Player::load 只能调用一次（第二次返回 AlreadyLoaded），
        // 且内部的 cpal stream 回调绑定的是初次 load 时的共享状态。
        // 切歌时必须创建全新的 Player 实例，这样 stream 才会重新绑定到新的解码器。
        let mut new_player = Player::new().map_err(|e| e.to_string())?;
        new_player
            .load(AudioSource::from_path(path))
            .map_err(|e| e.to_string())?;
        self.inner = Some(new_player);
        self.state = PlaybackState::Stopped;
        self.position = StdDuration::ZERO;
        self.duration = duration;
        Ok(())
    }

    pub fn play(&mut self) -> Result<(), String> {
        let Some(player) = &mut self.inner else {
            return Err("player not available".into());
        };
        player.play().map_err(|e| e.to_string())?;
        self.state = player.state();
        Ok(())
    }

    pub fn pause(&mut self) -> Result<(), String> {
        let Some(player) = &mut self.inner else {
            return Err("player not available".into());
        };
        player.pause().map_err(|e| e.to_string())?;
        self.state = player.state();
        Ok(())
    }

    pub fn resume(&mut self) -> Result<(), String> {
        let Some(player) = &mut self.inner else {
            return Err("player not available".into());
        };
        player.resume().map_err(|e| e.to_string())?;
        self.state = player.state();
        Ok(())
    }

    pub fn stop(&mut self) -> Result<(), String> {
        let Some(player) = &mut self.inner else {
            return Err("player not available".into());
        };
        player.stop().map_err(|e| e.to_string())?;
        self.state = PlaybackState::Stopped;
        self.position = StdDuration::ZERO;
        Ok(())
    }

    pub fn toggle_play_pause(&mut self) -> Result<(), String> {
        match self.state {
            PlaybackState::Playing => self.pause(),
            PlaybackState::Paused => self.resume(),
            PlaybackState::Stopped => self.play(),
        }
    }

    pub fn state(&self) -> PlaybackState {
        self.state
    }

    pub fn position(&self) -> StdDuration {
        self.position
    }

    pub fn duration(&self) -> Option<StdDuration> {
        self.duration
    }

    pub fn is_playing(&self) -> bool {
        self.state == PlaybackState::Playing
    }

    pub fn subscription(&self) -> Subscription<PlayerMessage> {
        time::every(IcedDuration::from_millis(500)).map(|_| PlayerMessage::Tick)
    }

    /// 从引擎同步最新状态（每帧 tick 调用）。
    pub fn tick(&mut self) {
        if let Some(player) = &self.inner {
            self.state = player.state();
            self.position = player.position();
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
