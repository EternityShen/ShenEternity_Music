use iced::widget::stack;
use iced::*;

use kgmusic_api::{Song, source};

use super::pages::music_player::{MusicPlayerPage, MusicPlayerPageMessage};

#[derive(Debug)]
pub enum AppMessage {
    MusicPlayerPageMessage(MusicPlayerPageMessage),
}

pub struct App {
    music_api: source::MusicSource,
    music_player_page: MusicPlayerPage,
}

impl Default for App {
    fn default() -> Self {
        Self {
            music_api: source::MusicSource::new("./music_api").expect("音源api初始化失败"),
            music_player_page: MusicPlayerPage::default(),
        }
    }
}

impl App {
    async fn search(&self, str: &str) -> Vec<Song> {
        let result = self.music_api.search(str, 10);
        match result {
            Ok(songs) => songs,
            Err(_e) => {
                vec![]
            }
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
