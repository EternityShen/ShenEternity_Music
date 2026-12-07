use iced::widget::text;
use iced::*;

/// Lable 消息
#[derive(Debug)]
pub enum LableMessage {
    Update { text: String },
}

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
                r: 0.6,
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
                r: 0.6,
                g: 0.3,
                b: 0.4,
                a: 1.0,
            },
            size: 40.0,
            font: font::Weight::Bold,
        }
    }

    /// 更新方法
    pub fn update(&mut self, message: LableMessage) {
        match message {
            LableMessage::Update { text } => {
                self.text = text;
            }
        }
    }

    /// 设置 颜色
    pub fn set_color(&mut self, r: f32, g: f32, b: f32, a: f32) {
        self.color = Color { r, g, b, a };
    }

    /// 设置 字体大小
    pub fn set_font_size(&mut self, size: f32) {
        self.size = size;
    }

    /// 设置 字体字体
    pub fn set_font_font(&mut self, widget: font::Weight) {
        self.font = widget;
    }

    /// 显示方法
    pub fn view(&self) -> Element<'_, LableMessage> {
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
