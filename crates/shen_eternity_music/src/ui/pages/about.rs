use iced::widget::{button, column, container, image, row, svg, text};
use iced::*;

use crate::ui::styles;

const ZZ_WECHAT: &[u8] = include_bytes!("../../../assets/zz_wechat.png");
const ZZ_ZFB: &[u8] = include_bytes!("../../../assets/zz_zfb.jpg");
const ICON: &[u8] = include_bytes!("../../../assets/icon.png");
const WEBSITE_ICON: &[u8] = include_bytes!("../../../assets/website.svg");
const GITHUB_ICON: &[u8] = include_bytes!("../../../assets/github.svg");

const WEBSITE_URL: &str = "https://sheneternity.cn";
const GITHUB_URL: &str = "https://github.com/EternityShen/ShenEternity_Music";

#[derive(Debug, Clone, Copy)]
pub enum AboutMessage {
    OpenWebsite,
    OpenGitHub,
}

impl AboutMessage {
    pub fn url(self) -> &'static str {
        match self {
            Self::OpenWebsite => WEBSITE_URL,
            Self::OpenGitHub => GITHUB_URL,
        }
    }
}

const TEXTCOLOR: Color = Color {
    r: 0.8,
    g: 0.4,
    b: 0.6,
    a: 0.9,
};

pub struct About {
    icon_image: image::Handle,
    zz_wechat_image: image::Handle,
    zz_zfb_image: image::Handle,
}

impl Default for About {
    fn default() -> Self {
        Self {
            icon_image: image::Handle::from_bytes(ICON),
            zz_wechat_image: image::Handle::from_bytes(ZZ_WECHAT),
            zz_zfb_image: image::Handle::from_bytes(ZZ_ZFB),
        }
    }
}

impl About {
    pub fn view(&self) -> Element<'_, AboutMessage> {
        let icon_image = image(self.icon_image.clone())
            .width(300.0)
            .height(300.0)
            .content_fit(ContentFit::Cover)
            .border_radius(30.0);

        let zz_wechat_image = image(self.zz_wechat_image.clone())
            .width(200.0)
            .height(200.0)
            .content_fit(ContentFit::Cover);

        let zz_zfb_image = image(self.zz_zfb_image.clone())
            .width(200.0)
            .height(200.0)
            .content_fit(ContentFit::Cover);

        let about_text = container(
            column![
                text("ShenEternityMusic").size(40.0).color(TEXTCOLOR),
                text("作者:ShenEternity").size(30.0).color(TEXTCOLOR),
                text("定位:轻量级本地音乐播放器")
                    .size(30.0)
                    .color(TEXTCOLOR),
                text("Rust+Iced").size(20.0).color(TEXTCOLOR)
            ]
            .spacing(10.0)
            .align_x(Center),
        )
        .align_y(Center)
        .align_x(Center);

        let website_btn = link_button(WEBSITE_ICON, "官网", AboutMessage::OpenWebsite);

        let github_btn = link_button(GITHUB_ICON, "GitHub", AboutMessage::OpenGitHub);

        let content = column![
            icon_image,
            about_text,
            row![website_btn, github_btn]
                .spacing(20.0)
                .align_y(Center),
            row![zz_wechat_image, zz_zfb_image]
                .spacing(30.0)
                .align_y(Center),
            text("如果乐意,请小的喝杯咖啡呗. OvO :)")
                .size(20.0)
                .color(TEXTCOLOR)
        ]
        .spacing(10.0)
        .align_x(Center);

        container(content)
            .width(Fill)
            .height(Fill)
            .align_x(Center)
            .align_y(Center)
            .into()
    }
}

fn link_button<'a>(
    icon: &'static [u8],
    label: &'a str,
    message: AboutMessage,
) -> Element<'a, AboutMessage> {
    button(
        row![
            svg(svg::Handle::from_memory(icon)).width(22.0).height(22.0),
            text(label).size(18.0).color(TEXTCOLOR),
        ]
        .spacing(10.0)
        .align_y(Center),
    )
    .on_press(message)
    .padding([10, 18])
    .style(styles::button::selected)
    .into()
}
