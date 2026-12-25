use iced::widget::text_input::{Status, Style};
use iced::{Background, Border, Color};

const RADIUS: f32 = 6.0;

pub fn default(_theme: &iced::Theme, status: Status) -> Style {
    let base_border = Border {
        width: 1.0,
        color: Color {
            r: 0.8,
            g: 0.4,
            b: 0.6,
            a: 0.3,
        },
        radius: RADIUS.into(),
    };

    Style {
        background: Background::Color(Color {
            r: 0.1,
            g: 0.1,
            b: 0.1,
            a: 0.3,
        }),
        border: base_border,
        icon: Color {
            r: 0.8,
            g: 0.4,
            b: 0.6,
            a: 1.0,
        },
        placeholder: Color {
            r: 0.6,
            g: 0.6,
            b: 0.6,
            a: 0.6,
        },
        value: Color {
            r: 0.9,
            g: 0.9,
            b: 0.9,
            a: 1.0,
        },
        selection: Color {
            r: 0.8,
            g: 0.4,
            b: 0.6,
            a: 0.5,
        },
    }
    .with_status(status)
}

trait StyleExt {
    fn with_status(self, status: Status) -> Self;
}

impl StyleExt for Style {
    fn with_status(mut self, status: Status) -> Self {
        self.border = match status {
            Status::Active => Border {
                color: Color {
                    r: 0.8,
                    g: 0.4,
                    b: 0.6,
                    a: 0.3,
                },
                ..self.border
            },
            Status::Hovered => Border {
                color: Color {
                    r: 0.8,
                    g: 0.4,
                    b: 0.6,
                    a: 0.6,
                },
                ..self.border
            },
            Status::Focused { .. } => Border {
                color: Color {
                    r: 0.8,
                    g: 0.4,
                    b: 0.6,
                    a: 1.0,
                },
                width: 2.0,
                ..self.border
            },
            Status::Disabled => Border {
                color: Color {
                    r: 0.5,
                    g: 0.5,
                    b: 0.5,
                    a: 0.3,
                },
                ..self.border
            },
        };
        self
    }
}
