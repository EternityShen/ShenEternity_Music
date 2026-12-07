use std::fs;

use iced::widget::image;
use iced::*;

/// AlbumImage 消息
#[derive(Debug)]
pub enum AlbumImageMessage {
    UpdateImageOfBytes(Vec<u8>),
    UpdateImageOfUrl(String),
    UpdateImageOfPath(String),
}

/// Album 图片
#[derive(Debug, Clone)]
pub struct AlbumImage {
    default_image_bytes: Vec<u8>,
    image_bytes: Vec<u8>,
    image_handle: image::Handle,
    width: f32,
    height: f32,
    fit: ContentFit,
}

impl Default for AlbumImage {
    fn default() -> Self {
        let image_bytes = include_bytes!("../../../../assets/icon.jpeg").to_vec();
        let image_handle = image::Handle::from_bytes(image_bytes.clone());
        Self {
            default_image_bytes: image_bytes.clone(),
            image_bytes,
            image_handle,
            width: 300.0,
            height: 300.0,
            fit: ContentFit::Cover,
        }
    }
}

impl AlbumImage {
    /// 更新方法
    pub fn update(&mut self, message: AlbumImageMessage) -> Task<AlbumImageMessage> {
        match message {
            AlbumImageMessage::UpdateImageOfBytes(bytes) => {
                self.image_bytes = bytes.clone();
                self.image_handle = image::Handle::from_bytes(bytes);
                Task::none()
            }
            AlbumImageMessage::UpdateImageOfUrl(_url) => {
                return Task::perform(async move { vec![] }, AlbumImageMessage::UpdateImageOfBytes);
            }
            AlbumImageMessage::UpdateImageOfPath(path) => {
                let image_bytes = match fs::read(&path) {
                    Ok(bytes) => bytes,
                    Err(_e) => self.default_image_bytes.clone(),
                };

                self.image_bytes = image_bytes.clone();
                self.image_handle = image::Handle::from_bytes(image_bytes);
                Task::none()
            }
        }
    }

    /// 设置对齐方式
    pub fn set_fit(&mut self, fit: ContentFit) {
        self.fit = fit;
    }

    /// 设置宽度
    pub fn set_width(&mut self, px: f32) {
        self.width = px;
    }

    /// 设置高度
    pub fn set_height(&mut self, px: f32) {
        self.height = px;
    }

    /// 显示方法
    pub fn view(&self) -> Element<'_, AlbumImageMessage> {
        image(self.image_handle.clone())
            .width(Length::Fixed(self.width))
            .height(Length::Fixed(self.height))
            .content_fit(self.fit)
            .into()
    }
}
