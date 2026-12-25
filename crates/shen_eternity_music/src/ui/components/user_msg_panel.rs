use iced::widget::{button, column, container, image, row, text, text_input};
use iced::*;

use crate::ui::config::AppConfig;
use crate::ui::styles;

const DEFAULT_PROFILE_PICTURE: &[u8] = include_bytes!("../../../assets/icon.png");

#[derive(Debug, Clone)]
pub enum UserMsgMessage {
    EditProfile,
    CancelEdit,
    SelectAvatar,
    AvatarSelected(Option<std::path::PathBuf>),
    NameChanged(String),
    SaveName,
}

pub struct UserMsg {
    user_profile_picture: image::Handle,
    user_name: String,
    is_editing: bool,
    name_input: String,
    selected_avatar_path: Option<std::path::PathBuf>,
}

impl Default for UserMsg {
    fn default() -> Self {
        Self {
            user_profile_picture: image::Handle::from_bytes(DEFAULT_PROFILE_PICTURE),
            user_name: "ShenEternity".to_string(),
            is_editing: false,
            name_input: "ShenEternity".to_string(),
            selected_avatar_path: None,
        }
    }
}

impl UserMsg {
    pub fn new() -> Self {
        let config = AppConfig::load();

        let user_profile_picture = if let Some(path) = &config.user_profile_picture_path {
            image::Handle::from_path(path)
        } else {
            image::Handle::from_bytes(DEFAULT_PROFILE_PICTURE)
        };

        let user_name = config
            .user_name
            .unwrap_or_else(|| "ShenEternity".to_string());

        Self {
            user_profile_picture,
            user_name: user_name.clone(),
            is_editing: false,
            name_input: user_name,
            selected_avatar_path: None,
        }
    }

    pub fn update(&mut self, message: UserMsgMessage) -> Option<UserMsgCommand> {
        match message {
            UserMsgMessage::EditProfile => {
                self.is_editing = true;
                self.name_input = self.user_name.clone();
                self.selected_avatar_path = None;
                None
            }
            UserMsgMessage::CancelEdit => {
                self.is_editing = false;
                self.name_input = self.user_name.clone();
                self.selected_avatar_path = None;
                None
            }
            UserMsgMessage::SelectAvatar => Some(UserMsgCommand::OpenFileDialog),
            UserMsgMessage::AvatarSelected(path) => {
                if let Some(path) = path {
                    self.selected_avatar_path = Some(path.clone());
                    self.user_profile_picture = image::Handle::from_path(&path);
                }
                None
            }
            UserMsgMessage::NameChanged(value) => {
                self.name_input = value;
                None
            }
            UserMsgMessage::SaveName => {
                self.user_name = self.name_input.clone();
                self.is_editing = false;
                let config = AppConfig {
                    user_profile_picture_path: self
                        .selected_avatar_path
                        .clone()
                        .map(|p| p.to_string_lossy().to_string()),
                    user_name: Some(self.user_name.clone()),
                    music_folder_path: None,
                };
                let _ = config.save();
                None
            }
        }
    }

    pub fn view(&self) -> Element<'static, UserMsgMessage> {
        if self.is_editing {
            self.view_editing()
        } else {
            self.view_normal()
        }
    }

    fn view_normal(&self) -> Element<'static, UserMsgMessage> {
        let profile_picture_image = image(self.user_profile_picture.clone())
            .width(300.0)
            .height(300.0)
            .content_fit(ContentFit::Cover)
            .border_radius(30.0);

        let user_name = text(self.user_name.clone()).size(40.0).color(Color {
            r: 0.8,
            g: 0.5,
            b: 0.6,
            a: 0.8,
        });

        let avatar_btn = button(profile_picture_image)
            .on_press(UserMsgMessage::EditProfile)
            .style(|_theme, _status| styles::button::transparent(_theme, _status));

        let name_btn = button(user_name)
            .on_press(UserMsgMessage::EditProfile)
            .style(|_theme, _status| styles::button::transparent(_theme, _status));

        container(
            column![avatar_btn, name_btn]
                .spacing(10.0)
                .align_x(Center)
                .width(Fill),
        )
        .style(styles::container::panel)
        .align_y(Center)
        .align_x(Center)
        .width(Fill)
        .height(Fill)
        .into()
    }

    fn view_editing(&self) -> Element<'static, UserMsgMessage> {
        let profile_picture_image = image(self.user_profile_picture.clone())
            .width(200.0)
            .height(200.0)
            .border_radius(20.0);

        let select_avatar_btn = button(
            container(text("选择头像").size(16.0))
                .width(Fill)
                .height(Fill)
                .align_y(Center)
                .align_x(Center),
        )
        .on_press(UserMsgMessage::SelectAvatar)
        .padding(10.0)
        .width(Length::Fixed(120.0))
        .style(|_theme, _status| styles::button::default(_theme, _status));

        let name_input = text_input("输入昵称", &self.name_input)
            .on_input(UserMsgMessage::NameChanged)
            .on_submit(UserMsgMessage::SaveName)
            .padding(10.0)
            .width(Length::Fixed(300.0))
            .size(18.0)
            .style(|_theme, status| styles::text_input::default(_theme, status));

        let save_btn = button(
            container(text("保存").size(16.0))
                .width(Fill)
                .height(Fill)
                .align_y(Center)
                .align_x(Center),
        )
        .on_press(UserMsgMessage::SaveName)
        .padding(10.0)
        .width(Length::Fixed(80.0))
        .style(|_theme, _status| styles::button::selected(_theme, _status));

        let cancel_btn = button(
            container(text("取消").size(16.0))
                .width(Fill)
                .height(Fill)
                .align_y(Center)
                .align_x(Center),
        )
        .on_press(UserMsgMessage::CancelEdit)
        .padding(10.0)
        .width(Length::Fixed(80.0))
        .style(|_theme, _status| styles::button::default(_theme, _status));

        container(
            column![
                text("编辑资料").size(24.0).color(Color {
                    r: 0.8,
                    g: 0.5,
                    b: 0.6,
                    a: 0.8,
                }),
                profile_picture_image,
                select_avatar_btn,
                name_input,
                row![save_btn, cancel_btn].spacing(10.0),
            ]
            .spacing(15.0)
            .align_x(Center)
            .width(Fill),
        )
        .padding(10.0)
        .style(styles::container::panel)
        .align_y(Center)
        .align_x(Center)
        .width(Fill)
        .height(Fill)
        .into()
    }
}

#[derive(Debug, Clone)]
pub enum UserMsgCommand {
    OpenFileDialog,
    OpenFolderDialog,
}
