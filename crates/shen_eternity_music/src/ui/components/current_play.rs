use iced::widget::{column, container, image, text};
use iced::*;

use crate::ui::styles;

const TEXTCOLOR: Color = Color {
    r: 0.8,
    g: 0.4,
    b: 0.6,
    a: 0.9,
};

pub struct CurrentPlay {
    image: image::Handle,
    title: String,
    artist: String,
    album: String,
    is_playing: bool,
    position: std::time::Duration,
    duration: Option<std::time::Duration>,
}

impl Default for CurrentPlay {
    fn default() -> Self {
        Self {
            image: image::Handle::from_bytes(include_bytes!("../../../assets/icon.png").to_vec()),
            title: "ShenEternity".to_string(),
            artist: "Shen".to_string(),
            album: "Eternity".to_string(),
            is_playing: false,
            position: std::time::Duration::ZERO,
            duration: None,
        }
    }
}

impl CurrentPlay {
    pub fn new(image: image::Handle, title: String, artist: String, album: String) -> Self {
        Self {
            image,
            title,
            artist,
            album,
            is_playing: false,
            position: std::time::Duration::ZERO,
            duration: None,
        }
    }

    pub fn set_music(&mut self, music: &crate::utils::music::MusicItem) {
        if !music.image.is_empty() {
            self.image = image::Handle::from_bytes(music.image.clone());
        }
        self.title = music.title.clone();
        self.artist = music.artist.clone();
        self.album = music.album.clone();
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

    pub fn view<Message: 'static>(&self) -> Element<'_, Message> {
        let image = image(self.image.clone())
            .width(260.0)
            .height(260.0)
            .border_radius(30.0);

        let title = text(&self.title).size(34.0).color(TEXTCOLOR);
        let artist = text(&self.artist).size(26.0).color(TEXTCOLOR);
        let album = text(&self.album).size(24.0).color(TEXTCOLOR);

        let info = column![title, artist, album].spacing(4.0).align_x(Center);

        let time_text = format!(
            "{}:{:02} / {}",
            self.position.as_secs() / 60,
            self.position.as_secs() % 60,
            self.duration
                .map(|d| format!("{}:{:02}", d.as_secs() / 60, d.as_secs() % 60))
                .unwrap_or_else(|| "--:--".into())
        );
        let time = text(time_text).size(12.0).color(TEXTCOLOR);

        let content = column![image, info, time]
            .spacing(10.0)
            .align_x(Alignment::Center);

        container(content)
            .style(styles::container::panel)
            .align_y(Center)
            .align_x(Center)
            .width(Fill)
            .height(Fill)
            .into()
    }
}
