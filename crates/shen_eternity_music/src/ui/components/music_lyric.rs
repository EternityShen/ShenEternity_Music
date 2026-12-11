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
#[derive(Debug, Clone)]
pub enum MusicLyricsMessage {
    UpdateLyrics(Vec<(f32, String)>),
    UpdateTime(f32),
}

/// 音乐歌词
pub struct MusicLyrics {
    lyrics: Vec<Lyric>,
    current_idx: usize,
}

impl Default for MusicLyrics {
    fn default() -> Self {
        Self {
            lyrics: vec![
                Lyric {
                    time: 0.0,
                    str: "人生路漫漫".to_string(),
                },
                Lyric {
                    time: 1.0,
                    str: "每个人都有自己的浪漫".to_string(),
                },
                Lyric {
                    time: 2.0,
                    str: "多么想让这".to_string(),
                },
                Lyric {
                    time: 3.0,
                    str: "这读属于自己的浪漫".to_string(),
                },
                Lyric {
                    time: 4.0,
                    str: "永恒定格".to_string(),
                },
            ],
            current_idx: 1,
        }
    }
}

impl MusicLyrics {
    /// 更新方法
    pub fn update(&mut self, message: MusicLyricsMessage) -> Task<MusicLyricsMessage> {
        match message {
            MusicLyricsMessage::UpdateLyrics(lines) => {
                self.lyrics = lines
                    .into_iter()
                    .map(|(time, str)| Lyric { time, str })
                    .collect();
                self.current_idx = 0;
                Task::none()
            }
            MusicLyricsMessage::UpdateTime(time) => {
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
        }
    }

    /// 滚动
    pub fn scroll_to_current_lyric(&self) -> Task<MusicLyricsMessage> {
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
    pub fn view(&self) -> Element<'_, MusicLyricsMessage> {
        let lines: Vec<Element<'_, MusicLyricsMessage>> = self
            .lyrics
            .iter()
            .enumerate()
            .map(|(i, l)| {
                let is_current = i == self.current_idx;
                let (size, color) = if is_current {
                    (33.0, Color::from_rgba(0.6, 0.3, 0.4, 1.0))
                } else {
                    (30.0, Color::from_rgba(0.8, 0.8, 0.8, 1.0))
                };

                Lable::new(l.str.clone())
                    .set_font_size(size)
                    .set_color(color.r, color.g, color.b, color.a)
                    .set_font_font(font::Weight::Normal)
                    .view::<MusicLyricsMessage>()
            })
            .collect();

        scrollable(column(lines).align_x(Alignment::Center))
            .id(LYRIC_ID)
            .height(200.0)
            .into()
    }
}
