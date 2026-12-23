use iced::widget::{column, container, image, space, text};
use iced::*;

const DEFAULT_PROFILE_PICTURE: &[u8] = include_bytes!("../../../assets/icon.png");

use crate::ui::styles;

pub struct UserMsg {
    user_profile_picture: image::Handle,
    user_name: String,
}

impl Default for UserMsg {
    fn default() -> Self {
        Self {
            user_profile_picture: image::Handle::from_bytes(DEFAULT_PROFILE_PICTURE),
            user_name: "ShenEternity".to_string(),
        }
    }
}

impl UserMsg {
    pub fn view<Message: 'static>(&self) -> Element<'static, Message> {
        let profile_picture_image = image(self.user_profile_picture.clone())
            .width(300.0)
            .height(300.0)
            .border_radius(30.0);

        let user_name = text(self.user_name.clone()).size(40.0).color(Color {
            r: 0.8,
            g: 0.5,
            b: 0.6,
            a: 0.8,
        });

        container(
            column![
                space::vertical().height(Fill),
                profile_picture_image,
                user_name,
                space::vertical().height(Fill)
            ]
            .spacing(20.0)
            .align_x(Center)
            .width(Fill)
            .height(Fill),
        )
        .style(styles::container::panel)
        .width(Fill)
        .height(Fill)
        .into()
    }
}
