use iced::widget::{column, container, image, row, text};
use iced::*;

const ZZ_WECHAT: &[u8] = include_bytes!("../../../assets/zz_wechat.png");
const ZZ_ZFB: &[u8] = include_bytes!("../../../assets/zz_zfb.jpg");
const ICON: &[u8] = include_bytes!("../../../assets/icon.png");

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
    pub fn view<Message: 'static>(&self) -> Element<'_, Message> {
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

        let content = column![
            icon_image,
            about_text,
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
