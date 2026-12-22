#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tubegrab::core;
mod ui;

use crate::core::config;
use crate::core::storage::Storage;
use crate::ui::main_window::TubeGrabApp;

const ICON_SIZE: u32 = 128;
const ICON_RGBA: &[u8] = include_bytes!("../assets/icon.rgba");

fn main() -> eframe::Result<()> {
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("Failed to create Tokio runtime");

    let storage = Storage::open(
        &config::storage_dir(),
        &config::default_download_dir(),
        &config::default_temp_dir(),
    )
    .expect("Failed to open TubeGrab storage");

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1240.0, 820.0])
            .with_min_inner_size([1020.0, 700.0])
            .with_title(config::APP_TITLE)
            .with_icon(egui::IconData {
                rgba: ICON_RGBA.to_vec(),
                width: ICON_SIZE,
                height: ICON_SIZE,
            }),
        ..Default::default()
    };

    eframe::run_native(
        config::APP_NAME,
        options,
        Box::new(move |cc| Ok(Box::new(TubeGrabApp::new(cc, rt, storage)))),
    )
}
