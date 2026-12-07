use iced::widget::stack;
use iced::*;

#[derive(Debug)]
pub enum AppMessage {}

pub struct App {}

impl Default for App {
    fn default() -> Self {
        Self {}
    }
}

impl App {
    pub fn update(&mut self, message: AppMessage) {
        match message {}
    }

    pub fn view(&self) -> Element<'_, AppMessage> {
        stack!().into()
    }
}

pub fn run_app() {
    application(App::default, App::update, App::view)
        .run()
        .expect("App运行失败");
}
