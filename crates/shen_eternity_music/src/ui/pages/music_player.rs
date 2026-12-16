use iced::widget::{column, row, text};
use iced::*;

#[derive(Debug)]
pub enum MusicPlayerMessage {}

#[derive(Default)]
pub struct MusicPlayer {}

impl MusicPlayer {
    pub fn update(&mut self, message: MusicPlayerMessage) {
        match message {}
    }
    pub fn view(&self) -> Element<'_, MusicPlayerMessage> {
        column![
            row![
                text("MusicPlayer")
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
