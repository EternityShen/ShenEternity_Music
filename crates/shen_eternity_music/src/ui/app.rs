use iced::widget::{Space, button, column, container, row, text};
use iced::{Alignment, Background, Border, Element, Length, Shadow, Task, Theme};

use kgmusic_api::{Song, source};

use super::components::music_list::MusicListMessage;
use super::components::search_bar::SearchBarMessage;
use super::pages::about::{AboutPage, AboutPageMessage};
use super::pages::music_player::{MusicPlayerPage, MusicPlayerPageMessage};
use super::pages::songs_list::{SongsListPage, SongsListPageMessage};

/// 当前页面枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CurrentPage {
    SongsList,
    MusicPlayer,
    About,
}

/// App 消息
#[derive(Debug, Clone)]
pub enum AppMessage {
    MusicPlayerPageMessage(MusicPlayerPageMessage),
    SongsListPageMessage(SongsListPageMessage),
    AboutPageMessage(AboutPageMessage),
    /// 切换页面
    SwitchPage(CurrentPage),
}

impl AppMessage {
    /// Returns `true` if the app message is [`SongsListPageMessage`].
    ///
    /// [`SongsListPageMessage`]: AppMessage::SongsListPageMessage
    #[must_use]
    pub fn is_songs_list_page_message(&self) -> bool {
        matches!(self, Self::SongsListPageMessage(..))
    }
}

/// App 状态
pub struct App {
    music_api: source::MusicSource,
    music_player_page: MusicPlayerPage,
    songs_list_page: SongsListPage,
    about_page: AboutPage,
    current_page: CurrentPage,
}

impl Default for App {
    fn default() -> Self {
        let music_api = source::MusicSource::new("./music_api").expect("音源api初始化失败");

        Self {
            music_player_page: MusicPlayerPage::default(),
            songs_list_page: SongsListPage::default(),
            about_page: AboutPage::default(),
            current_page: CurrentPage::SongsList,
            music_api,
        }
    }
}

fn search(api: source::MusicSource, str: String) -> Vec<Song> {
    let result = api.search(&str, 10);
    match result {
        Ok(songs) => songs,
        Err(_e) => {
            vec![]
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
            AppMessage::SongsListPageMessage(msg) => match msg {
                SongsListPageMessage::SearchBarMessage(msg) => match msg {
                    SearchBarMessage::SearchPressed => {
                        let search_value = self.songs_list_page.search_bar.take_value();
                        let api = self.music_api.clone();
                        Task::perform(async move { search(api, search_value) }, |songs| {
                            AppMessage::SongsListPageMessage(
                                SongsListPageMessage::MusicListMessage(
                                    MusicListMessage::UpdateSongList(songs),
                                ),
                            )
                        })
                    }
                    SearchBarMessage::InputChanged(msg) => {
                        self.songs_list_page
                            .update(SongsListPageMessage::SearchBarMessage(
                                SearchBarMessage::InputChanged(msg),
                            ));
                        Task::none()
                    }
                },
                SongsListPageMessage::MusicListMessage(msg) => {
                    self.songs_list_page
                        .update(SongsListPageMessage::MusicListMessage(msg));
                    Task::none()
                }
            },
            AppMessage::AboutPageMessage(msg) => {
                return self
                    .about_page
                    .update(msg)
                    .map(AppMessage::AboutPageMessage);
            }
            AppMessage::SwitchPage(page) => {
                self.current_page = page;
                Task::none()
            }
        }
    }

    pub fn view(&self) -> Element<'_, AppMessage> {
        let current_page_view = match self.current_page {
            CurrentPage::SongsList => self
                .songs_list_page
                .view()
                .map(AppMessage::SongsListPageMessage),
            CurrentPage::MusicPlayer => self
                .music_player_page
                .view()
                .map(AppMessage::MusicPlayerPageMessage),
            CurrentPage::About => self.about_page.view().map(AppMessage::AboutPageMessage),
        };

        let nav_bar = self.nav_bar();

        column![nav_bar, current_page_view,].into()
    }

    /// 活跃按钮样式
    fn active_button_style(theme: &Theme, _status: button::Status) -> button::Style {
        let palette = theme.extended_palette();
        button::Style {
            background: Some(Background::Color(palette.primary.base.color)),
            text_color: palette.primary.base.text,
            border: Border::default().rounded(8),
            shadow: Shadow::default(),
            snap: false,
        }
    }

    /// 非活跃按钮样式
    fn inactive_button_style(theme: &Theme, _status: button::Status) -> button::Style {
        let palette = theme.extended_palette();
        button::Style {
            background: Some(Background::Color(palette.background.weak.color)),
            text_color: palette.background.strong.text,
            border: Border::default()
                .color(palette.primary.strong.color)
                .width(1)
                .rounded(8),
            shadow: Shadow::default(),
            snap: false,
        }
    }

    /// 导航栏容器样式
    fn nav_container_style(theme: &Theme) -> container::Style {
        let palette = theme.extended_palette();
        container::Style {
            background: Some(Background::Color(palette.background.base.color)),
            border: Border::default()
                .color(palette.primary.strong.color)
                .width(1),
            ..Default::default()
        }
    }

    /// 创建导航按钮
    fn nav_button<'a>(
        &self,
        label: &'a str,
        page: CurrentPage,
        is_active: bool,
    ) -> Element<'a, AppMessage> {
        let btn = button(text(label).size(16))
            .on_press(AppMessage::SwitchPage(page))
            .padding([10, 20]);

        let btn = if is_active {
            btn.style(Self::active_button_style)
        } else {
            btn.style(Self::inactive_button_style)
        };

        btn.into()
    }

    /// 导航栏
    fn nav_bar(&self) -> Element<'_, AppMessage> {
        container(
            row![
                self.nav_button(
                    "歌单",
                    CurrentPage::SongsList,
                    self.current_page == CurrentPage::SongsList
                ),
                Space::new().width(10),
                self.nav_button(
                    "播放器",
                    CurrentPage::MusicPlayer,
                    self.current_page == CurrentPage::MusicPlayer
                ),
                Space::new().width(10),
                self.nav_button(
                    "关于",
                    CurrentPage::About,
                    self.current_page == CurrentPage::About
                ),
            ]
            .align_y(Alignment::Center)
            .padding([10, 20]),
        )
        .width(Length::Fill)
        .style(Self::nav_container_style)
        .into()
    }
}

pub fn run_app() {
    iced::application(|| (App::default(), Task::none()), App::update, App::view)
        .run()
        .expect("App运行失败");
}
