use iced::widget::space::horizontal;
use iced::widget::{container, image as iced_image, stack};
use iced::*;
use image as i_image;

fn blur(data: Vec<u8>, px: f32) -> iced::widget::image::Handle {
    let raw_handle = iced::widget::image::Handle::from_bytes(data.clone());

    match i_image::ImageReader::new(std::io::Cursor::new(data)).with_guessed_format() {
        Ok(reader) => match reader.decode() {
            Ok(img) => {
                let blurred_img = img.blur(px);
                let width = blurred_img.width();
                let height = blurred_img.height();
                let rgba_bytes = blurred_img.to_rgba8().into_raw();

                iced::widget::image::Handle::from_rgba(width, height, rgba_bytes)
            }
            Err(_) => raw_handle.clone(),
        },
        Err(_) => raw_handle.clone(),
    }
}

pub struct BackGround {
    image: iced_image::Handle,
}

impl Default for BackGround {
    fn default() -> Self {
        let image_handle = blur(
            include_bytes!("../../../../assets/icon.jpeg").to_vec(),
            20.0,
        );
        Self {
            image: image_handle,
        }
    }
}

impl BackGround {
    pub fn view<Message: 'static>(&self) -> Element<'static, Message> {
        let middle_layer = container(horizontal())
            .width(iced::Length::Fill)
            .height(iced::Length::Fill)
            .style(|_theme: &iced::Theme| iced::widget::container::Style {
                background: Some(iced::Color::from_rgba(0.0, 0.0, 0.0, 0.4).into()),
                ..Default::default()
            });

        let image = iced::widget::image(self.image.clone())
            .width(Fill)
            .height(Fill)
            .content_fit(ContentFit::Cover);

        stack!(image, middle_layer).into()
    }
}
