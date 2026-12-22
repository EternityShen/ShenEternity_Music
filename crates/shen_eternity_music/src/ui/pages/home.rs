use iced::widget::{column, container, row, space, stack};
use iced::*;

use crate::ui::components::current_play_list::{CurrentPlayPanel, CurrentPlayPanelMessage};
use crate::ui::components::music_list::{MusicListPanel, MusicListPanelMessage};
use crate::ui::components::my_background::MyBackGround;
use crate::ui::components::user_msg_panel::UserMsgPanel;

#[derive(Debug)]
pub enum HomeMessage {
    CurrentPlayPanelMessage(CurrentPlayPanelMessage),
    MusicListPanelMessage(MusicListPanelMessage),
}

#[derive(Default)]
pub struct Home {
    background: MyBackGround,
    user_msg_panel: UserMsgPanel,
    current_play_panel: CurrentPlayPanel,
    music_list_panel: MusicListPanel,
}

impl Home {
    pub fn update(&mut self, message: HomeMessage) {
        match message {
            HomeMessage::MusicListPanelMessage(msg) => {
                self.music_list_panel.update(msg);
            }
            HomeMessage::CurrentPlayPanelMessage(msg) => {
                self.current_play_panel.update(msg);
            }
        }
    }

    pub fn view(&self) -> Element<'_, HomeMessage> {
        let background = self.background.view::<HomeMessage>();

        let right = container(self.user_msg_panel.view::<HomeMessage>())
            .width(Length::FillPortion(1))
            .height(Fill);

        let current_play_list = container(
            self.current_play_panel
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

        let left = container(
            column![music_list, current_play_list]
                .spacing(10.0)
                .width(Fill)
                .height(Fill),
        )
        .width(Length::FillPortion(2))
        .height(Fill);

        let page = row![right, left].padding(10.0).spacing(10.0);

        stack!(background, page).into()
    }
}
