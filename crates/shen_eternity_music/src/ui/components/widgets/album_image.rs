use iced::widget::image;
use iced::*;

/// Album 图片
#[derive(Debug, Clone)]
pub struct AlbumImage {
    default_image_bytes: Vec<u8>,
    image_bytes: Vec<u8>,
    image_handle: image::Handle,
    width: f32,
    height: f32,
    border_radius: f32,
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
            border_radius: 0.0,
            fit: ContentFit::Cover,
        }
    }
}

impl AlbumImage {
    pub fn new(bytes: Vec<u8>) -> Self {
        let image_handle = image::Handle::from_bytes(bytes.clone());
        let image_bytes = include_bytes!("../../../../assets/icon.jpeg").to_vec();
        Self {
            default_image_bytes: image_bytes.clone(),
            image_bytes,
            image_handle,
            width: 300.0,
            height: 300.0,
            border_radius: 0.0,
            fit: ContentFit::Cover,
        }
    }

    /// 将 &mut AlbumImage 转换为 AlbumImage
    pub fn take(&mut self) -> Self {
        std::mem::take(self)
    }

    /// 设置对齐方式
    pub fn set_fit(&mut self, fit: ContentFit) -> &mut Self {
        self.fit = fit;
        self
    }

    /// 设置宽度
    pub fn set_width(&mut self, px: f32) -> &mut Self {
        self.width = px;
        self
    }

    /// 设置高度
    pub fn set_height(&mut self, px: f32) -> &mut Self {
        self.height = px;
        self
    }

    /// 设置圆角
    pub fn set_border_radius(&mut self, px: f32) -> &mut Self {
        self.border_radius = px;
        self
    }

    /// 显示方法
    pub fn view<Message>(&self) -> Element<'_, Message> {
        image(self.image_handle.clone())
            .width(Length::Fixed(self.width))
            .height(Length::Fixed(self.height))
            .border_radius(self.border_radius)
            .content_fit(self.fit)
            .into()
    }
}
