use iced::widget::stack;
use iced::*;

use super::pages::about::{About, AboutMessage};
use super::pages::home::{Home, HomeMessage};
use super::pages::music_player::{MusicPlayerPage, MusicPlayerPageMessage};
use crate::player::{MusicPlayer as EnginePlayer, PlayerMessage};
use crate::ui::components::music_list::MusicListMessage;
use crate::ui::components::my_background::MyBackGround;
use crate::ui::components::user_msg_panel::{UserMsgCommand, UserMsgMessage};
use crate::ui::config::AppConfig;
use crate::utils::music::MusicItem;

#[derive(Default)]
enum Page {
    #[default]
    Home,
    MusicPlayer,
    About,
}

use iced::keyboard;

#[derive(Debug)]
pub enum AppMessage {
    MusicPlayerPageMessage(MusicPlayerPageMessage),
    HomePageMessage(HomeMessage),
    AboutMessage(AboutMessage),
    PlayerMessage(PlayerMessage),
    KeyPressed(window::Id, keyboard::Key),
    UserMsgCommand(UserMsgCommand),
    AvatarSelected(Option<std::path::PathBuf>),
}

pub struct App {
    page: Page,
    playlist: Vec<MusicItem>,
    current_music: Option<MusicItem>,
    current_music_index: Option<usize>,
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
            current_music_index: None,
            background: MyBackGround::default(),
            engine: EnginePlayer::default(),
            music_player_page: MusicPlayerPage::default(),
            about_page: About::default(),
            home_page: Home::default(),
        };

        let config = AppConfig::load();
        let music_folder = config.music_folder_path.as_deref().unwrap_or("~/Music");
        app.load_playlist(music_folder);
        app
    }

    pub fn subscription(&self) -> Subscription<AppMessage> {
        Subscription::batch(vec![
            self.home_page
                .subscription()
                .map(AppMessage::HomePageMessage),
            self.engine.subscription().map(AppMessage::PlayerMessage),
            iced::event::listen_with(|event, _status, id| {
                if let iced::Event::Keyboard(key_event) = event {
                    if let iced::keyboard::Event::KeyPressed { key, .. } = key_event {
                        Some(AppMessage::KeyPressed(id, key))
                    } else {
                        None
                    }
                } else {
                    None
                }
            }),
        ])
    }

    pub fn update(&mut self, message: AppMessage) -> Task<AppMessage> {
        match message {
            AppMessage::AboutMessage(msg) => {
                if let Err(e) = open::that_detached(msg.url()) {
                    println!("打开链接失败: {}", e);
                }
            }
            AppMessage::HomePageMessage(msg) => match msg {
                HomeMessage::MusicListPanelMessage(MusicListMessage::ItemSelected(id)) => {
                    if let Some(music) = self.playlist.get(id).cloned() {
                        self.current_music = Some(music.clone());
                        self.current_music_index = Some(id);
                        if !music.image.is_empty() {
                            self.background.set_image(music.image.clone());
                        } else {
                            self.background.reset_default();
                        }
                        if let Err(e) = self.engine.load(&music.path, music.duration) {
                            println!("加载音乐失败: {}", e);
                        }
                        if let Err(e) = self.engine.play() {
                            println!("播放音乐失败: {}", e);
                        }
                        self.music_player_page.set_music(music.clone());
                        self.music_player_page.set_state(self.engine.state());
                        self.music_player_page.set_duration(music.duration);

                        self.home_page.set_current_music(&music);
                        self.home_page.set_play_state(self.engine.state());
                        self.home_page.set_duration(music.duration);
                    }

                    self.home_page.update(HomeMessage::MusicListPanelMessage(
                        MusicListMessage::ItemSelected(id),
                    ));
                }
                HomeMessage::MusicListPanelMessage(MusicListMessage::SelectFolder) => {
                    // 打开文件管理器选择音乐文件夹
                    if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                        // 保存到配置
                        let mut config = AppConfig::load();
                        config.music_folder_path = Some(folder.to_string_lossy().to_string());
                        if let Err(e) = config.save() {
                            println!("保存配置失败: {}", e);
                        }

                        // 重新加载音乐列表
                        self.playlist = crate::utils::music::read_music_playlist(&folder);
                        self.home_page.load_music_folder();
                    }
                }
                HomeMessage::UserMsgPanelMessage(msg) => {
                    if let Some(cmd) = self.home_page.update(HomeMessage::UserMsgPanelMessage(msg))
                    {
                        match cmd {
                            UserMsgCommand::OpenFileDialog => {
                                // 打开文件管理器选择头像
                                if let Some(path) = rfd::FileDialog::new()
                                    .add_filter("图片文件", &["png", "jpg", "jpeg", "webp", "bmp"])
                                    .pick_file()
                                {
                                    self.home_page.update(HomeMessage::UserMsgPanelMessage(
                                        UserMsgMessage::AvatarSelected(Some(path)),
                                    ));
                                }
                            }
                            UserMsgCommand::OpenFolderDialog => {
                                // 打开文件管理器选择音乐文件夹
                                if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                                    // 保存到配置
                                    let mut config = AppConfig::load();
                                    config.music_folder_path =
                                        Some(folder.to_string_lossy().to_string());
                                    if let Err(e) = config.save() {
                                        println!("保存配置失败: {}", e);
                                    }

                                    // 重新加载音乐列表
                                    self.playlist =
                                        crate::utils::music::read_music_playlist(&folder);
                                    self.current_music = None;
                                    self.current_music_index = None;
                                    self.home_page.load_music_folder();
                                }
                            }
                        }
                    }
                }
                _ => {
                    self.home_page.update(msg);
                }
            },
            AppMessage::PlayerMessage(msg) => {
                match msg {
                    PlayerMessage::Tick => {
                        self.engine.tick();
                        self.music_player_page.set_state(self.engine.state());
                        self.music_player_page.set_position(self.engine.position());
                        self.music_player_page.set_duration(self.engine.duration());
                        if let Ok(data) = self.engine.waveform() {
                            let start = data.len().saturating_sub(40);
                            self.music_player_page
                                .set_rhythm_strip_data(data[start..].to_vec());
                        };

                        self.home_page.set_position(self.engine.position());
                        self.home_page.set_duration(self.engine.duration());
                        self.home_page.set_play_state(self.engine.state());

                        if let Some(dur) = self.engine.duration() {
                            let pos = self.engine.position();
                            if pos >= dur {
                                let play_mode = self.music_player_page.play_mode();
                                match play_mode {
                                crate::ui::components::widgets::play_mode::Mode::SingleCycle => {
                                    if let Err(e) = self.engine.stop() {
                                        println!("单曲循环 stop 失败: {}", e);
                                    }
                                    if let Err(e) = self.engine.seek(std::time::Duration::ZERO) {
                                        println!("单曲循环 seek 失败: {}", e);
                                    }
                                    if let Err(e) = self.engine.play() {
                                        println!("单曲循环播放失败: {}", e);
                                    }
                                    self.music_player_page
                                        .set_position(std::time::Duration::ZERO);
                                    self.home_page.set_position(std::time::Duration::ZERO);
                                }
                                crate::ui::components::widgets::play_mode::Mode::ListCycle => {
                                    let current_idx = self.current_music_index.unwrap_or(0);
                                    let new_idx = if current_idx + 1 < self.playlist.len() {
                                        current_idx + 1
                                    } else {
                                        0
                                    };
                                    if let Some(music) = self.playlist.get(new_idx).cloned() {
                                        self.current_music = Some(music.clone());
                                        self.current_music_index = Some(new_idx);
                                        if !music.image.is_empty() {
                                            self.background.set_image(music.image.clone());
                                        } else {
                                            self.background.reset_default();
                                        }
                                        if let Err(e) = self.engine.load(&music.path, music.duration) {
                                            println!("自动下一首加载失败: {}", e);
                                        }
                                        if let Err(e) = self.engine.play() {
                                            println!("自动下一首播放失败: {}", e);
                                        }
                                        self.music_player_page.set_music(music.clone());
                                        self.music_player_page.set_state(self.engine.state());
                                        self.music_player_page.set_duration(music.duration);

                                        self.home_page.set_current_music(&music);
                                        self.home_page.set_play_state(self.engine.state());
                                        self.home_page.set_duration(music.duration);
                                        self.home_page.set_position(std::time::Duration::ZERO);

                                        self.home_page.update(HomeMessage::MusicListPanelMessage(
                                                MusicListMessage::ItemSelected(new_idx),
                                        ));
                                    }
                                }
                            }
                            }
                        }
                    }
                    PlayerMessage::RhythmTick => {
                        self.music_player_page.tick_rhythm_strip();
                    }
                }
            }
            AppMessage::MusicPlayerPageMessage(msg) => match msg {
                MusicPlayerPageMessage::TogglePlayPause => {
                    if let Err(e) = self.engine.toggle_play_pause() {
                        println!("切换播放状态失败: {}", e);
                    }
                    self.music_player_page.set_state(self.engine.state());
                    self.home_page.set_play_state(self.engine.state());
                }
                MusicPlayerPageMessage::ProgressBar(msg) => {
                    if let Some(seek_secs) = self
                        .music_player_page
                        .update(MusicPlayerPageMessage::ProgressBar(msg))
                    {
                        if let Err(e) = self
                            .engine
                            .seek(std::time::Duration::from_secs_f64(seek_secs as f64))
                        {
                            println!("Seek 失败: {}", e);
                        }
                    }
                }
                MusicPlayerPageMessage::PlayMode(msg) => {
                    if let Some(seek_secs) = self
                        .music_player_page
                        .update(MusicPlayerPageMessage::PlayMode(msg))
                    {
                        if let Err(e) = self
                            .engine
                            .seek(std::time::Duration::from_secs_f64(seek_secs as f64))
                        {
                            println!("Seek 失败: {}", e);
                        }
                    }
                }
            },
            AppMessage::UserMsgCommand(_) => {}
            AppMessage::AvatarSelected(_) => {}
            AppMessage::KeyPressed(window_id, key) => {
                use iced::keyboard::key::Named;
                match key {
                    keyboard::Key::Named(Named::ArrowLeft) => {
                        self.page = match self.page {
                            Page::Home => Page::About,
                            Page::MusicPlayer => Page::Home,
                            Page::About => Page::MusicPlayer,
                        };
                    }
                    keyboard::Key::Named(Named::ArrowRight) => {
                        self.page = match self.page {
                            Page::Home => Page::MusicPlayer,
                            Page::MusicPlayer => Page::About,
                            Page::About => Page::Home,
                        };
                    }
                    keyboard::Key::Named(Named::Space) => {
                        // 如果没有选中任何歌曲，默认播放首首
                        if self.current_music_index.is_none() {
                            if let Some(music) = self.playlist.first().cloned() {
                                self.current_music = Some(music.clone());
                                self.current_music_index = Some(0);
                                if !music.image.is_empty() {
                                    self.background.set_image(music.image.clone());
                                } else {
                                    self.background.reset_default();
                                }
                                if let Err(e) = self.engine.load(&music.path, music.duration) {
                                    println!("加载音乐失败: {}", e);
                                }
                                if let Err(e) = self.engine.play() {
                                    println!("播放音乐失败: {}", e);
                                }
                                self.music_player_page.set_music(music.clone());
                                self.music_player_page.set_state(self.engine.state());
                                self.music_player_page.set_duration(music.duration);

                                self.home_page.set_current_music(&music);
                                self.home_page.set_play_state(self.engine.state());
                                self.home_page.set_duration(music.duration);

                                self.home_page.update(HomeMessage::MusicListPanelMessage(
                                    MusicListMessage::ItemSelected(0),
                                ));
                            }
                        } else if self.engine.is_playing() {
                            if let Err(e) = self.engine.pause() {
                                println!("暂停失败: {}", e);
                            }
                            self.home_page.set_play_state(self.engine.state());
                        } else {
                            if let Err(e) = self.engine.play() {
                                println!("播放失败: {}", e);
                            }
                            self.home_page.set_play_state(self.engine.state());
                        }
                    }
                    keyboard::Key::Character(c) => match c.as_str() {
                        "h" | "H" => {
                            let new_idx = match self.current_music_index {
                                Some(idx) if idx > 0 => idx - 1,
                                _ => 0,
                            };
                            if let Some(music) = self.playlist.get(new_idx).cloned() {
                                self.current_music = Some(music.clone());
                                self.current_music_index = Some(new_idx);
                                if !music.image.is_empty() {
                                    self.background.set_image(music.image.clone());
                                } else {
                                    self.background.reset_default();
                                }
                                if let Err(e) = self.engine.load(&music.path, music.duration) {
                                    println!("加载音乐失败: {}", e);
                                }
                                if let Err(e) = self.engine.play() {
                                    println!("播放音乐失败: {}", e);
                                }
                                self.music_player_page.set_music(music.clone());
                                self.music_player_page.set_state(self.engine.state());
                                self.music_player_page.set_duration(music.duration);

                                self.home_page.set_current_music(&music);
                                self.home_page.set_play_state(self.engine.state());
                                self.home_page.set_duration(music.duration);

                                self.home_page.update(HomeMessage::MusicListPanelMessage(
                                    MusicListMessage::ItemSelected(new_idx),
                                ));
                            }
                        }
                        "l" | "L" => {
                            let new_idx = match self.current_music_index {
                                Some(idx) => idx + 1,
                                None => 0,
                            };
                            if let Some(music) = self.playlist.get(new_idx).cloned() {
                                self.current_music = Some(music.clone());
                                self.current_music_index = Some(new_idx);
                                if !music.image.is_empty() {
                                    self.background.set_image(music.image.clone());
                                } else {
                                    self.background.reset_default();
                                }
                                if let Err(e) = self.engine.load(&music.path, music.duration) {
                                    println!("加载音乐失败: {}", e);
                                }
                                if let Err(e) = self.engine.play() {
                                    println!("播放音乐失败: {}", e);
                                }
                                self.music_player_page.set_music(music.clone());
                                self.music_player_page.set_state(self.engine.state());
                                self.music_player_page.set_duration(music.duration);

                                self.home_page.set_current_music(&music);
                                self.home_page.set_play_state(self.engine.state());
                                self.home_page.set_duration(music.duration);

                                self.home_page.update(HomeMessage::MusicListPanelMessage(
                                    MusicListMessage::ItemSelected(new_idx),
                                ));
                            }
                        }
                        // O: 切换全屏 / 窗口模式
                        "o" | "O" => {
                            return window::mode(window_id).map(Some).and_then(
                                move |current_mode| {
                                    let next_mode = match current_mode {
                                        window::Mode::Fullscreen => window::Mode::Windowed,
                                        _ => window::Mode::Fullscreen,
                                    };
                                    window::set_mode(window_id, next_mode)
                                },
                            );
                        }
                        // A: 后退5秒
                        "a" | "A" => {
                            if let Err(e) = self.engine.seek_offset(-5.0) {
                                println!("后退失败: {}", e);
                            }
                            self.music_player_page.set_position(self.engine.position());
                            self.home_page.set_position(self.engine.position());
                        }
                        // D: 前进5秒
                        "d" | "D" => {
                            if let Err(e) = self.engine.seek_offset(5.0) {
                                println!("前进失败: {}", e);
                            }
                            self.music_player_page.set_position(self.engine.position());
                            self.home_page.set_position(self.engine.position());
                        }
                        _ => {}
                    },
                    _ => {}
                }
            }
        }
        Task::none()
    }

    pub fn view(&self) -> Element<'_, AppMessage> {
        let page = match self.page {
            Page::Home => self.home_page.view().map(AppMessage::HomePageMessage),
            Page::MusicPlayer => self
                .music_player_page
                .view()
                .map(AppMessage::MusicPlayerPageMessage),
            Page::About => self.about_page.view().map(AppMessage::AboutMessage),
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
    let icon_bytes = include_bytes!("../../assets/icon.png");
    let icon = iced::window::icon::from_file_data(icon_bytes, None).ok();

    let mut settings = iced::window::Settings::default();
    settings.icon = icon;

    if let Err(e) = application(App::new, App::update, App::view)
        .subscription(App::subscription)
        .title("ShenEternityMusic")
        .window(settings)
        .run()
    {
        println!("应用程序运行失败: {}", e);
    }
}
