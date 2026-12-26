#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod adb;
mod adb_features;
mod app;
mod clipboard_bridge;
mod companion_lan;
mod guide_data;
mod i18n;
mod models;
mod runtime_tools;

use app::MonitorApp;
use eframe::egui;

fn main() -> eframe::Result {
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Phone Task Manager · Beta 0.7.1")
        .with_decorations(false)
        .with_inner_size([1200.0, 800.0])
        .with_min_inner_size([980.0, 660.0]);

    if let Ok(icon) = eframe::icon_data::from_png_bytes(include_bytes!(
        "../../android-companion/res/mipmap-xxxhdpi/ic_launcher.png"
    )) {
        viewport = viewport.with_icon(icon);
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "MonitorTelefonoRust",
        options,
        Box::new(|cc| Ok(Box::new(MonitorApp::new(cc)))),
    )
}
