use iced::widget::{column, row, text};
use iced::*;

#[derive(Debug)]
pub enum AboutMessage {}

#[derive(Default)]
pub struct About {}

impl About {
    pub fn update(&mut self, message: AboutMessage) {
        match message {}
    }
    pub fn view(&self) -> Element<'_, AboutMessage> {
        column![
            row![
                text("About")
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
        .align_x(Center)
        .into()
    }
}
