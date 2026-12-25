use iced::widget::{column, container, row};
use iced::*;

use crate::ui::components::current_play::CurrentPlay;
use crate::ui::components::music_list::{MusicList, MusicListMessage};
use crate::ui::components::time::{Time, TimeMessage};
use crate::ui::components::user_msg_panel::{UserMsg, UserMsgCommand, UserMsgMessage};
use crate::ui::config::AppConfig;
use crate::utils::music::{MusicItem, read_music_playlist};

#[derive(Debug)]
pub enum HomeMessage {
    MusicListPanelMessage(MusicListMessage),
    TimePanelMessage(TimeMessage),
    UserMsgPanelMessage(UserMsgMessage),
}

pub struct Home {
    user_msg_panel: UserMsg,
    music_list_panel: MusicList,
    time_panel: Time,
    current_play_panel: CurrentPlay,
}

impl Default for Home {
    fn default() -> Self {
        Self {
            user_msg_panel: UserMsg::new(),
            music_list_panel: MusicList::default(),
            time_panel: Time::default(),
            current_play_panel: CurrentPlay::default(),
        }
    }
}

impl Home {
    pub fn set_playlist(&mut self, playlist: Vec<MusicItem>) {
        self.music_list_panel = MusicList::new(playlist);
    }

    pub fn set_current_music(&mut self, music: &MusicItem) {
        self.current_play_panel.set_music(music);
    }

    pub fn set_play_state(&mut self, state: music_engine::PlaybackState) {
        self.current_play_panel.set_state(state);
    }

    pub fn set_position(&mut self, position: std::time::Duration) {
        self.current_play_panel.set_position(position);
    }

    pub fn set_duration(&mut self, duration: Option<std::time::Duration>) {
        self.current_play_panel.set_duration(duration);
    }

    pub fn subscription(&self) -> Subscription<HomeMessage> {
        Subscription::batch(vec![
            self.time_panel
                .subscription()
                .map(HomeMessage::TimePanelMessage),
        ])
    }

    pub fn update(&mut self, message: HomeMessage) -> Option<UserMsgCommand> {
        match message {
            HomeMessage::MusicListPanelMessage(msg) => match msg {
                MusicListMessage::SelectFolder => Some(UserMsgCommand::OpenFolderDialog),
                _ => {
                    self.music_list_panel.update(msg);
                    None
                }
            },

            HomeMessage::TimePanelMessage(msg) => {
                self.time_panel.update(msg);
                None
            }

            HomeMessage::UserMsgPanelMessage(msg) => self.user_msg_panel.update(msg),
        }
    }

    pub fn load_music_folder(&mut self) {
        let config = AppConfig::load();
        if let Some(folder) = &config.music_folder_path {
            let items = read_music_playlist(folder);
            self.music_list_panel = MusicList::new(items);
        }
    }

    pub fn view(&self) -> Element<'_, HomeMessage> {
        let music_list = container(
            self.music_list_panel
                .view()
                .map(HomeMessage::MusicListPanelMessage),
        )
        .width(Fill)
        .height(Length::FillPortion(1));

        let time = container(self.time_panel.view().map(HomeMessage::TimePanelMessage))
            .width(Fill)
            .height(Length::FillPortion(1));

        let current_play = container(self.current_play_panel.view())
            .width(Fill)
            .height(Length::FillPortion(2));

        let user_msg = container(
            self.user_msg_panel
                .view()
                .map(HomeMessage::UserMsgPanelMessage),
        )
        .width(Fill)
        .height(Length::FillPortion(2));

        let right = container(music_list)
            .width(Length::FillPortion(2))
            .height(Fill);

        let left = container(
            column![time, user_msg, current_play]
                .spacing(10.0)
                .width(Fill)
                .height(Fill),
        )
        .width(Length::FillPortion(1))
        .height(Fill);

        let page = row![left, right].padding(10.0).spacing(10.0);

        page.into()
    }
}
