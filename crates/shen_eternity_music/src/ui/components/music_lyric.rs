use iced::widget::operation::{self, RelativeOffset};
use iced::widget::{Id, column, scrollable};
use iced::*;

use super::widgets::lable::Lable;

const LYRIC_ID: Id = Id::new("lyric_scroll");

/// 歌词 Item
#[derive(Clone)]
struct Lyric {
    time: f32,
    str: String,
}

/// 音乐歌词 消息
#[derive(Debug)]
pub enum MusicLyricMessage {
    UpdateLyrics(Vec<(f32, String)>),
    UpdateTime(f32),
    UpdateCurrentIndex(usize),
}

/// 音乐歌词
pub struct MusicLyric {
    lyrics: Vec<Lyric>,
    current_idx: usize,
}

impl MusicLyric {
    /// 更新方法
    pub fn update(&mut self, message: MusicLyricMessage) -> Task<MusicLyricMessage> {
        match message {
            MusicLyricMessage::UpdateLyrics(lines) => {
                self.lyrics = lines
                    .into_iter()
                    .map(|(time, str)| Lyric { time, str })
                    .collect();
                self.current_idx = 0;
                Task::none()
            }
            MusicLyricMessage::UpdateTime(time) => {
                let new_idx = self
                    .lyrics
                    .iter()
                    .enumerate()
                    .filter(|(_, l)| l.time <= time)
                    .map(|(i, _)| i)
                    .last()
                    .unwrap_or(0);

                if new_idx != self.current_idx {
                    self.current_idx = new_idx;
                    self.scroll_to_current_lyric()
                } else {
                    Task::none()
                }
            }
            MusicLyricMessage::UpdateCurrentIndex(idx) => {
                if idx != self.current_idx {
                    self.current_idx = idx;
                    self.scroll_to_current_lyric()
                } else {
                    Task::none()
                }
            }
        }
    }

    /// 滚动
    pub fn scroll_to_current_lyric(&self) -> Task<MusicLyricMessage> {
        let total = self.lyrics.len();
        if total <= 1 {
            return Task::none();
        }

        let relative_y = self.current_idx as f32 / (total - 1) as f32;

        operation::snap_to(
            LYRIC_ID,
            RelativeOffset {
                x: None,
                y: Some(relative_y),
            },
        )
    }

    /// 显示方法
    pub fn view(&self) -> Element<'_, MusicLyricMessage> {
        let lines: Vec<Element<'_, MusicLyricMessage>> = self
            .lyrics
            .iter()
            .enumerate()
            .map(|(i, l)| {
                let is_current = i == self.current_idx;
                let (size, color) = if is_current {
                    (30.0, Color::from_rgba(0.6, 0.3, 0.4, 1.0))
                } else {
                    (20.0, Color::from_rgba(0.8, 0.8, 0.8, 1.0))
                };

                Lable::new(l.str.clone())
                    .set_font_size(size)
                    .set_color(color.r, color.g, color.b, color.a)
                    .view::<MusicLyricMessage>()
            })
            .collect();

        scrollable(column(lines).align_x(Alignment::Center))
            .id(LYRIC_ID)
            .height(400.0)
            .into()
    }
}
