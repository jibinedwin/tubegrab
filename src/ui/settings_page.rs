use egui::{Label, RichText};

use crate::core::config;
use crate::core::ffmpeg_tools::{ffmpeg_status, find_yt_dlp};
use crate::core::formats::{
    audio_quality_label, quality_label, AUDIO_BITRATES, AUDIO_CONTAINERS, VIDEO_CONTAINERS,
    VIDEO_HEIGHTS,
};
use crate::core::storage::Storage;

use super::theme::{
    is_compact, ThemePalette, FIELD_WIDTH, LABEL_SIZE, LABEL_WIDTH, META_SIZE, SPACE_LG, SPACE_MD,
    SPACE_SM, SPACE_XS,
};
use super::widgets::{
    banner, card, field_label, form_row, page_header, quiet_button, secondary_button,
    section_header, segmented_button, status_badge, text_input, BannerKind,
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
        let mut save = false;
        let mut browse = false;
        let mut open_now = false;
        let mut add_buttons = |ui: &mut egui::Ui| {
            if secondary_button(ui, p, "Browse").clicked() {
                browse = true;
            }
            if with_open && quiet_button(ui, p, "Open").clicked() {
                open_now = true;
            }
        };

        if is_compact(ui) {
            ui.label(RichText::new(label).size(LABEL_SIZE).color(p.muted));
            ui.add_space(SPACE_XS);
            let resp = text_input(ui, &mut value, "", ui.available_width());
            if resp.lost_focus() {
                save = true;
            }
            ui.add_space(SPACE_SM);
            ui.horizontal_wrapped(|ui| add_buttons(ui));
        } else {
            ui.horizontal(|ui| {
                field_label(ui, p, label, LABEL_WIDTH);
                let resp = text_input(ui, &mut value, "", FIELD_WIDTH);
                if resp.lost_focus() {
                    save = true;
                }
                add_buttons(ui);
            });
        }

        if save {
            let trimmed = value.trim();
            if !trimmed.is_empty() && trimmed != storage.get_str(key) {
                let _ = storage.set_str(key, trimmed);
            }
        }
        if browse {
            if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                let dir_str = dir.to_string_lossy().into_owned();
                let _ = storage.set_str(key, &dir_str);
                value = dir_str;
            }
        }
        if open_now {
            let _ = open::that(&value);
        }
    }

    fn path_value(ui: &mut egui::Ui, p: &ThemePalette, value: &str) {
        let label = Label::new(RichText::new(value).size(META_SIZE).color(p.muted));
        if is_compact(ui) {
            let _ = ui.add(label.wrap());
        } else {
            let _ = ui.add(label.truncate()).on_hover_text(value);
        }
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
                card(ui, p, |ui| {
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

                    form_row(
                        ui,
                        p,
                        "Simultaneous downloads",
                        LABEL_WIDTH,
                        |ui| {
                            let mut max_c = self.storage.get_u64("max_concurrent", 2) as u32;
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
                        },
                    );
                });

                ui.add_space(SPACE_MD);

                // ---------------------------------------------------------
                // Downloads
                // ---------------------------------------------------------
                card(ui, p, |ui| {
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
                        let _ = self
                            .storage
                            .set_bool("open_folder_on_finish", open_finish);
                    }

                    ui.add_space(SPACE_SM);
                    form_row(ui, p, "Default video format", LABEL_WIDTH, |ui| {
                        let mut vfmt = self.storage.get_str("video_format");
                        egui::ComboBox::from_id_salt("set_vfmt")
                            .width(180.0)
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
                    form_row(ui, p, "Default video quality", LABEL_WIDTH, |ui| {
                        let mut vqual = self.storage.get_u64("video_quality", 0) as u32;
                        let text = if vqual == 0 {
                            "Best available".to_string()
                        } else {
                            quality_label(vqual)
                        };
                        egui::ComboBox::from_id_salt("set_vqual")
                            .width(180.0)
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
                                        let _ =
                                            self.storage.set_u64("video_quality", h as u64);
                                    }
                                }
                            });
                    });

                    ui.add_space(SPACE_SM);
                    form_row(ui, p, "Default audio format", LABEL_WIDTH, |ui| {
                        let mut afmt = self.storage.get_str("audio_format");
                        egui::ComboBox::from_id_salt("set_afmt")
                            .width(180.0)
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
                    form_row(ui, p, "Default audio bitrate", LABEL_WIDTH, |ui| {
                        let mut aqual = self.storage.get_u64("audio_quality", 0) as u32;
                        egui::ComboBox::from_id_salt("set_aqual")
                            .width(180.0)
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
                                        let _ =
                                            self.storage.set_u64("audio_quality", kbps as u64);
                                    }
                                }
                            });
                    });
                });

                ui.add_space(SPACE_MD);

                // ---------------------------------------------------------
                // Appearance
                // ---------------------------------------------------------
                card(ui, p, |ui| {
                    section_header(ui, p, "Appearance");

                    let mut next = *dark_mode;
                    form_row(ui, p, "Theme", LABEL_WIDTH, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            if segmented_button(ui, p, !*dark_mode, "Light").clicked() {
                                next = false;
                            }
                            if segmented_button(ui, p, *dark_mode, "Dark").clicked() {
                                next = true;
                            }
                        });
                    });
                    if next != *dark_mode {
                        *dark_mode = next;
                        let theme_str = if *dark_mode { "dark" } else { "light" };
                        let _ = self.storage.set_str("theme", theme_str);
                    }
                });

                ui.add_space(SPACE_MD);

                // ---------------------------------------------------------
                // System
                // ---------------------------------------------------------
                card(ui, p, |ui| {
                    section_header(ui, p, "System");

                    let (ff_ok, ff_msg) = ffmpeg_status();
                    form_row(ui, p, "FFmpeg", LABEL_WIDTH, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            status_badge(
                                ui,
                                p,
                                if ff_ok { "Available" } else { "Missing" },
                                if ff_ok { p.success } else { p.danger },
                                if ff_ok { p.success_bg } else { p.danger_bg },
                            );
                            Self::path_value(ui, p, &ff_msg);
                        });
                    });

                    ui.add_space(SPACE_SM);
                    let yt_dlp_path = find_yt_dlp();
                    let yt_ok = yt_dlp_path.is_some();
                    let yt_msg = yt_dlp_path.unwrap_or_else(|| "Not found in bin/ or PATH".to_string());
                    form_row(ui, p, "yt-dlp", LABEL_WIDTH, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            status_badge(
                                ui,
                                p,
                                if yt_ok { "Available" } else { "Missing" },
                                if yt_ok { p.success } else { p.danger },
                                if yt_ok { p.success_bg } else { p.danger_bg },
                            );
                            Self::path_value(ui, p, &yt_msg);
                        });
                    });

                    ui.add_space(SPACE_SM);
                    form_row(ui, p, "Version", LABEL_WIDTH, |ui| {
                        ui.label(
                            RichText::new(config::APP_VERSION)
                                .size(LABEL_SIZE)
                                .color(p.muted),
                        );
                    });

                    if !ff_ok || !yt_ok {
                        ui.add_space(SPACE_MD);
                        banner(
                            ui,
                            p,
                            BannerKind::Warning,
                            "Install FFmpeg and yt-dlp in the app's bin folder or add them to PATH, then restart.",
                        );
                    }
                });

                ui.add_space(SPACE_LG);
            });
    }
}
