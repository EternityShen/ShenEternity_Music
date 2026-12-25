use iced::Alignment::Center;
use iced::widget::{button, column, image, row, text};
use iced::{Alignment, Color, Element, Length};

use crate::ui::styles;

const TEXTCOLOR: Color = Color {
    r: 0.8,
    g: 0.4,
    b: 0.6,
    a: 0.9,
};

#[derive(Debug, Clone)]
pub enum MusicListItemMessage {
    ItemClicked(usize),
}

pub struct MusicListItem {
    id: usize,
    image: image::Handle,
    title: String,
    artist: String,
    album: String,
    selected: bool,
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
            selected: false,
        }
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn set_selected(&mut self, selected: bool) {
        self.selected = selected;
    }

    pub fn update(&mut self, message: MusicListItemMessage) {
        match message {
            MusicListItemMessage::ItemClicked(_) => {}
        }
    }

    pub fn view(&self) -> Element<'_, MusicListItemMessage> {
        let image = image(self.image.clone())
            .width(48.0)
            .height(48.0)
            .border_radius(10.0);

        let title = text(&self.title).size(20.0).color(TEXTCOLOR);
        let artist = text(&self.artist).size(15.0).color(TEXTCOLOR);
        let album = text(&self.album).size(15.0).color(TEXTCOLOR);

        let info = column![row![title, artist].spacing(5.0).align_y(Center), album].spacing(4.0);

        let content = row![image, info]
            .spacing(12.0)
            .align_y(Alignment::Center)
            .width(Length::Fill);

        button(content)
            .on_press(MusicListItemMessage::ItemClicked(self.id))
            .width(Length::Fill)
            .style(move |_theme, status| {
                if self.selected {
                    styles::button::selected(_theme, status)
                } else {
                    styles::button::default(_theme, status)
                }
            })
            .into()
    }
}
