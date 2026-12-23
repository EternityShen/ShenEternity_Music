use iced::widget::{container, space};
use iced::*;

use crate::ui::styles;

pub struct UserMsg {}

impl Default for UserMsg {
    fn default() -> Self {
        Self {}
    }
}

impl UserMsg {
    pub fn view<Message: 'static>(&self) -> Element<'static, Message> {
        container(space::horizontal())
            .style(styles::container::panel)
            .width(Fill)
            .height(Fill)
            .into()
    }
}
