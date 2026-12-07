use iced::widget::column;
use iced::*;

use super::widgets::album_image::{AlbumImage, AlbumImageMessage};
use super::widgets::lable::{Lable, LableMessage};

/// 音乐信息 消息
#[derive(Debug)]
pub enum MusicInfoMessage {
    AlbumImageMessage(AlbumImageMessage),
    TitleLableMessage(LableMessage),
    ArtistLableMessage(LableMessage),
    AlbumLableMessage(LableMessage),
}

/// 音乐信息
#[derive(Debug, Clone)]
pub struct MusicInfo {
    album_image: AlbumImage,
    title: Lable,
    artist: Lable,
    album: Lable,
}

impl Default for MusicInfo {
    fn default() -> Self {
        Self {
            album_image: AlbumImage::default(),
            title: Lable::new(format!("[{}]", "Eternity")),
            artist: Lable::new(format!("<{}>", "Shen")),
            album: Lable::new(format!("《{}》", "ShenEternity")),
        }
    }
}

impl MusicInfo {
    /// 更新方法
    pub fn update(&mut self, message: MusicInfoMessage) -> Task<MusicInfoMessage> {
        match message {
            MusicInfoMessage::AlbumImageMessage(msg) => {
                return self
                    .album_image
                    .update(msg)
                    .map(MusicInfoMessage::AlbumImageMessage);
            }
            MusicInfoMessage::TitleLableMessage(msg) => {
                self.title.update(msg);
                Task::none()
            }
            MusicInfoMessage::ArtistLableMessage(msg) => {
                self.artist.update(msg);
                Task::none()
            }
            MusicInfoMessage::AlbumLableMessage(msg) => {
                self.album.update(msg);
                Task::none()
            }
        }
    }

    /// 显示方法
    pub fn view(&self) -> Element<'_, MusicInfoMessage> {
        let album_image = self
            .album_image
            .view()
            .map(MusicInfoMessage::AlbumImageMessage);
        let title = self.title.view().map(MusicInfoMessage::TitleLableMessage);
        let artist = self.artist.view().map(MusicInfoMessage::ArtistLableMessage);
        let album = self.album.view().map(MusicInfoMessage::AlbumLableMessage);

        column![album_image, title, artist, album]
            .align_x(Alignment::Center)
            .into()
    }
}
