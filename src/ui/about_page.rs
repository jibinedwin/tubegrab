use egui::{Label, RichText};

use crate::core::config;
use crate::core::ffmpeg_tools::{find_ffmpeg, find_yt_dlp};
use crate::core::storage::Storage;

use super::theme::{
    is_compact, ThemePalette, BODY_SIZE, LABEL_SIZE, SPACE_LG, SPACE_MD, SPACE_SM, SPACE_XS,
};
use super::widgets::{
    banner, brand_mark, card, form_row, page_header, secondary_button, section_header, BannerKind,
};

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
                card(ui, p, |ui| {
                    ui.horizontal(|ui| {
                        brand_mark(ui, p, 40.0);
                        ui.add_space(SPACE_SM);
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new(config::APP_NAME)
                                    .size(20.0)
                                    .strong()
                                    .color(p.text),
                            );
                            ui.add_space(SPACE_XS);
                            ui.label(
                                RichText::new(format!(
                                    "Version {} · Native Rust",
                                    config::APP_VERSION
                                ))
                                .size(LABEL_SIZE)
                                .color(p.muted),
                            );
                        });
                    });
                    ui.add_space(SPACE_MD);
                    ui.add(
                        Label::new(
                            RichText::new(
                                "Built with Rust, egui/eframe, Tokio, JSON storage, yt-dlp, and FFmpeg. No accounts, no trackers, no telemetry.",
                            )
                            .size(BODY_SIZE)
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

                card(ui, p, |ui| {
                    section_header(ui, p, "Environment");

                    let yt_dlp = find_yt_dlp().unwrap_or_else(|| "not found".to_string());
                    let ffmpeg = find_ffmpeg().unwrap_or_else(|| "not found".to_string());
                    let data_dir = self.storage.data_dir().to_string_lossy().into_owned();
                    let dl = self.storage.get_str("download_dir");
                    let compact = is_compact(ui);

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
                        form_row(ui, p, k, KEY_WIDTH, |ui| {
                            let label =
                                Label::new(RichText::new(&v).size(LABEL_SIZE).color(p.text));
                            if compact {
                                let _ = ui.add(label.wrap());
                            } else {
                                let _ = ui.add(label.truncate()).on_hover_text(v.as_str());
                            }
                        });
                    }
                });

                ui.add_space(SPACE_MD);

                card(ui, p, |ui| {
                    section_header(ui, p, "Usage and legal notice");
                    banner(
                        ui,
                        p,
                        BannerKind::Info,
                        "TubeGrab downloads only content that you own, have permission to download, or are otherwise legally authorised to access. It does not bypass DRM, paywalls, or access restrictions.",
                    );
                });

                ui.add_space(SPACE_LG);
            });
    }
}
