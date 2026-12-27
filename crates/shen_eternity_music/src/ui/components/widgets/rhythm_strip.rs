use iced::widget::{container, responsive, row, space};
use iced::*;

pub struct RhythmStrip {
    /// 当前显示的柱高
    data: Vec<f32>,
    /// 波形给出的目标柱高，tick 让 data 平滑地靠近它
    target: Vec<f32>,
}

impl Default for RhythmStrip {
    fn default() -> Self {
        Self {
            data: vec![0.0; 40],
            target: vec![0.0; 40],
        }
    }
}

impl RhythmStrip {
    pub fn set_data(&mut self, data: Vec<f32>) {
        self.target = data.into_iter().map(|v| v.clamp(0.0, 1.0)).collect();
        self.data.resize(self.target.len(), 0.0);
    }

    pub fn tick(&mut self) {
        for (cur, target) in self.data.iter_mut().zip(self.target.iter()) {
            *cur += (*target - *cur) * 0.35;
            if *cur < 0.001 {
                *cur = 0.0;
            }
        }
    }

    pub fn view<Message: 'static>(&self) -> Element<'static, Message> {
        let data = self.data.clone();
        responsive(move |size| {
            if data.is_empty() {
                return container(space()).width(Fill).height(Fill).into();
            }

            let data_len = data.len() as f32;

            // 窄窗口时间距自适应收缩
            let spacing = if data_len > 1.0 {
                ((size.width - data_len) / (data_len * 2.0)).clamp(0.0, 10.0)
            } else {
                0.0
            };
            let strip_width = ((size.width - (data_len - 1.0) * spacing) / data_len).max(1.0);

            let items: Vec<Element<'_, Message>> = data
                .iter()
                .map(|&i| {
                    container(
                        space::vertical()
                            .width(strip_width)
                            .height((size.height * i).max(1.0)),
                    )
                    .style(|_t| container::Style {
                        text_color: None,
                        background: Some(Background::Color(Color {
                            r: 0.8,
                            g: 0.4,
                            b: 0.5,
                            a: 0.5,
                        })),
                        border: Border::default(),
                        shadow: Shadow::default(),
                        snap: false,
                    })
                    .into()
                })
                .collect();

            let content = row(items).spacing(spacing).height(Fill).align_y(Bottom);

            container(content)
                .width(Fill)
                .height(Fill)
                .align_y(Bottom)
                .align_x(Center)
                .into()
        })
        .width(Fill)
        .height(Fill)
        .into()
    }
}
