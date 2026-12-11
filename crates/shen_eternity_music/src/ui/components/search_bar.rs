use iced::widget::{button, row, text_input};
use iced::*;

#[derive(Debug, Clone)]
pub enum SearchBarMessage {
    InputChanged(String),
    SearchPressed,
}

pub struct SearchBar {
    input_value: String,
}

impl Default for SearchBar {
    fn default() -> Self {
        Self {
            input_value: String::new(),
        }
    }
}

impl SearchBar {
    pub fn take_value(&self) -> String {
        self.input_value.clone()
    }
    pub fn update(&mut self, message: SearchBarMessage) {
        match message {
            SearchBarMessage::InputChanged(value) => {
                self.input_value = value;
            }
            SearchBarMessage::SearchPressed => {
                // Handle search action
            }
        }
    }

    pub fn view(&self) -> Element<'_, SearchBarMessage> {
        let input = text_input("Search...", &self.input_value)
            .width(100.0)
            .on_input(SearchBarMessage::InputChanged)
            .on_submit(SearchBarMessage::SearchPressed);

        let button = button("Search")
            .on_press(SearchBarMessage::SearchPressed)
            .width(40.0)
            .height(40.0);

        row![input, button]
            .spacing(10)
            .width(Fill)
            .height(60.0)
            .into()
    }
}
