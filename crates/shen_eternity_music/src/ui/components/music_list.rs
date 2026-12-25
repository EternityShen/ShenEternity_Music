use iced::widget::{column, container, image, scrollable};
use iced::{Alignment, Element, Length};

use crate::ui::components::widgets::music_list_item::{
    MusicListItem, MusicListItemMessage,
};
use crate::ui::styles;
use crate::utils::music::MusicItem;

#[derive(Debug, Clone)]
pub enum MusicListMessage {
    ItemSelected(usize),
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
        }
    }

    pub fn selected_item(&self) -> Option<usize> {
        self.selected
    }

    pub fn view(&self) -> Element<'_, MusicListMessage> {
        let list: Vec<Element<'_, MusicListMessage>> = self
            .items
            .iter()
            .map(|item| {
                item.view().map(|msg| match msg {
                    MusicListItemMessage::ItemClicked(id) => {
                        MusicListMessage::ItemSelected(id)
                    }
                })
            })
            .collect();

        let content = column(list)
            .spacing(8.0)
            .align_x(Alignment::Center)
            .width(Length::Fill);

        let scroll = scrollable(content)
            .width(Length::Fill)
            .height(Length::Fill);

        container(scroll)
            .padding(10.0)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(styles::container::panel)
            .into()
    }
}

impl Default for MusicList {
    fn default() -> Self {
        Self::new(vec![])
    }
}
