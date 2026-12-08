use iced::widget::stack;
use iced::*;

use super::pages::music_player::{MusicPlayerPage, MusicPlayerPageMessage};

#[derive(Debug)]
pub enum AppMessage {
    MusicPlayerPageMessage(MusicPlayerPageMessage),
}

pub struct App {
    music_player_page: MusicPlayerPage,
}

impl Default for App {
    fn default() -> Self {
        Self {
            music_player_page: MusicPlayerPage::default(),
        }
    }
}

impl App {
    pub fn update(&mut self, message: AppMessage) -> Task<AppMessage> {
        match message {
            AppMessage::MusicPlayerPageMessage(msg) => {
                return self
                    .music_player_page
                    .update(msg)
                    .map(AppMessage::MusicPlayerPageMessage);
            }
        }
    }

    pub fn view(&self) -> Element<'_, AppMessage> {
        stack!(
            self.music_player_page
                .view()
                .map(AppMessage::MusicPlayerPageMessage)
        )
        .into()
    }
}

pub fn run_app() {
    application(App::default, App::update, App::view)
        .run()
        .expect("App运行失败");
}
