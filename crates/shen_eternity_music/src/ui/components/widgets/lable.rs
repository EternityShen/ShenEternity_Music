use iced::widget::text;
use iced::*;

/// Lable
#[derive(Debug, Clone)]
pub struct Lable {
    text: String,
    color: Color,
    size: f32,
    font: font::Weight,
}

impl Default for Lable {
    fn default() -> Self {
        Self {
            text: String::from("ShenEternity"),
            color: Color {
                r: 0.7,
                g: 0.3,
                b: 0.4,
                a: 1.0,
            },
            size: 40.0,
            font: font::Weight::Bold,
        }
    }
}

impl Lable {
    /// 新建方法
    pub fn new(text: String) -> Self {
        Self {
            text,
            color: Color {
                r: 0.7,
                g: 0.3,
                b: 0.4,
                a: 1.0,
            },
            size: 40.0,
            font: font::Weight::Bold,
        }
    }

    /// 将 &mut Lable 转换为 Lable
    pub fn take(&mut self) -> Self {
        std::mem::take(self)
    }

    /// 设置 颜色
    pub fn set_color(&mut self, r: f32, g: f32, b: f32, a: f32) -> &mut Self {
        self.color = Color { r, g, b, a };
        self
    }

    /// 设置 字体大小
    pub fn set_font_size(&mut self, size: f32) -> &mut Self {
        self.size = size;
        self
    }

    /// 设置 字体字体
    pub fn set_font_font(&mut self, widget: font::Weight) -> &mut Self {
        self.font = widget;
        self
    }

    /// 更新内容
    pub fn update(&mut self, str: String) -> &mut Self {
        self.text = str;
        self
    }

    /// 显示方法
    pub fn view<Message>(&self) -> Element<'static, Message> {
        text(self.text.clone())
            .color(self.color)
            .size(self.size)
            .font(Font {
                weight: self.font,
                ..Font::default()
            })
            .into()
    }
}
