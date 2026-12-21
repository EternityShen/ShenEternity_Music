use iced::widget::{container, row, space, stack};
use iced::*;

use crate::ui::components::my_background::MyBackGround;
use crate::ui::components::user_msg_panel::UserMsgPanel;

#[derive(Debug)]
pub enum HomeMessage {}

#[derive(Default)]
pub struct Home {
    background: MyBackGround,
    user_msg_panel: UserMsgPanel,
}

impl Home {
    pub fn update(&mut self, message: HomeMessage) {
        match message {}
    }

    pub fn view(&self) -> Element<'_, HomeMessage> {
        let background = self.background.view::<HomeMessage>();

        let right = container(self.user_msg_panel.view::<HomeMessage>())
            .width(Length::FillPortion(1))
            .height(Fill);

        let left = container(space::horizontal())
            .width(Length::FillPortion(2))
            .height(Fill);

        let page = row![right, left].padding(10.0).spacing(10.0);

        stack!(background, page).into()
    }
}
