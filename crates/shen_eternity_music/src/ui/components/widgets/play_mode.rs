use iced::widget::{button, container, row, svg};
use iced::*;

use crate::ui::styles;

const LIST_CYCLE_ICON: &[u8] = include_bytes!("../../../../assets/list_cycle.svg");
const SINGLE_CYCLE_ICON: &[u8] = include_bytes!("../../../../assets/single_cycle.svg");

const SELECTED_COLOR: Color = Color {
    r: 0.8,
    g: 0.4,
    b: 0.6,
    a: 1.0,
};

const IDLE_COLOR: Color = Color {
    r: 0.6,
    g: 0.6,
    b: 0.6,
    a: 1.0,
};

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

        let list_color = if self.mode == Mode::ListCycle {
            SELECTED_COLOR
        } else {
            IDLE_COLOR
        };
        let cycle_color = if self.mode == Mode::SingleCycle {
            SELECTED_COLOR
        } else {
            IDLE_COLOR
        };

        let list = button(
            container(
                svg(svg::Handle::from_memory(LIST_CYCLE_ICON))
                    .width(18.0)
                    .height(18.0)
                    .style(move |_theme, _status| svg::Style {
                        color: Some(list_color),
                    }),
            )
            .align_y(Center)
            .align_x(Center)
            .width(Fill)
            .height(Fill),
        )
        .on_press(PlayModeMessage::List)
        .width(44.0)
        .height(30.0)
        .style(move |_theme, _status| list_style(_theme, _status));

        let cycle = button(
            container(
                svg(svg::Handle::from_memory(SINGLE_CYCLE_ICON))
                    .width(18.0)
                    .height(18.0)
                    .style(move |_theme, _status| svg::Style {
                        color: Some(cycle_color),
                    }),
            )
            .align_y(Center)
            .align_x(Center)
            .width(Fill)
            .height(Fill),
        )
        .on_press(PlayModeMessage::Cycle)
        .width(45.0)
        .height(30.0)
        .style(move |_theme, _status| cycle_style(_theme, _status));

        row![list, cycle].spacing(20.0).into()
    }
}
