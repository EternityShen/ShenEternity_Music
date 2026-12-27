use iced::widget::{column, container, image, row, space, stack, text};
use iced::*;

use crate::ui::components::widgets::lyrics::Lyrics;
use crate::ui::components::widgets::play_mode::{PlayMode, PlayModeMessage};
use crate::ui::components::widgets::porgres_bar::{ProgressBar, ProgressBarMessage};
use crate::ui::components::widgets::rhythm_strip::RhythmStrip;
use crate::utils::music::MusicItem;

#[derive(Debug, Clone)]
pub enum MusicPlayerPageMessage {
    TogglePlayPause,
    ProgressBar(ProgressBarMessage),
    PlayMode(PlayModeMessage),
}

pub struct MusicPlayerPage {
    progress_bar: ProgressBar,
    lyrics: Lyrics,
    play_mode: PlayMode,
    rhythm_strip: RhythmStrip,
    current_music: Option<MusicItem>,
    cached_image: Option<iced::widget::image::Handle>,
    is_playing: bool,
    position: std::time::Duration,
    duration: Option<std::time::Duration>,
}

impl MusicPlayerPage {
    pub fn play_mode(&self) -> crate::ui::components::widgets::play_mode::Mode {
        self.play_mode.mode()
    }
}

impl Default for MusicPlayerPage {
    fn default() -> Self {
        Self {
            progress_bar: ProgressBar::new(),
            lyrics: Lyrics::new(),
            play_mode: PlayMode::default(),
            rhythm_strip: RhythmStrip::default(),
            current_music: None,
            cached_image: None,
            is_playing: false,
            position: std::time::Duration::ZERO,
            duration: None,
        }
    }
}

impl MusicPlayerPage {
    pub fn set_music(&mut self, music: MusicItem) {
        self.current_music = Some(music.clone());
        self.lyrics.set_lyrics(music.lyrics.clone());
        if !music.image.is_empty() {
            self.cached_image = Some(iced::widget::image::Handle::from_bytes(music.image));
        } else {
            self.cached_image = Some(iced::widget::image::Handle::from_bytes(
                include_bytes!("../../../assets/icon.png").to_vec(),
            ));
        }
        if let Some(d) = self.duration {
            self.progress_bar.set_all_value(d.as_secs_f64() as f32);
        }
    }

    pub fn set_state(&mut self, state: music_engine::PlaybackState) {
        self.is_playing = state == music_engine::PlaybackState::Playing;
    }

    pub fn set_position(&mut self, position: std::time::Duration) {
        self.position = position;
        self.progress_bar
            .set_slider_value(position.as_secs_f64() as f32);
        self.lyrics.set_position(position);
    }

    pub fn set_duration(&mut self, duration: Option<std::time::Duration>) {
        self.duration = duration;
        if let Some(d) = duration {
            self.progress_bar.set_all_value(d.as_secs_f64() as f32);
        }
    }

    pub fn set_rhythm_strip_data(&mut self, data: Vec<f32>) {
        self.rhythm_strip.set_data(data);
    }

    pub fn tick_rhythm_strip(&mut self) {
        self.rhythm_strip.tick();
    }

    pub fn update(&mut self, message: MusicPlayerPageMessage) -> Option<f32> {
        match message {
            MusicPlayerPageMessage::TogglePlayPause => None,
            MusicPlayerPageMessage::ProgressBar(msg) => {
                if let Some(seek_value) = self.progress_bar.update(msg) {
                    self.position = std::time::Duration::from_secs_f64(seek_value as f64);
                    self.lyrics.set_position(self.position);
                    Some(seek_value)
                } else {
                    None
                }
            }
            MusicPlayerPageMessage::PlayMode(msg) => {
                match msg {
                    PlayModeMessage::List => {
                        self.play_mode
                            .set_mode(crate::ui::components::widgets::play_mode::Mode::ListCycle);
                    }
                    PlayModeMessage::Cycle => {
                        self.play_mode
                            .set_mode(crate::ui::components::widgets::play_mode::Mode::SingleCycle);
                    }
                }
                None
            }
        }
    }

    pub fn view(&self) -> Element<'_, MusicPlayerPageMessage> {
        let left = match &self.current_music {
            Some(m) => {
                let img = if let Some(handle) = &self.cached_image {
                    image(handle.clone())
                        .width(300.0)
                        .height(300.0)
                        .border_radius(20.0)
                } else {
                    image(image::Handle::from_bytes(
                        include_bytes!("../../../assets/icon.png").to_vec(),
                    ))
                    .width(300.0)
                    .height(300.0)
                    .border_radius(20.0)
                };

                let title = text(&m.title).size(35.0).color(Color {
                    r: 0.8,
                    g: 0.4,
                    b: 0.5,
                    a: 1.0,
                });
                let artist = text(&m.artist).size(26.0).color(Color {
                    r: 0.8,
                    g: 0.4,
                    b: 0.5,
                    a: 1.0,
                });

                column![
                    img,
                    title,
                    artist,
                    self.progress_bar
                        .view()
                        .map(MusicPlayerPageMessage::ProgressBar),
                    self.play_mode.view().map(MusicPlayerPageMessage::PlayMode)
                ]
                .spacing(15.0)
                .align_x(Alignment::Center)
                .width(Length::FillPortion(1))
            }
            None => column![text("未选择歌曲").size(24.0).color(Color {
                r: 0.8,
                g: 0.4,
                b: 0.5,
                a: 1.0,
            })]
            .spacing(35.0)
            .align_x(Alignment::Center)
            .width(Length::FillPortion(1)),
        };

        let right = column![self.lyrics.view()].align_x(Center);

        let content = row![left, right]
            .spacing(30.0)
            .padding(30.0)
            .align_y(Center)
            .width(Length::Fill)
            .height(Length::Fill);

        let rhythm_strip = column![
            space::vertical().height(FillPortion(2)),
            container(self.rhythm_strip.view())
                .width(Fill)
                .height(FillPortion(1))
                .align_x(Center)
                .align_y(Bottom)
        ]
        .width(Fill)
        .height(Fill)
        .align_x(Center);

        stack!(content, rhythm_strip).into()
    }
}
