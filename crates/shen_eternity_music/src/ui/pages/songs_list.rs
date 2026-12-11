use iced::*;

use crate::ui::components::music_list::{MusicList, MusicListMessage};

#[derive(Debug, Clone)]
pub enum SongsListPageMessage {
    MusicListMessage(MusicListMessage),
}

pub struct SongsListPage {
    music_list: MusicList,
}

impl Default for SongsListPage {
    fn default() -> Self {
        Self {
            music_list: MusicList::default(),
        }
    }
}

impl SongsListPage {
    pub fn update(&mut self, message: SongsListPageMessage) {
        match message {
            SongsListPageMessage::MusicListMessage(msg) => {
                self.music_list.update(msg);
            }
        }
    }

    pub fn view(&self) -> Element<'_, SongsListPageMessage> {
        self.music_list
            .view()
            .map(SongsListPageMessage::MusicListMessage)
    }
}
