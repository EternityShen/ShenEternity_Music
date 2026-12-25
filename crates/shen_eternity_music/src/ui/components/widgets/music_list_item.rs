use iced::widget::{column, container, image, row, text};
use iced::*;

use crate::ui::styles;

#[derive(Debug)]
pub enum MusicListItemMessage {}

pub struct MusicListItem {
    id: usize,
    image: image::Handle,
    title: String,
    artist: String,
    album: String,
}

impl MusicListItem {
    pub fn new(
        id: usize,
        image: image::Handle,
        title: String,
        artist: String,
        album: String,
    ) -> Self {
        Self {
            id,
            image,
            title,
            artist,
            album,
        }
    }

    pub fn update(&mut self, message: MusicListItemMessage) {
        match message {}
    }

    pub fn view(&self) -> Element<'_, MusicListItemMessage> {
        let image = image(self.image.clone())
            .width(40.0)
            .height(40.0)
            .border_radius(10.0);

        let title = text(self.title.clone()).size(10.0).color(Color {
            r: 0.8,
            g: 0.4,
            b: 0.6,
            a: 0.9,
        });

        let artist = text(self.artist.clone()).size(10.0).color(Color {
            r: 0.8,
            g: 0.4,
            b: 0.6,
            a: 0.9,
        });

        let album = text(self.album.clone()).size(10.0).color(Color {
            r: 0.8,
            g: 0.4,
            b: 0.6,
            a: 0.9,
        });

        let info = column![title, artist, album].spacing(5.0);

        let item = row![image, info].spacing(10.0);

        container(item)
            .style(styles::container::item)
            .align_x(Center)
            .align_y(Center)
            .into()
    }
}
