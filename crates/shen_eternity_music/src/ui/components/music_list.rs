use iced::widget::{container, space};
use iced::*;

use crate::ui::styles;

#[derive(Debug)]
pub enum MusicListPanelMessage {}

pub struct MusicListPanel {}

impl Default for MusicListPanel {
    fn default() -> Self {
        Self {}
    }
}

impl MusicListPanel {
    pub fn update(&mut self, message: MusicListPanelMessage) {
        match message {}
    }

    pub fn view(&self) -> Element<'_, MusicListPanelMessage> {
        container(space::horizontal())
            .style(styles::container::panel)
            .width(Fill)
            .height(Fill)
            .into()
    }
}
