use iced::widget::{Column, scrollable};
use iced::*;
use kgmusic_api::Song;

use super::widgets::song_item::{SongItem, SongItemMessage};

#[derive(Debug, Clone)]
pub enum MusicListMessage {
    UpdateSongList(Vec<Song>),
    ItemPressed(usize),
}

pub struct MusicList {
    songs: Vec<SongItem>,
}

impl Default for MusicList {
    fn default() -> Self {
        Self { songs: vec![] }
    }
}

impl MusicList {
    pub fn update(&mut self, message: MusicListMessage) {
        match message {
            MusicListMessage::UpdateSongList(songs) => {
                let mut song_items = Vec::new();
                for (index, song) in songs.into_iter().enumerate() {
                    println!("UpdateSongList: {} - {}", index, song.name);
                    song_items.push(SongItem::new(index, song.name, song.artist, vec![]));
                }

                self.songs = song_items;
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
