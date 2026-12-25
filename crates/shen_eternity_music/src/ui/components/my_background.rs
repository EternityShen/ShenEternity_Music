use iced::widget::{container, image, space, stack};
use iced::*;

use crate::utils::ui::blur_image;

const DEFAULT_IMAGE: &[u8] = include_bytes!("../../../assets/background.webp");

pub struct MyBackGround {
    image: image::Handle,
}

impl Default for MyBackGround {
    fn default() -> Self {
        let image = blur_image(DEFAULT_IMAGE.to_vec(), 30.0);
        Self { image }
    }
}

impl MyBackGround {
    pub fn set_image(&mut self, image_data: Vec<u8>) {
        self.image = blur_image(image_data, 20.0);
    }

    pub fn reset_default(&mut self) {
        self.image = blur_image(DEFAULT_IMAGE.to_vec(), 30.0);
    }

    pub fn view<Message: 'static>(&self) -> Element<'static, Message> {
        let image = image(self.image.clone())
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
                    a: 0.18,
                })),
                border: Border::default(),
                shadow: Shadow::default(),
                snap: false,
            });

        stack!(image, mid).into()
    }
}
