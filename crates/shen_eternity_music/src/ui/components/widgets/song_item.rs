use iced::widget::space::horizontal;
use iced::widget::{Button, column, container, row};
use iced::*;

use super::album_image::AlbumImage;
use super::lable::Lable;

#[derive(Debug, Clone)]
pub enum SongItemMessage {
    OnPress(usize),
}

#[derive(Clone, Debug)]
pub struct SongItem {
    id: usize,
    album_image: AlbumImage,
    title: Lable,
    artist: Lable,
}

impl SongItem {
    pub fn new(id: usize, title: String, artist: String, image: Vec<u8>) -> Self {
        let title = Lable::new(title).set_font_size(20.0).take();
        let artist = Lable::new(artist).set_font_size(10.0).take();
        let image = AlbumImage::new(image)
            .set_width(30.0)
            .set_height(30.0)
            .take();

        Self {
            id,
            album_image: image,
            title,
            artist,
        }
    }

    pub fn view(&self) -> Element<'_, SongItemMessage> {
        let play_b = Button::new(">")
            .on_press(SongItemMessage::OnPress(self.id))
            .width(30.0)
            .height(30.0)
            .style(|_theme, status| match status {
                widget::button::Status::Active => widget::button::Style {
                    background: Some(Background::Color(Color {
                        r: 0.3,
                        g: 0.3,
                        b: 0.3,
                        a: 0.2,
                    })),
                    text_color: Color {
                        r: 0.9,
                        g: 0.9,
                        b: 0.9,
                        a: 1.0,
                    },
                    border: Border::default(),
                    shadow: Shadow::default(),
                    snap: false,
                },
                widget::button::Status::Hovered => widget::button::Style {
                    background: Some(Background::Color(Color {
                        r: 0.4,
                        g: 0.4,
                        b: 0.4,
                        a: 0.2,
                    })),
                    text_color: Color {
                        r: 0.9,
                        g: 0.9,
                        b: 0.9,
                        a: 1.0,
                    },
                    border: Border::default(),
                    shadow: Shadow::default(),
                    snap: false,
                },

                widget::button::Status::Pressed => widget::button::Style {
                    background: Some(Background::Color(Color {
                        r: 0.5,
                        g: 0.5,
                        b: 0.5,
                        a: 0.2,
                    })),
                    text_color: Color {
                        r: 0.9,
                        g: 0.9,
                        b: 0.9,
                        a: 1.0,
                    },
                    border: Border::default(),
                    shadow: Shadow::default(),
                    snap: false,
                },

                widget::button::Status::Disabled => widget::button::Style {
                    background: Some(Background::Color(Color {
                        r: 0.2,
                        g: 0.2,
                        b: 0.2,
                        a: 0.2,
                    })),
                    text_color: Color {
                        r: 0.9,
                        g: 0.9,
                        b: 0.9,
                        a: 1.0,
                    },
                    border: Border::default(),
                    shadow: Shadow::default(),
                    snap: false,
                },
            });

        let album_image = self.album_image.view::<SongItemMessage>();

        let info = column![
            self.title.view::<SongItemMessage>(),
            self.artist.view::<SongItemMessage>()
        ];

        let row = row![album_image, info, horizontal(), play_b]
            .width(Fill)
            .height(Fill)
            .spacing(10.0)
            .padding(5.0)
            .align_y(Alignment::Center);

        container(row)
            .width(Fill)
            .height(80.0)
            .style(|_theme| container::Style {
                text_color: None,
                background: Some(Background::Color(Color {
                    r: 0.7,
                    g: 0.7,
                    b: 0.7,
                    a: 0.8,
                })),
                border: Border::default(),
                shadow: Shadow::default(),
                snap: false,
            })
            .into()
    }
}
