use iced::widget::stack;
use iced::*;

use super::pages::about::{About, AboutMessage};
use super::pages::home::{Home, HomeMessage};
use super::pages::music_player::{MusicPlayer, MusicPlayerMessage};

#[derive(Default)]
enum Page {
    #[default]
    Home,
    MusicPlayer,
    About,
}

#[derive(Debug)]
pub enum AppMessage {
    MusicPlayerPageMessage(MusicPlayerMessage),
    AboutPageMessage(AboutMessage),
    HomePageMessage(HomeMessage),
}

#[derive(Default)]
pub struct App {
    page: Page,
    music_player_page: MusicPlayer,
    about_page: About,
    home_page: Home,
}

impl App {
    pub fn subscription(&self) -> Subscription<AppMessage> {
        Subscription::batch(vec![
            self.home_page
                .subscription()
                .map(AppMessage::HomePageMessage),
        ])
    }

    pub fn update(&mut self, message: AppMessage) {
        match message {
            AppMessage::HomePageMessage(msg) => {
                self.home_page.update(msg);
            }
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
        stack!(page).into()
    }
}

pub fn run_app() {
    application(App::default, App::update, App::view)
        .subscription(App::subscription)
        .run()
        .expect("ShenEternityMusic运行失败")
}
