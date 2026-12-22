use egui::{Label, RichText};

use crate::core::config;
use crate::core::ffmpeg_tools::{find_ffmpeg, find_yt_dlp};
use crate::core::storage::Storage;

use super::theme::{ThemePalette, SPACE_MD, SPACE_SM};
use super::widgets::{card_frame, field_label, page_header, secondary_button, section_header};

const KEY_WIDTH: f32 = 150.0;

pub struct AboutPage {
    storage: Storage,
}

impl AboutPage {
    pub fn new(storage: Storage) -> Self {
        Self { storage }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, p: &ThemePalette) {
        page_header(
            ui,
            p,
            "About TubeGrab",
            "Native Rust desktop downloader for YouTube and Instagram.",
        );

        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                card_frame(p).show(ui, |ui| {
                    ui.label(
                        RichText::new(config::APP_NAME)
                            .size(20.0)
                            .strong()
                            .color(p.text),
                    );
                    ui.add_space(2.0);
                    ui.label(
                        RichText::new(format!(
                            "Version {} · Native Rust",
                            config::APP_VERSION
                        ))
                        .size(13.0)
                        .color(p.muted),
                    );
                    ui.add_space(SPACE_MD);
                    ui.add(
                        Label::new(
                            RichText::new(
                                "Built with Rust, egui/eframe, Tokio, JSON storage, yt-dlp, and FFmpeg. No accounts, no trackers, no telemetry.",
                            )
                            .size(13.5)
                            .color(p.text),
                        )
                        .wrap(),
                    );
                    ui.add_space(SPACE_MD);
                    if secondary_button(ui, p, "Open app data folder").clicked() {
                        let _ = open::that(config::app_data_dir());
                    }
                });

                ui.add_space(SPACE_MD);

                card_frame(p).show(ui, |ui| {
                    section_header(ui, p, "Environment");

                    let yt_dlp = find_yt_dlp().unwrap_or_else(|| "not found".to_string());
                    let ffmpeg = find_ffmpeg().unwrap_or_else(|| "not found".to_string());
                    let data_dir = self.storage.data_dir().to_string_lossy().into_owned();
                    let dl = self.storage.get_str("download_dir");

                    let rows = [
                        ("yt-dlp", yt_dlp),
                        ("FFmpeg", ffmpeg),
                        ("App data folder", data_dir),
                        ("Download folder", dl),
                    ];
                    for (i, (k, v)) in rows.into_iter().enumerate() {
                        if i > 0 {
                            ui.add_space(SPACE_SM);
                        }
                        ui.horizontal(|ui| {
                            field_label(ui, p, k, KEY_WIDTH);
                            ui.add(Label::new(RichText::new(v).size(13.0).color(p.text)).truncate());
                        });
                    }
                });

                ui.add_space(SPACE_MD);

                card_frame(p).show(ui, |ui| {
                    section_header(ui, p, "Usage and legal notice");
                    ui.add(
                        Label::new(
                            RichText::new(
                                "TubeGrab downloads only content that you own, have permission to download, or are otherwise legally authorised to access. It does not bypass DRM, paywalls, or access restrictions.",
                            )
                            .size(13.0)
                            .color(p.muted),
                        )
                        .wrap(),
                    );
                });
            });
    }
}
