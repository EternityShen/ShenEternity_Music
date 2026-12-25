use iced::border::Radius;
use iced::widget::container::Style;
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

const BORDERWIDHT: f32 = 3.0;

const RADIUS: f32 = 20.0;

pub fn panel(_theme: &Theme) -> Style {
    Style {
        text_color: None,
        background: Some(iced::Background::Color(BGCOLOR)),
        border: Border {
            width: BORDERWIDHT,
            color: BORDERCOLOR,
            radius: Radius::new(RADIUS),
        },
        shadow: Shadow::default(),
        snap: false,
    }
}

pub fn item(_theme: &Theme) -> Style {
    Style {
        text_color: None,
        background: Some(iced::Background::Color(BGCOLOR)),
        border: Border {
            color: BORDERCOLOR,
            width: 1.0,
            radius: 10.0.into(),
        },
        shadow: Shadow::default(),
        snap: false,
    }
}

pub fn selected_item(_theme: &Theme) -> Style {
    Style {
        text_color: None,
        background: Some(iced::Background::Color(Color {
            r: 0.9,
            g: 0.9,
            b: 0.9,
            a: 0.2,
        })),
        border: Border {
            color: Color {
                r: 0.8,
                g: 0.4,
                b: 0.6,
                a: 1.0,
            },
            width: 2.0,
            radius: 10.0.into(),
        },
        shadow: Shadow::default(),
        snap: false,
    }
}
