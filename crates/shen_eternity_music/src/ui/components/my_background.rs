use std::io::Cursor;

use iced::widget::{container, image as iced_image, space, stack};
use iced::*;

use image::ImageReader;

const IMAGE: &[u8] = include_bytes!("../../../assets/background.webp");

fn blur(bytes: Vec<u8>, blur: f32) -> iced_image::Handle {
    let raw = iced_image::Handle::from_bytes(bytes.clone());

    match ImageReader::new(Cursor::new(bytes)).with_guessed_format() {
        Ok(reader) => match reader.decode() {
            Ok(image) => {
                let blurred_image = image.blur(blur);
                let width = blurred_image.width();
                let height = blurred_image.height();
                let rgba_bytes = blurred_image.to_rgba8().into_raw();

                iced_image::Handle::from_rgba(width, height, rgba_bytes)
            }
            Err(_) => raw,
        },
        Err(_) => raw,
    }
}

pub struct MyBackGround {
    image: iced_image::Handle,
}

impl Default for MyBackGround {
    fn default() -> Self {
        let image = blur(IMAGE.to_vec(), 30.0);
        Self { image }
    }
}

impl MyBackGround {
    pub fn view<Message: 'static>(&self) -> Element<'static, Message> {
        let image = iced_image(self.image.clone())
            .width(Fill)
            .height(Fill)
            .content_fit(ContentFit::Cover);
        let mid = container(space::horizontal())
            .width(Fill)
            .height(Fill)
            .style(|_theme| container::Style {
                text_color: None,
                background: Some(Background::Color(Color {
                    r: 0.1,
                    g: 0.1,
                    b: 0.1,
                    a: 0.08,
                })),
                border: Border::default(),
                shadow: Shadow::default(),
                snap: false,
            });

        stack!(image, mid).into()
    }
}
