// Windows 下使用 GUI 子系统，避免从快捷方式启动时额外弹出黑色终端窗口
#![cfg_attr(windows, windows_subsystem = "windows")]

use shen_eternity_music::ui::app;

fn main() {
    app::run_app();
}
