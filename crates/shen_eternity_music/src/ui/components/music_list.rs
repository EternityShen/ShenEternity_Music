use iced::widget::{container, space};
use iced::*;

use crate::ui::styles;

#[derive(Debug)]
pub enum MusicListMessage {}

pub struct MusicList {}

impl Default for MusicList {
    fn default() -> Self {
        Self {}
    }
}

impl MusicList {
    pub fn update(&mut self, message: MusicListMessage) {
        match message {}
    }

    pub fn view(&self) -> Element<'_, MusicListMessage> {
        container(space::horizontal())
            .style(styles::container::panel)
            .width(Fill)
            .height(Fill)
            .into()
    }
}
