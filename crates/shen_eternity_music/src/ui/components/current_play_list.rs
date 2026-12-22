use iced::widget::{container, space};
use iced::*;

use crate::ui::styles;

#[derive(Debug)]
pub enum CurrentPlayPanelMessage {}

pub struct CurrentPlayPanel {}

impl Default for CurrentPlayPanel {
    fn default() -> Self {
        Self {}
    }
}

impl CurrentPlayPanel {
    pub fn update(&mut self, message: CurrentPlayPanelMessage) {
        match message {}
    }

    pub fn view(&self) -> Element<'_, CurrentPlayPanelMessage> {
        container(space::horizontal())
            .style(styles::container::panel)
            .width(Fill)
            .height(Fill)
            .into()
    }
}
