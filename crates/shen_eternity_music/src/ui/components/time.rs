use std::time::Duration;

use iced::widget::{container, text};
use iced::*;

use crate::ui::styles;

#[derive(Debug)]
pub enum TimeMessage {
    UpdateTime(String),
}

pub struct Time {
    time: String,
}

impl Default for Time {
    fn default() -> Self {
        Self {
            time: "NN/NN/NN".to_string(),
        }
    }
}

impl Time {
    pub fn subscription(&self) -> Subscription<TimeMessage> {
        time::every(Duration::from_millis(500)).map(|_| {
            let now = chrono::Local::now();
            TimeMessage::UpdateTime(now.format("%H:%M:%S").to_string())
        })
    }

    pub fn update(&mut self, message: TimeMessage) {
        match message {
            TimeMessage::UpdateTime(time) => {
                self.time = time;
            }
        }
    }

    pub fn view(&self) -> Element<'_, TimeMessage> {
        let time = text(self.time.clone())
            .size(50.0)
            .color(Color {
                r: 0.8,
                g: 0.4,
                b: 0.6,
                a: 0.9,
            })
            .font(Font {
                weight: font::Weight::Bold,
                ..Default::default()
            });

        container(time)
            .align_x(Center)
            .align_y(Center)
            .style(styles::container::panel)
            .width(Fill)
            .height(Fill)
            .into()
    }
}
