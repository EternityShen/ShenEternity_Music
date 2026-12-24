use iced::widget::{column, container, row, space, stack};
use iced::*;

use crate::ui::components::current_play::{CurrentPlay, CurrentPlaylMessage};
use crate::ui::components::current_play_list::{CurrentPlayList, CurrentPlaylistMessage};
use crate::ui::components::music_list::{MusicList, MusicListMessage};
use crate::ui::components::my_background::MyBackGround;
use crate::ui::components::time::{Time, TimeMessage};
use crate::ui::components::user_msg_panel::UserMsg;

#[derive(Debug)]
pub enum HomeMessage {
    CurrentPlayPanelMessage(CurrentPlaylistMessage),
    MusicListPanelMessage(MusicListMessage),
    TimePanelMessage(TimeMessage),
    CurrentPlayMessage(CurrentPlaylMessage),
}

#[derive(Default)]
pub struct Home {
    background: MyBackGround,
    user_msg_panel: UserMsg,
    current_play_list_panel: CurrentPlayList,
    music_list_panel: MusicList,
    time_panel: Time,
    current_play_panel: CurrentPlay,
}

impl Home {
    pub fn subscription(&self) -> Subscription<HomeMessage> {
        Subscription::batch(vec![
            self.time_panel
                .subscription()
                .map(HomeMessage::TimePanelMessage),
        ])
    }

    pub fn update(&mut self, message: HomeMessage) {
        match message {
            HomeMessage::MusicListPanelMessage(msg) => {
                self.music_list_panel.update(msg);
            }
            HomeMessage::CurrentPlayPanelMessage(msg) => {
                self.current_play_list_panel.update(msg);
            }
            HomeMessage::TimePanelMessage(msg) => {
                self.time_panel.update(msg);
            }
        }
    }

    pub fn view(&self) -> Element<'_, HomeMessage> {
        let background = self.background.view::<HomeMessage>();

        let current_play_list = container(
            self.current_play_list_panel
                .view()
                .map(HomeMessage::CurrentPlayPanelMessage),
        )
        .width(Fill)
        .height(FillPortion(1));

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

        let current_play = container(
            self.current_play_panel
                .view()
                .map(HomeMessage::CurrentPlayMessage),
        )
        .width(Fill)
        .height(Length::FillPortion(2));

        let user_msg = container(self.user_msg_panel.view::<HomeMessage>())
            .width(Fill)
            .height(Length::FillPortion(2));

        let right = container(
            column![music_list, current_play_list]
                .spacing(10.0)
                .width(Fill)
                .height(Fill),
        )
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

        stack!(background, page).into()
    }
}
