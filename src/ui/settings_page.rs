use egui::{Label, RichText};

use crate::core::config;
use crate::core::ffmpeg_tools::{ffmpeg_status, find_yt_dlp};
use crate::core::formats::{
    audio_quality_label, quality_label, AUDIO_BITRATES, AUDIO_CONTAINERS, VIDEO_CONTAINERS,
    VIDEO_HEIGHTS,
};
use crate::core::storage::Storage;

use super::theme::{ThemePalette, FIELD_WIDTH, LABEL_WIDTH, SPACE_LG, SPACE_MD, SPACE_SM};
use super::widgets::{
    card_frame, field_label, page_header, secondary_button, section_header, status_badge,
    text_input,
};

pub struct SettingsPage {
    storage: Storage,
}

impl SettingsPage {
    pub fn new(storage: Storage) -> Self {
        Self { storage }
    }

    fn folder_row(
        ui: &mut egui::Ui,
        p: &ThemePalette,
        storage: &Storage,
        label: &str,
        key: &str,
        with_open: bool,
    ) {
        let mut value = storage.get_str(key);
        ui.horizontal(|ui| {
            field_label(ui, p, label, LABEL_WIDTH);
            let resp = text_input(ui, &mut value, "", FIELD_WIDTH);
            if resp.lost_focus() {
                let trimmed = value.trim();
                if !trimmed.is_empty() && trimmed != storage.get_str(key) {
                    let _ = storage.set_str(key, trimmed);
                }
            }
            if secondary_button(ui, p, "Browse").clicked() {
                if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                    let dir_str = dir.to_string_lossy().into_owned();
                    let _ = storage.set_str(key, &dir_str);
                    value = dir_str;
                }
            }
            if with_open && secondary_button(ui, p, "Open").clicked() {
                let _ = open::that(&value);
            }
        });
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, p: &ThemePalette, dark_mode: &mut bool) {
        page_header(
            ui,
            p,
            "Settings",
            "Preferences are saved automatically to settings.json in the app data folder.",
        );

        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                // ---------------------------------------------------------
                // General
                // ---------------------------------------------------------
                card_frame(p).show(ui, |ui| {
                    section_header(ui, p, "General");

                    Self::folder_row(
                        ui,
                        p,
                        &self.storage,
                        "Download folder",
                        "download_dir",
                        true,
                    );
                    ui.add_space(SPACE_SM);
                    Self::folder_row(
                        ui,
                        p,
                        &self.storage,
                        "Instagram folder",
                        "ig_download_dir",
                        false,
                    );
                    ui.add_space(SPACE_SM);
                    Self::folder_row(ui, p, &self.storage, "Temporary folder", "temp_dir", false);
                    ui.add_space(SPACE_SM);

                    let mut max_c = self.storage.get_u64("max_concurrent", 2) as u32;
                    ui.horizontal(|ui| {
                        field_label(ui, p, "Simultaneous downloads", LABEL_WIDTH);
                        if ui
                            .add(
                                egui::DragValue::new(&mut max_c)
                                    .range(1..=5)
                                    .speed(0.1)
                                    .suffix(" downloads"),
                            )
                            .changed()
                        {
                            let _ = self.storage.set_u64("max_concurrent", max_c as u64);
                        }
                    });
                });

                ui.add_space(SPACE_MD);

                // ---------------------------------------------------------
                // Downloads
                // ---------------------------------------------------------
                card_frame(p).show(ui, |ui| {
                    section_header(ui, p, "Downloads");

                    let mut auto_name = self.storage.get_bool("auto_filename", true);
                    if ui
                        .checkbox(&mut auto_name, "Name files with the video title")
                        .changed()
                    {
                        let _ = self.storage.set_bool("auto_filename", auto_name);
                    }

                    ui.add_space(SPACE_SM);
                    let mut open_finish = self.storage.get_bool("open_folder_on_finish", false);
                    if ui
                        .checkbox(&mut open_finish, "Open download folder when finished")
                        .changed()
                    {
                        let _ = self.storage.set_bool("open_folder_on_finish", open_finish);
                    }

                    ui.add_space(SPACE_SM);
                    let mut vfmt = self.storage.get_str("video_format");
                    ui.horizontal(|ui| {
                        field_label(ui, p, "Default video format", LABEL_WIDTH);
                        egui::ComboBox::from_id_salt("set_vfmt")
                            .width(160.0)
                            .selected_text(vfmt.to_uppercase())
                            .show_ui(ui, |ui| {
                                for &ext in VIDEO_CONTAINERS {
                                    if ui
                                        .selectable_value(
                                            &mut vfmt,
                                            ext.to_string(),
                                            ext.to_uppercase(),
                                        )
                                        .clicked()
                                    {
                                        let _ = self.storage.set_str("video_format", ext);
                                    }
                                }
                            });
                    });

                    ui.add_space(SPACE_SM);
                    let mut vqual = self.storage.get_u64("video_quality", 0) as u32;
                    ui.horizontal(|ui| {
                        field_label(ui, p, "Default video quality", LABEL_WIDTH);
                        let text = if vqual == 0 {
                            "Best available".to_string()
                        } else {
                            quality_label(vqual)
                        };
                        egui::ComboBox::from_id_salt("set_vqual")
                            .width(160.0)
                            .selected_text(text)
                            .show_ui(ui, |ui| {
                                if ui
                                    .selectable_value(&mut vqual, 0, "Best available")
                                    .clicked()
                                {
                                    let _ = self.storage.set_u64("video_quality", 0);
                                }
                                for &h in VIDEO_HEIGHTS {
                                    if ui
                                        .selectable_value(&mut vqual, h, quality_label(h))
                                        .clicked()
                                    {
                                        let _ = self.storage.set_u64("video_quality", h as u64);
                                    }
                                }
                            });
                    });

                    ui.add_space(SPACE_SM);
                    let mut afmt = self.storage.get_str("audio_format");
                    ui.horizontal(|ui| {
                        field_label(ui, p, "Default audio format", LABEL_WIDTH);
                        egui::ComboBox::from_id_salt("set_afmt")
                            .width(160.0)
                            .selected_text(afmt.to_uppercase())
                            .show_ui(ui, |ui| {
                                for &ext in AUDIO_CONTAINERS {
                                    if ui
                                        .selectable_value(
                                            &mut afmt,
                                            ext.to_string(),
                                            ext.to_uppercase(),
                                        )
                                        .clicked()
                                    {
                                        let _ = self.storage.set_str("audio_format", ext);
                                    }
                                }
                            });
                    });

                    ui.add_space(SPACE_SM);
                    let mut aqual = self.storage.get_u64("audio_quality", 0) as u32;
                    ui.horizontal(|ui| {
                        field_label(ui, p, "Default audio bitrate", LABEL_WIDTH);
                        egui::ComboBox::from_id_salt("set_aqual")
                            .width(160.0)
                            .selected_text(audio_quality_label(aqual))
                            .show_ui(ui, |ui| {
                                if ui
                                    .selectable_value(&mut aqual, 0, audio_quality_label(0))
                                    .clicked()
                                {
                                    let _ = self.storage.set_u64("audio_quality", 0);
                                }
                                for &kbps in AUDIO_BITRATES {
                                    if ui
                                        .selectable_value(
                                            &mut aqual,
                                            kbps,
                                            audio_quality_label(kbps),
                                        )
                                        .clicked()
                                    {
                                        let _ = self.storage.set_u64("audio_quality", kbps as u64);
                                    }
                                }
                            });
                    });
                });

                ui.add_space(SPACE_MD);

                // ---------------------------------------------------------
                // Appearance
                // ---------------------------------------------------------
                card_frame(p).show(ui, |ui| {
                    section_header(ui, p, "Appearance");

                    if ui.checkbox(dark_mode, "Dark theme").changed() {
                        let theme_str = if *dark_mode { "dark" } else { "light" };
                        let _ = self.storage.set_str("theme", theme_str);
                    }
                });

                ui.add_space(SPACE_MD);

                // ---------------------------------------------------------
                // System
                // ---------------------------------------------------------
                card_frame(p).show(ui, |ui| {
                    section_header(ui, p, "System");

                    let (ff_ok, ff_msg) = ffmpeg_status();
                    ui.horizontal(|ui| {
                        field_label(ui, p, "FFmpeg", LABEL_WIDTH);
                        status_badge(
                            ui,
                            if ff_ok { "Available" } else { "Missing" },
                            if ff_ok { p.success } else { p.danger },
                        );
                        ui.add_space(SPACE_SM);
                        ui.add(
                            Label::new(RichText::new(ff_msg).size(12.0).color(p.muted)).truncate(),
                        );
                    });

                    ui.add_space(SPACE_SM);
                    let yt_dlp_path = find_yt_dlp();
                    ui.horizontal(|ui| {
                        field_label(ui, p, "yt-dlp", LABEL_WIDTH);
                        status_badge(
                            ui,
                            if yt_dlp_path.is_some() {
                                "Available"
                            } else {
                                "Missing"
                            },
                            if yt_dlp_path.is_some() {
                                p.success
                            } else {
                                p.danger
                            },
                        );
                        ui.add_space(SPACE_SM);
                        ui.add(
                            Label::new(
                                RichText::new(
                                    yt_dlp_path
                                        .unwrap_or_else(|| "Not found in bin/ or PATH".to_string()),
                                )
                                .size(12.0)
                                .color(p.muted),
                            )
                            .truncate(),
                        );
                    });

                    ui.add_space(SPACE_SM);
                    ui.horizontal(|ui| {
                        field_label(ui, p, "Version", LABEL_WIDTH);
                        ui.label(RichText::new(config::APP_VERSION).color(p.muted));
                    });
                });

                ui.add_space(SPACE_LG);
            });
    }
}
