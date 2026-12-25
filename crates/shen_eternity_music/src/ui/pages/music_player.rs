use iced::widget::{button, column, container, text};
use iced::{
    Alignment, Color, Element, Length,
};

use crate::utils::music::MusicItem;

#[derive(Debug, Clone)]
pub enum MusicPlayerPageMessage {
    TogglePlayPause,
}

pub struct MusicPlayerPage {
    current_music: Option<MusicItem>,
    is_playing: bool,
    position: std::time::Duration,
    duration: Option<std::time::Duration>,
}

impl Default for MusicPlayerPage {
    fn default() -> Self {
        Self {
            current_music: None,
            is_playing: false,
            position: std::time::Duration::ZERO,
            duration: None,
        }
    }
}

impl MusicPlayerPage {
    pub fn set_music(&mut self, music: MusicItem) {
        self.current_music = Some(music);
    }

    pub fn set_state(&mut self, state: music_engine::PlaybackState) {
        self.is_playing = state == music_engine::PlaybackState::Playing;
    }

    pub fn set_position(&mut self, position: std::time::Duration) {
        self.position = position;
    }

    pub fn set_duration(&mut self, duration: Option<std::time::Duration>) {
        self.duration = duration;
    }

    pub fn update(&mut self, message: MusicPlayerPageMessage) {
        match message {
            MusicPlayerPageMessage::TogglePlayPause => {}
        }
    }

    pub fn view(&self) -> Element<'_, MusicPlayerPageMessage> {
        let title = match &self.current_music {
            Some(m) => text(&m.title).size(28.0),
            None => text("未选择歌曲").size(28.0),
        };

        let artist = match &self.current_music {
            Some(m) if !m.artist.is_empty() => text(&m.artist).size(16.0).color(Color::from_rgb(0.6, 0.6, 0.6)),
            _ => text("").size(16.0),
        };

        let album = match &self.current_music {
            Some(m) if !m.album.is_empty() => text(&m.album).size(16.0).color(Color::from_rgb(0.6, 0.6, 0.6)),
            _ => text("").size(16.0),
        };

        let play_pause_text = if self.is_playing { "暂停" } else { "播放" };
        let play_pause_btn = button(text(play_pause_text).size(18.0))
            .on_press(MusicPlayerPageMessage::TogglePlayPause)
            .padding(16.0)
            .width(Length::Fixed(120.0));

        let time_text = format!(
            "{}:{:02} / {}",
            self.position.as_secs() / 60,
            self.position.as_secs() % 60,
            self.duration
                .map(|d| format!("{}:{:02}", d.as_secs() / 60, d.as_secs() % 60))
                .unwrap_or_else(|| "--:--".into())
        );
        let time = text(time_text).size(14.0).color(Color::from_rgb(0.6, 0.6, 0.6));

        let content = column![title, artist, album, time, play_pause_btn]
            .spacing(12.0)
            .align_x(Alignment::Center);

        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Alignment::Center)
            .align_y(Alignment::Center)
            .into()
    }
}
