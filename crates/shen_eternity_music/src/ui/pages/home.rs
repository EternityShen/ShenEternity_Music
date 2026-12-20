use iced::widget::{column, row, stack, text};
use iced::*;

use crate::ui::components::my_background::MyBackGround;

#[derive(Debug)]
pub enum HomeMessage {}

#[derive(Default)]
pub struct Home {
    background: MyBackGround,
}

impl Home {
    pub fn update(&mut self, message: HomeMessage) {
        match message {}
    }
    pub fn view(&self) -> Element<'_, HomeMessage> {
        let background = self.background.view::<HomeMessage>();

        let page = column![
            row![
                text("Home")
                    .size(50.0)
                    .color(Color {
                        r: 0.7,
                        g: 0.5,
                        b: 0.6,
                        a: 1.0
                    })
                    .align_y(Center)
                    .align_x(Center)
            ]
            .height(Fill)
            .align_y(Center)
        ]
        .width(Fill)
        .height(Fill)
        .align_x(Center);

        stack!(background, page).into()
    }
}
