use iced::widget::{Column, scrollable};
use iced::*;

use super::widgets::song_item::{SongItem, SongItemMessage};

#[derive(Debug, Clone)]
pub enum MusicListMessage {
    UpdateSongList(Vec<SongItem>),
    ItemPressed(usize),
}

pub struct MusicList {
    songs: Vec<SongItem>,
}

impl Default for MusicList {
    fn default() -> Self {
        let debug_song_1 = SongItem::new(
            0,
            "Eternity".to_string(),
            "Shen".to_string(),
            include_bytes!("../../../assets/icon.jpeg").to_vec(),
        );
        let debug_song_2 = SongItem::new(
            1,
            "Eternity2".to_string(),
            "Shen2".to_string(),
            include_bytes!("../../../assets/icon.jpeg").to_vec(),
        );
        Self {
            songs: vec![debug_song_2, debug_song_1],
        }
    }
}

impl MusicList {
    pub fn update(&mut self, message: MusicListMessage) {
        match message {
            MusicListMessage::UpdateSongList(songs) => {
                self.songs = songs;
            }
            MusicListMessage::ItemPressed(id) => {
                println!("ItemPressed: {}", id);
            }
        }
    }

    pub fn view(&self) -> Element<'_, MusicListMessage> {
        let mut col = Column::new().spacing(10).padding(10);

        for song in &self.songs {
            col = col.push(song.view().map(|msg| match msg {
                SongItemMessage::OnPress(id) => MusicListMessage::ItemPressed(id),
            }));
        }

        scrollable(col)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}
