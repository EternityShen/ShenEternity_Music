use iced::widget::{container, space};
use iced::*;

use crate::ui::styles;

pub struct UserMsgPanel {}

impl Default for UserMsgPanel {
    fn default() -> Self {
        Self {}
    }
}

impl UserMsgPanel {
    pub fn view<Message: 'static>(&self) -> Element<'static, Message> {
        container(space::horizontal())
            .style(styles::container::panel)
            .width(Fill)
            .height(Fill)
            .into()
    }
}
