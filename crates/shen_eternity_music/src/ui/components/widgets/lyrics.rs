use iced::widget::{column, text};
use iced::*;

use crate::utils::music::LyricLine;

pub struct Lyrics {
    lines: Vec<LyricLine>,
    current_position: std::time::Duration,
    current_index: Option<usize>,
}

impl Lyrics {
    pub fn new() -> Self {
        Self {
            lines: Vec::new(),
            current_position: std::time::Duration::ZERO,
            current_index: None,
        }
    }

    pub fn set_lyrics(&mut self, lines: Vec<LyricLine>) {
        self.lines = lines;
        self.update_current_index();
    }

    pub fn set_position(&mut self, position: std::time::Duration) {
        self.current_position = position;
        self.update_current_index();
    }

    fn update_current_index(&mut self) {
        self.current_index = self
            .lines
            .iter()
            .enumerate()
            .rev()
            .find(|(_, line)| line.time <= self.current_position)
            .map(|(i, _)| i);
    }

    pub fn view<Message: 'static>(&self) -> Element<'_, Message> {
        if self.lines.is_empty() {
            return text("暂无歌词")
                .size(16.0)
                .color(Color::from_rgb(0.6, 0.6, 0.6))
                .align_x(Alignment::Center)
                .width(Length::Fill)
                .into();
        }

        let current = self.current_index.unwrap_or(0);
        let total = self.lines.len();

        let start = current.saturating_sub(1);
        let end = (current + 2).min(total);

        let items: Vec<Element<'_, Message>> = self.lines[start..end]
            .iter()
            .enumerate()
            .map(|(offset, line)| {
                let is_current = start + offset == current;
                let size = if is_current { 50.0 } else { 40.0 };
                let color = if is_current {
                    Color::from_rgb(0.9, 0.5, 0.7)
                } else {
                    Color::from_rgb(0.6, 0.6, 0.6)
                };

                text(&line.text)
                    .size(size)
                    .color(color)
                    .align_x(Alignment::Center)
                    .width(Length::Fill)
                    .into()
            })
            .collect();

        let list = column(items)
            .spacing(8.0)
            .align_x(Alignment::Center)
            .width(Length::Fill);

        list.into()
    }
}

impl Default for Lyrics {
    fn default() -> Self {
        Self::new()
    }
}
