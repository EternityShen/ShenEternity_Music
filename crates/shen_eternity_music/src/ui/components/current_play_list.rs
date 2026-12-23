use iced::widget::{container, space};
use iced::*;

use crate::ui::styles;

#[derive(Debug)]
pub enum CurrentPlaylistMessage {}

pub struct CurrentPlayList {}

impl Default for CurrentPlayList {
    fn default() -> Self {
        Self {}
    }
}

impl CurrentPlayList {
    pub fn update(&mut self, message: CurrentPlaylistMessage) {
        match message {}
    }

    pub fn view(&self) -> Element<'_, CurrentPlaylistMessage> {
        container(space::horizontal())
            .style(styles::container::panel)
            .width(Fill)
            .height(Fill)
            .into()
    }
}
