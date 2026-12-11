use iced::widget::{column, container};
use iced::*;

use crate::ui::components::music_list::{MusicList, MusicListMessage};
use crate::ui::components::search_bar::{SearchBar, SearchBarMessage};

#[derive(Debug, Clone)]
pub enum SongsListPageMessage {
    MusicListMessage(MusicListMessage),
    SearchBarMessage(SearchBarMessage),
}

pub struct SongsListPage {
    music_list: MusicList,
    pub search_bar: SearchBar,
}

impl Default for SongsListPage {
    fn default() -> Self {
        Self {
            music_list: MusicList::default(),
            search_bar: SearchBar::default(),
        }
    }
}

impl SongsListPage {
    pub fn update(&mut self, message: SongsListPageMessage) {
        match message {
            SongsListPageMessage::MusicListMessage(msg) => {
                self.music_list.update(msg);
            }
            SongsListPageMessage::SearchBarMessage(msg) => match msg {
                SearchBarMessage::InputChanged(value) => {
                    self.search_bar
                        .update(SearchBarMessage::InputChanged(value));
                }
                SearchBarMessage::SearchPressed => {
                    self.search_bar.update(SearchBarMessage::SearchPressed);
                }
            },
        }
    }

    pub fn view(&self) -> Element<'_, SongsListPageMessage> {
        let list = self
            .music_list
            .view()
            .map(SongsListPageMessage::MusicListMessage);

        let search_bar = self
            .search_bar
            .view()
            .map(SongsListPageMessage::SearchBarMessage);

        let content = column![search_bar, list].spacing(10).padding(10);

        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}
