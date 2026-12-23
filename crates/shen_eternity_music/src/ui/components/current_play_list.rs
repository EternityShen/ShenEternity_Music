use iced::widget::{container, space};
use iced::*;

use crate::ui::styles;

#[derive(Debug)]
pub enum CurrentPlaylMessage {}

pub struct CurrentPlay {}

impl Default for CurrentPlay {
    fn default() -> Self {
        Self {}
    }
}

impl CurrentPlay {
    pub fn update(&mut self, message: CurrentPlaylMessage) {
        match message {}
    }

    pub fn view(&self) -> Element<'_, CurrentPlaylMessage> {
        container(space::horizontal())
            .style(styles::container::panel)
            .width(Fill)
            .height(Fill)
            .into()
    }
}
