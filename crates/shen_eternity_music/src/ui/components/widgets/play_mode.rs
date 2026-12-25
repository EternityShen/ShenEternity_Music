use iced::widget::{button, container, row, text};
use iced::*;

use crate::ui::styles;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    SingleCycle,
    ListCycle,
}

impl Default for Mode {
    fn default() -> Self {
        Self::ListCycle
    }
}

#[derive(Debug, Clone, Copy)]
pub enum PlayModeMessage {
    Cycle,
    List,
}

#[derive(Default)]
pub struct PlayMode {
    mode: Mode,
}

impl PlayMode {
    pub fn mode(&self) -> Mode {
        self.mode
    }

    pub fn set_mode(&mut self, mode: Mode) {
        self.mode = mode;
    }

    pub fn view(&self) -> Element<'_, PlayModeMessage> {
        let list_style = if self.mode == Mode::ListCycle {
            styles::button::selected
        } else {
            styles::button::default
        };
        let cycle_style = if self.mode == Mode::SingleCycle {
            styles::button::selected
        } else {
            styles::button::default
        };

        let list = button(container(
            text("<->".to_string())
                .align_y(Center)
                .align_x(Center)
                .width(Fill)
                .height(Fill),
        ))
        .on_press(PlayModeMessage::List)
        .width(44.0)
        .height(30.0)
        .style(move |_theme, _status| list_style(_theme, _status));

        let cycle = button(container(
            text("(-)".to_string())
                .align_y(Center)
                .align_x(Center)
                .width(Fill)
                .height(Fill),
        ))
        .on_press(PlayModeMessage::Cycle)
        .width(45.0)
        .height(30.0)
        .style(move |_theme, _status| cycle_style(_theme, _status));

        row![list, cycle].spacing(20.0).into()
    }
}
