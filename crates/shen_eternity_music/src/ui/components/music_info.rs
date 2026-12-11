use iced::widget::column;
use iced::*;

use super::widgets::album_image::AlbumImage;
use super::widgets::lable::Lable;

/// 音乐信息 消息
#[derive(Debug, Clone)]
pub enum MusicInfoMessage {}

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
            album_image: AlbumImage::default().set_border_radius(30.0).take(),
            title: Lable::new(format!("[{}]", "Eternity")),
            artist: Lable::new(format!("<{}>", "Shen")),
            album: Lable::new(format!("《{}》", "ShenEternity")),
        }
    }
}

impl MusicInfo {
    /// 更新方法
    pub fn update(&mut self, message: MusicInfoMessage) -> Task<MusicInfoMessage> {
        match message {}
    }

    /// 显示方法
    pub fn view(&self) -> Element<'_, MusicInfoMessage> {
        let album_image = self.album_image.view();
        let title = self.title.view();
        let artist = self.artist.view();
        let album = self.album.view();

        column![album_image, title, artist, album]
            .align_x(Alignment::Center)
            .into()
    }
}
