use std::collections::HashSet;
use std::sync::{Arc, Mutex};

use egui::{ColorImage, Label, Layout, RichText, TextureHandle};
use tokio::runtime::Handle;

use crate::core::downloader::DownloadSpec;
use crate::core::formats::{format_duration, format_size};
use crate::core::instagram_extractor::{extract_instagram_info, InstagramMediaInfo};
use crate::core::instagram_url::normalize_instagram_url;
use crate::core::queue_manager::DownloadManager;
use crate::core::storage::Storage;

use super::theme::{ThemePalette, SPACE_LG, SPACE_MD, SPACE_SM};
use super::widgets::{
    banner, card_frame, chip_label, field_label, page_header, poll_thumbnail_texture,
    primary_button, secondary_button, spawn_thumbnail_fetch, subtle_frame, text_input,
};

const OPTION_LABEL_WIDTH: f32 = 64.0;

pub struct InstagramPage {
    storage: Storage,
    manager: DownloadManager,
    rt: Handle,
    url_input: String,
    analyzing: bool,
    error_msg: String,
    status_msg: String,
    info: Option<InstagramMediaInfo>,
    selected_items: HashSet<usize>,
    outdir: String,
    custom_name: String,
    pending_result: Arc<Mutex<Option<Result<InstagramMediaInfo, String>>>>,
    pending_thumb: Arc<Mutex<Option<ColorImage>>>,
    thumb_texture: Option<TextureHandle>,
}

impl InstagramPage {
    pub fn new(storage: Storage, manager: DownloadManager, rt: Handle) -> Self {
        let outdir = storage.get_str("ig_download_dir");
        Self {
            storage,
            manager,
            rt,
            url_input: String::new(),
            analyzing: false,
            error_msg: String::new(),
            status_msg: String::new(),
            info: None,
            selected_items: HashSet::new(),
            outdir,
            custom_name: String::new(),
            pending_result: Arc::new(Mutex::new(None)),
            pending_thumb: Arc::new(Mutex::new(None)),
            thumb_texture: None,
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, p: &ThemePalette, go_downloads: &mut bool) {
        if let Some(res) = self.pending_result.lock().unwrap().take() {
            self.analyzing = false;
            match res {
                Ok(info) => {
                    self.error_msg.clear();
                    self.selected_items = info.items.iter().map(|i| i.index).collect();
                    let thumb_url = info.thumbnail.clone();
                    self.info = Some(info);
                    self.thumb_texture = None;
                    spawn_thumbnail_fetch(
                        &self.rt,
                        thumb_url,
                        self.pending_thumb.clone(),
                        ui.ctx().clone(),
                    );
                }
                Err(err) => {
                    self.error_msg = err;
                }
            }
        }
        poll_thumbnail_texture(
            ui.ctx(),
            "ig_thumb",
            &self.pending_thumb,
            &mut self.thumb_texture,
        );

        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                page_header(
                    ui,
                    p,
                    "Instagram downloader",
                    "Download public Instagram Reels, video posts, and multi-video carousels in MP4.",
                );

                // ---------------------------------------------------------
                // Link form
                // ---------------------------------------------------------
                card_frame(p).show(ui, |ui| {
                    ui.label(RichText::new("Post link").size(13.0).color(p.muted));
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        let buttons_w = 76.0 + 112.0 + 16.0;
                        let input_w = (ui.available_width() - buttons_w).max(180.0);
                        let resp = text_input(
                            ui,
                            &mut self.url_input,
                            "https://www.instagram.com/reel/...",
                            input_w,
                        );
                        if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                            self.start_analyze(ui.ctx().clone());
                        }
                        if secondary_button(ui, p, "Clear").clicked() {
                            self.url_input.clear();
                            self.error_msg.clear();
                            self.status_msg.clear();
                            self.info = None;
                            self.thumb_texture = None;
                        }
                        ui.add_enabled_ui(!self.analyzing, |ui| {
                            let label = if self.analyzing {
                                "Analyzing..."
                            } else {
                                "Analyze"
                            };
                            if primary_button(ui, p, label).clicked() {
                                self.start_analyze(ui.ctx().clone());
                            }
                        });
                    });

                    if !self.error_msg.is_empty() {
                        ui.add_space(10.0);
                        banner(ui, &self.error_msg, p.danger);
                    }
                    if !self.status_msg.is_empty() {
                        ui.add_space(10.0);
                        banner(ui, &self.status_msg, p.success);
                    }
                });

                // ---------------------------------------------------------
                // Preview + options
                // ---------------------------------------------------------
                if let Some(info) = self.info.clone() {
                    ui.add_space(SPACE_LG);
                    card_frame(p).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            if let Some(tex) = &self.thumb_texture {
                                ui.image((tex.id(), egui::vec2(210.0, 136.0)));
                            } else {
                                subtle_frame(p).show(ui, |ui| {
                                    ui.allocate_ui(egui::vec2(186.0, 112.0), |ui| {
                                        ui.centered_and_justified(|ui| {
                                            ui.label(
                                                RichText::new("Loading preview...").color(p.muted),
                                            );
                                        });
                                    });
                                });
                            }
                            ui.add_space(SPACE_MD);
                            ui.vertical(|ui| {
                                chip_label(ui, p, &info.content_type.to_uppercase());
                                ui.add_space(6.0);
                                ui.add(
                                    Label::new(
                                        RichText::new(&info.title)
                                            .size(17.0)
                                            .strong()
                                            .color(p.text),
                                    )
                                    .truncate(),
                                );
                                ui.add_space(4.0);
                                ui.add(
                                    Label::new(
                                        RichText::new(format!(
                                            "{} · {}",
                                            info.uploader,
                                            info.duration_text()
                                        ))
                                        .size(13.0)
                                        .color(p.muted),
                                    )
                                    .truncate(),
                                );
                            });
                        });

                        if info.is_carousel() {
                            ui.add_space(SPACE_MD);
                            ui.separator();
                            ui.add_space(SPACE_MD);
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(format!(
                                        "Carousel items ({} of {} selected)",
                                        self.selected_items.len(),
                                        info.items.len()
                                    ))
                                    .size(13.0)
                                    .strong()
                                    .color(p.text),
                                );
                                ui.add_space(SPACE_SM);
                                if secondary_button(ui, p, "Select all").clicked() {
                                    self.selected_items =
                                        info.items.iter().map(|i| i.index).collect();
                                }
                                if secondary_button(ui, p, "Select none").clicked() {
                                    self.selected_items.clear();
                                }
                            });
                            ui.add_space(SPACE_SM);
                            ui.horizontal_wrapped(|ui| {
                                for item in &info.items {
                                    let mut checked = self.selected_items.contains(&item.index);
                                    subtle_frame(p).show(ui, |ui| {
                                        let sz = if item.filesize_approx > 0 {
                                            format!(" · {}", format_size(item.filesize_approx))
                                        } else {
                                            String::new()
                                        };
                                        let label = format!(
                                            "Video #{} ({}{})",
                                            item.index,
                                            format_duration(item.duration),
                                            sz
                                        );
                                        if ui.checkbox(&mut checked, label).changed() {
                                            if checked {
                                                self.selected_items.insert(item.index);
                                            } else {
                                                self.selected_items.remove(&item.index);
                                            }
                                        }
                                    });
                                }
                            });
                        }

                        ui.add_space(SPACE_MD);
                        ui.separator();
                        ui.add_space(SPACE_MD);

                        ui.horizontal(|ui| {
                            field_label(ui, p, "Folder", OPTION_LABEL_WIDTH);
                            let browse_w = 76.0 + 8.0;
                            let input_w = (ui.available_width() - browse_w).max(180.0);
                            text_input(ui, &mut self.outdir, "", input_w);
                            ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                                if secondary_button(ui, p, "Browse").clicked() {
                                    if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                                        self.outdir = dir.to_string_lossy().into_owned();
                                    }
                                }
                            });
                        });

                        ui.add_space(SPACE_MD);
                        ui.horizontal(|ui| {
                            field_label(ui, p, "Filename", OPTION_LABEL_WIDTH);
                            let input_w = ui.available_width().max(180.0);
                            text_input(
                                ui,
                                &mut self.custom_name,
                                "Optional custom filename",
                                input_w,
                            );
                        });

                        ui.add_space(SPACE_SM);
                        ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                            let can_download = !self.selected_items.is_empty();
                            ui.add_enabled_ui(can_download, |ui| {
                                let btn_text = if info.is_carousel() {
                                    format!("Download Selected ({})", self.selected_items.len())
                                } else {
                                    "Download MP4".to_string()
                                };
                                if primary_button(ui, p, &btn_text).clicked() {
                                    for item in info
                                        .items
                                        .iter()
                                        .filter(|i| self.selected_items.contains(&i.index))
                                    {
                                        let spec = DownloadSpec {
                                            url: info.url.clone(),
                                            video_id: item.video_id.clone(),
                                            title: item.title.clone(),
                                            channel: info.uploader.clone(),
                                            thumbnail: item.thumbnail.clone(),
                                            duration: item.duration,
                                            mode: "video".to_string(),
                                            height: 0,
                                            container: "mp4".to_string(),
                                            audio_kbps: 0,
                                            outdir: self.outdir.clone(),
                                            temp_dir: self.storage.get_str("temp_dir"),
                                            custom_name: if info.is_carousel() {
                                                String::new()
                                            } else {
                                                self.custom_name.trim().to_string()
                                            },
                                            ffmpeg: String::new(),
                                            auto_name: self.storage.get_bool("ig_auto_filename", true),
                                            platform: "instagram".to_string(),
                                            playlist_item: if info.is_carousel() {
                                                item.index
                                            } else {
                                                0
                                            },
                                        };
                                        self.manager.add_task(spec);
                                    }
                                    self.status_msg = "Added to downloads.".to_string();
                                    *go_downloads = true;
                                }
                            });
                        });
                    });
                }
            });
    }

    fn start_analyze(&mut self, ctx: egui::Context) {
        self.error_msg.clear();
        self.status_msg.clear();
        if let Err(e) = normalize_instagram_url(&self.url_input) {
            self.error_msg = e.to_string();
            return;
        }
        self.analyzing = true;
        let url = self.url_input.clone();
        let out = self.pending_result.clone();
        self.rt.spawn(async move {
            let res = extract_instagram_info(&url)
                .await
                .map_err(|e| e.to_string());
            *out.lock().unwrap() = Some(res);
            ctx.request_repaint();
        });
    }
}
