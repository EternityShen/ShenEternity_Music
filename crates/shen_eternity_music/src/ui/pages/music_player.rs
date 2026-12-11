use iced::widget::{container, row, stack};
use iced::*;

use crate::ui::components::music_info::{MusicInfo, MusicInfoMessage};
use crate::ui::components::music_lyric::{MusicLyrics, MusicLyricsMessage};
use crate::ui::components::widgets::background::BackGround;

/// 音乐播放器页面 消息
#[derive(Debug, Clone)]
pub enum MusicPlayerPageMessage {
    MusicInfoMessage(MusicInfoMessage),
    MusicLyricsMessage(MusicLyricsMessage),
}

/// 音乐播放器页面
pub struct MusicPlayerPage {
    background: BackGround,
    music_info: MusicInfo,
    music_lyrics: MusicLyrics,
}

impl Default for MusicPlayerPage {
    fn default() -> Self {
        Self {
            background: BackGround::default(),
            music_info: MusicInfo::default(),
            music_lyrics: MusicLyrics::default(),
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
            MusicPlayerPageMessage::MusicLyricsMessage(msg) => {
                return self
                    .music_lyrics
                    .update(msg)
                    .map(MusicPlayerPageMessage::MusicLyricsMessage);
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
        let right = container(
            self.music_lyrics
                .view()
                .map(MusicPlayerPageMessage::MusicLyricsMessage),
        )
        .align_x(Alignment::Center)
        .align_y(Alignment::Center)
        .width(Length::FillPortion(1));

        let page = row![left, right]
            .align_y(Alignment::Center)
            .width(Fill)
            .height(Fill);

        let background = self.background.view::<MusicPlayerPageMessage>();

        stack!(background, page).into()
    }
}
