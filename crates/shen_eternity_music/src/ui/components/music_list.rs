use iced::widget::{button, column, container, image, scrollable, stack, svg};
use iced::*;

use crate::ui::components::widgets::music_list_item::{MusicListItem, MusicListItemMessage};
use crate::ui::styles;
use crate::utils::music::MusicItem;

const FOLDER_PLUS_ICON: &[u8] = include_bytes!("../../../assets/folder-plus.svg");

#[derive(Debug, Clone)]
pub enum MusicListMessage {
    ItemSelected(usize),
    SelectFolder,
}

pub struct MusicList {
    items: Vec<MusicListItem>,
    selected: Option<usize>,
}

impl MusicList {
    pub fn new(items: Vec<MusicItem>) -> Self {
        let items = items
            .into_iter()
            .enumerate()
            .map(|(i, item)| {
                MusicListItem::new(
                    i,
                    image::Handle::from_bytes(item.image),
                    item.title,
                    item.artist,
                    item.album,
                )
            })
            .collect();

        Self {
            items,
            selected: None,
        }
    }

    pub fn update(&mut self, message: MusicListMessage) {
        match message {
            MusicListMessage::ItemSelected(id) => {
                self.selected = Some(id);
                for (i, item) in self.items.iter_mut().enumerate() {
                    item.set_selected(i == id);
                }
            }
            MusicListMessage::SelectFolder => {}
        }
    }

    pub fn view(&self) -> Element<'_, MusicListMessage> {
        let list: Vec<Element<'_, MusicListMessage>> = self
            .items
            .iter()
            .map(|item| {
                item.view().map(|msg| match msg {
                    MusicListItemMessage::ItemClicked(id) => MusicListMessage::ItemSelected(id),
                })
            })
            .collect();

        let content = column(list)
            .spacing(8.0)
            .align_x(Alignment::Center)
            .width(Length::Fill);

        let scroll = scrollable(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(|_theme, status| match status {
                iced::widget::scrollable::Status::Active { .. } => {
                    styles::scrollable::active(_theme)
                }
                iced::widget::scrollable::Status::Hovered { .. } => {
                    styles::scrollable::hovered(_theme)
                }
                iced::widget::scrollable::Status::Dragged { .. } => {
                    styles::scrollable::dragged(_theme)
                }
            });

        let list_panel = container(scroll)
            .padding(10.0)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(styles::container::panel);

        // 右下角悬浮按钮：选择音乐文件夹
        let float_btn = container(
            button(
                container(
                    svg(svg::Handle::from_memory(FOLDER_PLUS_ICON))
                        .width(24.0)
                        .height(24.0),
                )
                .align_x(Center)
                .align_y(Center)
                .width(Fill)
                .height(Fill),
            )
            .on_press(MusicListMessage::SelectFolder)
            .padding(15.0)
            .width(Length::Fixed(55.0))
            .height(Length::Fixed(55.0))
            .style(|_theme, _status| styles::button::selected(_theme, _status)),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Alignment::End)
        .align_y(Alignment::End)
        .padding(15.0);

        stack![list_panel, float_btn].into()
    }
}

impl Default for MusicList {
    fn default() -> Self {
        Self::new(vec![])
    }
}
