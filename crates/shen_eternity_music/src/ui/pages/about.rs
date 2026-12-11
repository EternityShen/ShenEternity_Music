use iced::widget::{Space, button, column, container, image, scrollable, text};
use iced::{Alignment, Background, Border, Color, Element, Length, Shadow, Task};

use kgmusic_api::{MusicSource, QrCheck, QrCode, QrStatus, UserProfile};

/// About 页面消息
#[derive(Debug, Clone)]
pub enum AboutPageMessage {
    /// 刷新二维码
    RefreshQrCode,
    /// 二维码生成结果
    QrCodeGenerated(Result<QrCodeData, String>),
    /// 检查登录状态
    CheckLoginStatus,
    /// 登录状态检查结果
    LoginStatusChecked(Result<QrCheck, String>),
    /// 登出
    Logout,
    /// 登出结果
    LogoutResult(Result<(), String>),
}

/// 二维码数据（包含图片）
#[derive(Debug, Clone)]
struct QrCodeData {
    qr_code: QrCode,
    image_handle: image::Handle,
}

/// About 页面
pub struct AboutPage {
    storage_path: String,
    qr_code: Option<QrCode>,
    qr_image_handle: Option<image::Handle>,
    qr_status: QrStatus,
    qr_status_text: String,
    user_profile: Option<UserProfile>,
    is_checking_login: bool,
    is_logging_out: bool,
    error_message: Option<String>,
    show_qr_code: bool,
}

impl Default for AboutPage {
    fn default() -> Self {
        let storage_path = "./music_api".to_string();
        let music_api = MusicSource::new(&storage_path).expect("音源api初始化失败");

        let user_profile = if music_api.is_logged_in() {
            Some(music_api.user_profile())
        } else {
            None
        };

        Self {
            storage_path,
            qr_code: None,
            qr_image_handle: None,
            qr_status: QrStatus::Waiting,
            qr_status_text: "未生成二维码".to_string(),
            user_profile,
            is_checking_login: false,
            is_logging_out: false,
            error_message: None,
            show_qr_code: false,
        }
    }
}

impl AboutPage {
    /// 更新方法
    pub fn update(&mut self, message: AboutPageMessage) -> Task<AboutPageMessage> {
        match message {
            AboutPageMessage::RefreshQrCode => {
                self.show_qr_code = true;
                self.error_message = None;
                let storage_path = self.storage_path.clone();
                return Task::perform(
                    Self::create_qrcode_task(storage_path),
                    AboutPageMessage::QrCodeGenerated,
                );
            }
            AboutPageMessage::QrCodeGenerated(result) => {
                match result {
                    Ok(qr_data) => {
                        self.qr_code = Some(qr_data.qr_code);
                        self.qr_image_handle = Some(qr_data.image_handle);
                        self.qr_status = QrStatus::Waiting;
                        self.qr_status_text = "等待扫码...".to_string();
                        // 开始轮询登录状态
                        self.is_checking_login = true;
                        let storage_path = self.storage_path.clone();
                        return Task::perform(
                            Self::check_login_status_task(storage_path),
                            AboutPageMessage::LoginStatusChecked,
                        );
                    }
                    Err(e) => {
                        self.error_message = Some(format!("生成二维码失败: {}", e));
                        self.show_qr_code = false;
                    }
                }
                Task::none()
            }
            AboutPageMessage::CheckLoginStatus => {
                if self.qr_code.is_some() && !self.is_checking_login {
                    self.is_checking_login = true;
                    let storage_path = self.storage_path.clone();
                    return Task::perform(
                        Self::check_login_status_task(storage_path),
                        AboutPageMessage::LoginStatusChecked,
                    );
                }
                Task::none()
            }
            AboutPageMessage::LoginStatusChecked(result) => {
                self.is_checking_login = false;
                match result {
                    Ok(check) => {
                        self.qr_status = check.status;
                        self.qr_status_text = check.status.text().to_string();

                        match check.status {
                            QrStatus::Success => {
                                // 重新创建 MusicSource 获取最新用户信息
                                if let Ok(api) = MusicSource::new(&self.storage_path) {
                                    self.user_profile = Some(api.user_profile());
                                }
                                self.show_qr_code = false;
                                self.qr_code = None;
                                self.qr_image_handle = None;
                            }
                            QrStatus::Expired => {
                                self.show_qr_code = false;
                                self.qr_code = None;
                                self.qr_image_handle = None;
                                self.error_message = Some("二维码已过期，请重新生成".to_string());
                            }
                            QrStatus::Waiting | QrStatus::Scanned => {
                                // 继续轮询
                                self.is_checking_login = true;
                                let storage_path = self.storage_path.clone();
                                return Task::perform(
                                    Self::check_login_status_task(storage_path),
                                    AboutPageMessage::LoginStatusChecked,
                                );
                            }
                            QrStatus::Unknown(_) => {
                                self.error_message =
                                    Some(format!("未知状态: {}", check.status.text()));
                            }
                        }
                    }
                    Err(e) => {
                        self.error_message = Some(format!("检查登录状态失败: {}", e));
                    }
                }
                Task::none()
            }
            AboutPageMessage::Logout => {
                self.is_logging_out = true;
                let storage_path = self.storage_path.clone();
                return Task::perform(
                    Self::logout_task(storage_path),
                    AboutPageMessage::LogoutResult,
                );
            }
            AboutPageMessage::LogoutResult(result) => {
                self.is_logging_out = false;
                match result {
                    Ok(_) => {
                        self.user_profile = None;
                        self.error_message = None;
                    }
                    Err(e) => {
                        self.error_message = Some(format!("登出失败: {}", e));
                    }
                }
                Task::none()
            }
        }
    }

    /// 异步任务：创建二维码
    async fn create_qrcode_task(storage_path: String) -> Result<QrCodeData, String> {
        tokio::task::spawn_blocking(move || {
            let music_api = MusicSource::new(&storage_path).map_err(|e| e.to_string())?;
            let qr = music_api.create_qrcode().map_err(|e| e.to_string())?;
            let image_handle = image::Handle::from_bytes(qr.png.clone());
            Ok(QrCodeData {
                qr_code: qr,
                image_handle,
            })
        })
        .await
        .map_err(|e| e.to_string())?
    }

    /// 异步任务：检查登录状态
    async fn check_login_status_task(storage_path: String) -> Result<QrCheck, String> {
        tokio::task::spawn_blocking(move || {
            let music_api = MusicSource::new(&storage_path).map_err(|e| e.to_string())?;
            music_api.check_qrcode().map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())?
    }

    /// 异步任务：登出
    async fn logout_task(storage_path: String) -> Result<(), String> {
        tokio::task::spawn_blocking(move || {
            let music_api = MusicSource::new(&storage_path).map_err(|e| e.to_string())?;
            music_api.logout().map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())?
    }

    /// 显示方法
    pub fn view(&self) -> Element<'_, AboutPageMessage> {
        let content = column![
            // 标题区域
            self.title_section(),
            Space::new().height(20),
            // 主体内容
            if self.user_profile.is_some() {
                self.logged_in_section()
            } else {
                self.not_logged_in_section()
            },
            Space::new().height(20),
            // 错误信息
            self.error_section(),
            Space::new().height(20),
            // 应用信息
            self.app_info_section(),
        ]
        .spacing(10)
        .padding(20)
        .align_x(Alignment::Center);

        container(scrollable(content))
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .into()
    }

    /// 标题区域
    fn title_section(&self) -> Element<'_, AboutPageMessage> {
        container(
            text("关于")
                .size(32)
                .font(iced::Font {
                    weight: iced::font::Weight::Bold,
                    ..Default::default()
                })
                .color(Color::from_rgb(0.7, 0.3, 0.4)),
        )
        .width(Length::Fill)
        .align_x(Alignment::Center)
        .into()
    }

    /// 已登录区域
    fn logged_in_section(&self) -> Element<'_, AboutPageMessage> {
        if let Some(profile) = &self.user_profile {
            let avatar = column![
                text(&profile.nickname)
                    .size(24)
                    .font(iced::Font {
                        weight: iced::font::Weight::Bold,
                        ..Default::default()
                    })
                    .color(Color::from_rgb(0.2, 0.2, 0.2)),
                text(format!("用户ID: {}", profile.userid))
                    .size(14)
                    .color(Color::from_rgb(0.5, 0.5, 0.5)),
                text(format!("VIP等级: {}", profile.vip_type))
                    .size(14)
                    .color(Color::from_rgb(0.5, 0.5, 0.5)),
            ]
            .spacing(5)
            .align_x(Alignment::Center);

            let logout_button = if self.is_logging_out {
                button(text("登出中...").size(16))
                    .on_press_maybe(None::<AboutPageMessage>)
                    .padding([10, 20])
            } else {
                button(text("退出登录").size(16))
                    .on_press(AboutPageMessage::Logout)
                    .padding([10, 20])
                    .style(|theme: &iced::Theme, _status| {
                        let palette = theme.extended_palette();
                        button::Style {
                            background: Some(Background::Color(palette.danger.base.color)),
                            text_color: palette.danger.base.text,
                            border: Border::default().rounded(8),
                            shadow: Shadow::default(),
                            snap: false,
                        }
                    })
            };

            container(
                column![avatar, Space::new().height(20), logout_button,].align_x(Alignment::Center),
            )
            .padding(20)
            .style(|theme: &iced::Theme| {
                let palette = theme.extended_palette();
                container::Style {
                    background: Some(Background::Color(palette.background.weak.color)),
                    border: Border::default()
                        .color(palette.primary.strong.color)
                        .width(1)
                        .rounded(12),
                    shadow: Shadow::default(),
                    ..Default::default()
                }
            })
            .into()
        } else {
            Space::new().into()
        }
    }

    /// 未登录区域
    fn not_logged_in_section(&self) -> Element<'_, AboutPageMessage> {
        let qr_section = if self.show_qr_code {
            if let Some(qr_handle) = &self.qr_image_handle {
                column![
                    // 二维码图片
                    container(
                        image(qr_handle.clone())
                            .width(Length::Fixed(200.0))
                            .height(Length::Fixed(200.0))
                            .content_fit(iced::ContentFit::Cover)
                    )
                    .style(|theme: &iced::Theme| {
                        let palette = theme.extended_palette();
                        container::Style {
                            background: Some(Background::Color(Color::WHITE)),
                            border: Border::default()
                                .color(palette.primary.strong.color)
                                .width(2)
                                .rounded(8),
                            ..Default::default()
                        }
                    }),
                    Space::new().height(10),
                    // 状态文本
                    text(&self.qr_status_text)
                        .size(16)
                        .color(match self.qr_status {
                            QrStatus::Waiting => Color::from_rgb(0.2, 0.6, 0.2),
                            QrStatus::Scanned => Color::from_rgb(0.8, 0.6, 0.0),
                            QrStatus::Expired => Color::from_rgb(0.8, 0.2, 0.2),
                            QrStatus::Success => Color::from_rgb(0.2, 0.6, 0.2),
                            QrStatus::Unknown(_) => Color::from_rgb(0.5, 0.5, 0.5),
                        }),
                    Space::new().height(10),
                    // 刷新按钮
                    button(text("重新生成二维码").size(14))
                        .on_press(AboutPageMessage::RefreshQrCode)
                        .padding([8, 16]),
                ]
                .align_x(Alignment::Center)
                .spacing(10)
            } else {
                // 二维码生成中，显示加载状态
                column![
                    text("正在生成二维码...")
                        .size(16)
                        .color(Color::from_rgb(0.5, 0.5, 0.5)),
                ]
                .align_x(Alignment::Center)
            }
        } else {
            column![
                text("请使用酷狗概念版 APP 扫码登录")
                    .size(16)
                    .color(Color::from_rgb(0.5, 0.5, 0.5)),
                Space::new().height(10),
                button(text("生成登录二维码").size(16))
                    .on_press(AboutPageMessage::RefreshQrCode)
                    .padding([12, 24])
                    .style(|theme: &iced::Theme, _status| {
                        let palette = theme.extended_palette();
                        button::Style {
                            background: Some(Background::Color(palette.primary.base.color)),
                            text_color: palette.primary.base.text,
                            border: Border::default().rounded(8),
                            shadow: Shadow::default(),
                            snap: false,
                        }
                    }),
            ]
            .align_x(Alignment::Center)
            .spacing(10)
        };

        container(qr_section)
            .padding(20)
            .style(|theme: &iced::Theme| {
                let palette = theme.extended_palette();
                container::Style {
                    background: Some(Background::Color(palette.background.weak.color)),
                    border: Border::default()
                        .color(palette.primary.strong.color)
                        .width(1)
                        .rounded(12),
                    shadow: Shadow::default(),
                    ..Default::default()
                }
            })
            .into()
    }

    /// 错误信息区域
    fn error_section(&self) -> Element<'_, AboutPageMessage> {
        if let Some(error) = &self.error_message {
            container(text(error).size(14).color(Color::from_rgb(0.8, 0.2, 0.2)))
                .padding(10)
                .style(|theme: &iced::Theme| {
                    let palette = theme.extended_palette();
                    container::Style {
                        background: Some(Background::Color(palette.danger.weak.color)),
                        border: Border::default()
                            .color(palette.danger.strong.color)
                            .width(1)
                            .rounded(8),
                        ..Default::default()
                    }
                })
                .into()
        } else {
            Space::new().into()
        }
    }

    /// 应用信息区域
    fn app_info_section(&self) -> Element<'_, AboutPageMessage> {
        container(
            column![
                text("ShenEternityMusic")
                    .size(18)
                    .font(iced::Font {
                        weight: iced::font::Weight::Bold,
                        ..Default::default()
                    })
                    .color(Color::from_rgb(0.7, 0.3, 0.4)),
                Space::new().height(5),
                text("版本: 0.1.0")
                    .size(14)
                    .color(Color::from_rgb(0.5, 0.5, 0.5)),
                text("基于酷狗概念版音源")
                    .size(14)
                    .color(Color::from_rgb(0.5, 0.5, 0.5)),
                text("使用 Rust + Iced 构建")
                    .size(14)
                    .color(Color::from_rgb(0.5, 0.5, 0.5)),
                Space::new().height(10),
                text("github.com/EternityEternity")
                    .size(12)
                    .color(Color::from_rgb(0.6, 0.6, 0.6)),
            ]
            .align_x(Alignment::Center)
            .spacing(2),
        )
        .padding(20)
        .style(|theme: &iced::Theme| {
            let palette = theme.extended_palette();
            container::Style {
                background: Some(Background::Color(palette.background.weak.color)),
                border: Border::default()
                    .color(palette.primary.strong.color)
                    .width(1)
                    .rounded(12),
                shadow: Shadow::default(),
                ..Default::default()
            }
        })
        .into()
    }
}

