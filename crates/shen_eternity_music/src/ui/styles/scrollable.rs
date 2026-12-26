use iced::widget::scrollable::{Style, AutoScroll, Rail, Scroller};
use iced::widget::container;
use iced::{Background, Border, Color, Shadow, Theme};

const SCROLLBAR_BGCOLOR: Color = Color {
    r: 0.1,
    g: 0.1,
    b: 0.1,
    a: 0.15,
};

const SCROLLER_BGCOLOR: Color = Color {
    r: 0.8,
    g: 0.4,
    b: 0.6,
    a: 0.6,
};

const SCROLLER_BGCOLOR_HOVERED: Color = Color {
    r: 0.9,
    g: 0.5,
    b: 0.7,
    a: 0.8,
};

const BORDER_RADIUS: f32 = 4.0;

fn rail_style(bg: Option<Background>) -> Rail {
    Rail {
        background: bg,
        border: Border {
            width: 0.0,
            color: Color::TRANSPARENT,
            radius: 0.0.into(),
        },
        scroller: Scroller {
            background: Background::Color(SCROLLER_BGCOLOR),
            border: Border {
                width: 1.0,
                color: Color::TRANSPARENT,
                radius: BORDER_RADIUS.into(),
            },
        },
    }
}

pub fn default(_theme: &Theme) -> Style {
    Style {
        container: container::Style {
            text_color: None,
            background: None,
            border: Border {
                width: 0.0,
                color: Color::TRANSPARENT,
                radius: 0.0.into(),
            },
            shadow: Shadow::default(),
            snap: false,
        },
        vertical_rail: rail_style(Some(Background::Color(SCROLLBAR_BGCOLOR))),
        horizontal_rail: rail_style(None),
        gap: None,
        auto_scroll: AutoScroll {
            background: Background::Color(Color::TRANSPARENT),
            border: Border::default(),
            shadow: Shadow::default(),
            icon: Color::TRANSPARENT,
        },
    }
}

pub fn active(_theme: &Theme) -> Style {
    default(_theme)
}

pub fn hovered(_theme: &Theme) -> Style {
    Style {
        container: container::Style {
            text_color: None,
            background: None,
            border: Border {
                width: 0.0,
                color: Color::TRANSPARENT,
                radius: 0.0.into(),
            },
            shadow: Shadow::default(),
            snap: false,
        },
        vertical_rail: Rail {
            background: Some(Background::Color(SCROLLBAR_BGCOLOR)),
            border: Border {
                width: 0.0,
                color: Color::TRANSPARENT,
                radius: 0.0.into(),
            },
            scroller: Scroller {
                background: Background::Color(SCROLLER_BGCOLOR_HOVERED),
                border: Border {
                    width: 1.0,
                    color: Color::TRANSPARENT,
                    radius: BORDER_RADIUS.into(),
                },
            },
        },
        horizontal_rail: rail_style(None),
        gap: None,
        auto_scroll: AutoScroll {
            background: Background::Color(Color::TRANSPARENT),
            border: Border::default(),
            shadow: Shadow::default(),
            icon: Color::TRANSPARENT,
        },
    }
}

pub fn dragged(_theme: &Theme) -> Style {
    hovered(_theme)
}
