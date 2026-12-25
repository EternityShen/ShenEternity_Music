use iced::widget::stack;
use iced::*;

use super::pages::about::{About, AboutMessage};
use super::pages::home::{Home, HomeMessage};
use super::pages::music_player::{MusicPlayerPage, MusicPlayerPageMessage};
use crate::player::{MusicPlayer as EnginePlayer, PlayerMessage};
use crate::ui::components::music_list::MusicListMessage;
use crate::ui::components::my_background::MyBackGround;
use crate::utils::music::MusicItem;

#[derive(Default)]
enum Page {
    #[default]
    Home,
    MusicPlayer,
    About,
}

#[derive(Debug)]
pub enum AppMessage {
    MusicPlayerPageMessage(MusicPlayerPageMessage),
    AboutPageMessage(AboutMessage),
    HomePageMessage(HomeMessage),
    PlayerMessage(PlayerMessage),
}

pub struct App {
    page: Page,
    playlist: Vec<MusicItem>,
    current_music: Option<MusicItem>,
    background: MyBackGround,
    engine: EnginePlayer,
    music_player_page: MusicPlayerPage,
    about_page: About,
    home_page: Home,
}

impl App {
    pub fn new() -> Self {
        let mut app = Self {
            page: Page::default(),
            playlist: Vec::new(),
            current_music: None,
            background: MyBackGround::default(),
            engine: EnginePlayer::default(),
            music_player_page: MusicPlayerPage::default(),
            about_page: About::default(),
            home_page: Home::default(),
        };
        app.load_playlist("/home/shen/Music");
        app
    }

    pub fn subscription(&self) -> Subscription<AppMessage> {
        Subscription::batch(vec![
            self.home_page
                .subscription()
                .map(AppMessage::HomePageMessage),
            self.engine.subscription().map(AppMessage::PlayerMessage),
        ])
    }

    pub fn update(&mut self, message: AppMessage) {
        match message {
            AppMessage::HomePageMessage(msg) => match msg {
                HomeMessage::MusicListPanelMessage(MusicListMessage::ItemSelected(id)) => {
                    if let Some(music) = self.playlist.get(id).cloned() {
                        self.current_music = Some(music.clone());
                        if !music.image.is_empty() {
                            self.background.set_image(music.image.clone());
                        } else {
                            self.background.reset_default();
                        }
                        let _ = self.engine.load(&music.path, music.duration);
                        let _ = self.engine.play();
                        self.music_player_page.set_music(music.clone());
                        self.music_player_page.set_state(self.engine.state());
                        self.music_player_page.set_duration(music.duration);

                        self.home_page.set_current_music(&music);
                        self.home_page.set_play_state(self.engine.state());
                        self.home_page.set_duration(music.duration);
                    }
                }
                _ => {
                    self.home_page.update(msg);
                }
            },
            AppMessage::PlayerMessage(PlayerMessage::Tick) => {
                self.engine.tick();
                self.music_player_page.set_state(self.engine.state());
                self.music_player_page.set_position(self.engine.position());
                self.music_player_page.set_duration(self.engine.duration());

                self.home_page.set_position(self.engine.position());
                self.home_page.set_duration(self.engine.duration());
                self.home_page.set_play_state(self.engine.state());
            }
            AppMessage::MusicPlayerPageMessage(msg) => match msg {
                MusicPlayerPageMessage::TogglePlayPause => {
                    let _ = self.engine.toggle_play_pause();
                    self.music_player_page.set_state(self.engine.state());
                }
            },
            AppMessage::AboutPageMessage(_) => {}
        }
    }

    pub fn view(&self) -> Element<'_, AppMessage> {
        let page = match self.page {
            Page::Home => self.home_page.view().map(AppMessage::HomePageMessage),
            Page::MusicPlayer => self
                .music_player_page
                .view()
                .map(AppMessage::MusicPlayerPageMessage),
            Page::About => self.about_page.view().map(AppMessage::AboutPageMessage),
        };

        let background = self.background.view::<AppMessage>();
        stack!(background, page).into()
    }

    pub fn playlist(&self) -> &Vec<MusicItem> {
        &self.playlist
    }

    pub fn current_music(&self) -> Option<&MusicItem> {
        self.current_music.as_ref()
    }

    pub fn load_playlist(&mut self, dir: impl AsRef<std::path::Path>) {
        self.playlist = crate::utils::music::read_music_playlist(dir);
        self.home_page.set_playlist(self.playlist.clone());
    }
}

pub fn run_app() {
    application(App::new, App::update, App::view)
        .subscription(App::subscription)
        .run()
        .expect("ShenEternityMusic运行失败")
}
