use iced::widget::{container, row, text};
use iced::*;

use crate::ui::components::music_info::{MusicInfo, MusicInfoMessage};

/// 音乐播放器页面 消息
#[derive(Debug)]
pub enum MusicPlayerPageMessage {
    MusicInfoMessage(MusicInfoMessage),
}

/// 音乐播放器页面
pub struct MusicPlayerPage {
    music_info: MusicInfo,
}

impl Default for MusicPlayerPage {
    fn default() -> Self {
        Self {
            music_info: MusicInfo::default(),
        }
    }
}

impl MusicPlayerPage {
    /// 更新方法
    pub fn update(&mut self, message: MusicPlayerPageMessage) -> Task<MusicPlayerPageMessage> {
        match message {
            MusicPlayerPageMessage::MusicInfoMessage(msg) => {
                return self
                    .music_info
                    .update(msg)
                    .map(MusicPlayerPageMessage::MusicInfoMessage);
            }
        }
    }

    /// 显示方法
    pub fn view(&self) -> Element<'_, MusicPlayerPageMessage> {
        let left = container(
            self.music_info
                .view()
                .map(MusicPlayerPageMessage::MusicInfoMessage),
        )
        .align_x(Alignment::Center)
        .align_y(Alignment::Center)
        .width(Length::FillPortion(1));
        let right = container(text!("a"))
            .align_x(Alignment::Center)
            .align_y(Alignment::Center)
            .width(Length::FillPortion(1));

        row![left, right]
            .align_y(Alignment::Center)
            .width(Fill)
            .height(Fill)
            .into()
    }
}
