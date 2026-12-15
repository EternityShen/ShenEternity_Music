use iced::widget::{column, row, text};
use iced::*;

#[derive(Debug)]
pub enum AppMessage {}

#[derive(Default)]
pub struct App {}

impl App {
    pub fn update(&mut self, message: AppMessage) {
        match message {}
    }
    pub fn view(&self) -> Element<'_, AppMessage> {
        column![
            row![
                text("ShenEternityMessage")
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

pub fn run_app() {
    application(App::default, App::update, App::view)
        .run()
        .expect("ShenEternityMusic运行失败")
}
