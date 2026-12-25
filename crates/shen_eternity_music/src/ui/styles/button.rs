use iced::border::Radius;
use iced::widget::button::{Status, Style};
use iced::{Border, Color, Shadow, Theme};

const BGCOLOR: Color = Color {
    r: 0.9,
    g: 0.9,
    b: 0.9,
    a: 0.05,
};

const BORDERCOLOR: Color = Color {
    r: 0.9,
    g: 0.9,
    b: 0.9,
    a: 0.1,
};

const PRIMARY: Color = Color {
    r: 0.8,
    g: 0.4,
    b: 0.6,
    a: 1.0,
};

const RADIUS: f32 = 8.0;

fn bg_alpha(base: Color, status: Status) -> Color {
    let a = match status {
        Status::Hovered => (base.a + 0.08).min(1.0),
        Status::Pressed => (base.a + 0.15).min(1.0),
        _ => base.a,
    };
    Color {
        r: base.r,
        g: base.g,
        b: base.b,
        a,
    }
}

/// 普通按钮样式（淡背景 + 边框）
pub fn default(_theme: &Theme, status: Status) -> Style {
    Style {
        background: Some(iced::Background::Color(bg_alpha(BGCOLOR, status))),
        text_color: Color {
            r: 0.6,
            g: 0.6,
            b: 0.6,
            a: 1.0,
        },
        border: Border {
            width: 1.0,
            color: BORDERCOLOR,
            radius: Radius::new(RADIUS),
        },
        shadow: Shadow::default(),
        snap: false,
    }
}

/// 选中/激活按钮样式（紫色主色）
pub fn selected(_theme: &Theme, status: Status) -> Style {
    let base = Color {
        r: 0.8,
        g: 0.4,
        b: 0.6,
        a: 0.15,
    };
    Style {
        background: Some(iced::Background::Color(bg_alpha(base, status))),
        text_color: PRIMARY,
        border: Border {
            width: 2.0,
            color: Color {
                r: 0.8,
                g: 0.4,
                b: 0.6,
                a: 0.5,
            },
            radius: Radius::new(RADIUS),
        },
        shadow: Shadow::default(),
        snap: false,
    }
}

/// 完全透明按钮样式（用于头像/昵称上方的触发区域）
pub fn transparent(_theme: &Theme, _status: Status) -> Style {
    Style {
        background: None,
        border: Border::default(),
        shadow: Shadow::default(),
        text_color: Color::TRANSPARENT,
        snap: false,
    }
}
