use std::collections::HashSet;
use std::sync::{Arc, Mutex};

use egui::{Align, Label, Layout, RichText, TextureHandle};
use tokio::runtime::Handle;

use crate::core::downloader::DownloadSpec;
use crate::core::formats::{format_duration, format_size};
use crate::core::instagram_extractor::{extract_instagram_info, InstagramMediaInfo};
use crate::core::instagram_url::normalize_instagram_url;
use crate::core::queue_manager::DownloadManager;
use crate::core::storage::Storage;

use super::theme::{
    is_compact, ThemePalette, CARD_TITLE_SIZE, LABEL_SIZE, META_SIZE, SECTION_TITLE_SIZE, SPACE_LG,
    SPACE_MD, SPACE_SM, SPACE_XS,
};
use super::widgets::{
    banner, card, chip_label, field_label, loading_indicator, page_header, poll_thumbnail_texture,
    preview_placeholder, primary_button, quiet_button, secondary_button, spawn_thumbnail_fetch,
    subtle_frame, text_input, BannerKind, ThumbnailResult,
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
    pending_thumb: Arc<Mutex<Option<ThumbnailResult>>>,
    thumb_texture: Option<TextureHandle>,
    thumb_failed: bool,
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
            thumb_failed: false,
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
                    self.thumb_failed = false;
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
        if poll_thumbnail_texture(
            ui.ctx(),
            "ig_thumb",
            &self.pending_thumb,
            &mut self.thumb_texture,
        ) {
            self.thumb_failed = true;
        }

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
                let compact = is_compact(ui);
                card(ui, p, |ui| {
                    ui.label(RichText::new("Post link").size(LABEL_SIZE).color(p.muted));
                    ui.add_space(SPACE_XS);

                    let mut clear_clicked = false;
                    let mut analyze_clicked = false;

                    let resp = if compact {
                        let resp = text_input(
                            ui,
                            &mut self.url_input,
                            "https://www.instagram.com/reel/...",
                            ui.available_width(),
                        );
                        ui.add_space(SPACE_SM);
                        ui.horizontal_wrapped(|ui| {
                            if quiet_button(ui, p, "Clear").clicked() {
                                clear_clicked = true;
                            }
                            ui.add_enabled_ui(!self.analyzing, |ui| {
                                let label = if self.analyzing {
                                    "Analyzing..."
                                } else {
                                    "Analyze"
                                };
                                if primary_button(ui, p, label).clicked() {
                                    analyze_clicked = true;
                                }
                            });
                            if self.analyzing {
                                loading_indicator(ui);
                            }
                        });
                        resp
                    } else {
                        ui.horizontal(|ui| {
                            let buttons_w = 76.0 + 112.0 + 32.0 + 16.0;
                            let input_w = (ui.available_width() - buttons_w).max(180.0);
                            let resp = text_input(
                                ui,
                                &mut self.url_input,
                                "https://www.instagram.com/reel/...",
                                input_w,
                            );
                            if quiet_button(ui, p, "Clear").clicked() {
                                clear_clicked = true;
                            }
                            ui.add_enabled_ui(!self.analyzing, |ui| {
                                let label = if self.analyzing {
                                    "Analyzing..."
                                } else {
                                    "Analyze"
                                };
                                if primary_button(ui, p, label).clicked() {
                                    analyze_clicked = true;
                                }
                            });
                            if self.analyzing {
                                loading_indicator(ui);
                            }
                            resp
                        })
                        .inner
                    };

                    if clear_clicked {
                        self.url_input.clear();
                        self.error_msg.clear();
                        self.status_msg.clear();
                        self.info = None;
                        self.thumb_texture = None;
                        self.thumb_failed = false;
                    }
                    if analyze_clicked
                        || (!self.analyzing
                            && resp.lost_focus()
                            && ui.input(|i| i.key_pressed(egui::Key::Enter)))
                    {
                        self.start_analyze(ui.ctx().clone());
                    }

                    if !self.error_msg.is_empty() {
                        ui.add_space(SPACE_MD);
                        banner(ui, p, BannerKind::Error, &self.error_msg);
                    }
                    if !self.status_msg.is_empty() {
                        ui.add_space(SPACE_MD);
                        banner(ui, p, BannerKind::Success, &self.status_msg);
                    }
                });

                // ---------------------------------------------------------
                // Preview + options
                // ---------------------------------------------------------
                if let Some(info) = self.info.clone() {
                    ui.add_space(SPACE_LG);
                    card(ui, p, |ui| {
                        let compact = is_compact(ui);
                        let preview_size = if compact {
                            let width = ui.available_width().min(320.0);
                            egui::vec2(width, width * 0.625)
                        } else {
                            egui::vec2(240.0, 150.0)
                        };

                        let preview = |ui: &mut egui::Ui| {
                            if let Some(tex) = &self.thumb_texture {
                                ui.image((tex.id(), preview_size));
                            } else {
                                preview_placeholder(
                                    ui,
                                    p,
                                    preview_size,
                                    if self.thumb_failed {
                                        "Preview unavailable"
                                    } else {
                                        "Loading preview..."
                                    },
                                    !self.thumb_failed,
                                );
                            }
                        };
                        let details = |ui: &mut egui::Ui| {
                            ui.horizontal_wrapped(|ui| {
                                chip_label(ui, p, &info.content_type.to_uppercase());
                            });
                            ui.add_space(SPACE_XS);
                            ui.add(
                                Label::new(
                                    RichText::new(&info.title)
                                        .size(CARD_TITLE_SIZE)
                                        .strong()
                                        .color(p.text),
                                )
                                .wrap(),
                            );
                            ui.add_space(SPACE_XS);
                            ui.add(
                                Label::new(
                                    RichText::new(format!(
                                        "{} · {}",
                                        info.uploader,
                                        info.duration_text()
                                    ))
                                    .size(LABEL_SIZE)
                                    .color(p.muted),
                                )
                                .wrap(),
                            );
                        };

                        if compact {
                            preview(ui);
                            ui.add_space(SPACE_MD);
                            details(ui);
                        } else {
                            ui.horizontal(|ui| {
                                preview(ui);
                                ui.add_space(SPACE_MD);
                                ui.vertical(|ui| details(ui));
                            });
                        }

                        if info.is_carousel() {
                            ui.add_space(SPACE_LG);
                            ui.horizontal_wrapped(|ui| {
                                ui.label(
                                    RichText::new(format!(
                                        "Carousel items ({} of {} selected)",
                                        self.selected_items.len(),
                                        info.items.len()
                                    ))
                                    .size(LABEL_SIZE)
                                    .strong()
                                    .color(p.text),
                                );
                                if quiet_button(ui, p, "Select all").clicked() {
                                    self.selected_items =
                                        info.items.iter().map(|i| i.index).collect();
                                }
                                if quiet_button(ui, p, "Select none").clicked() {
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

                        ui.add_space(SPACE_LG);
                        ui.label(
                            RichText::new("Download options")
                                .size(SECTION_TITLE_SIZE)
                                .strong()
                                .color(p.text),
                        );
                        ui.add_space(SPACE_MD);

                        let browse_w = 76.0 + 8.0;
                        if compact {
                            ui.label(RichText::new("Folder").size(LABEL_SIZE).color(p.muted));
                            ui.add_space(SPACE_XS);
                            ui.horizontal(|ui| {
                                let input_w = (ui.available_width() - browse_w).max(180.0);
                                text_input(ui, &mut self.outdir, "", input_w);
                                if secondary_button(ui, p, "Browse").clicked() {
                                    if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                                        self.outdir = dir.to_string_lossy().into_owned();
                                    }
                                }
                            });
                        } else {
                            ui.horizontal(|ui| {
                                field_label(ui, p, "Folder", OPTION_LABEL_WIDTH);
                                let input_w = (ui.available_width() - browse_w).max(180.0);
                                text_input(ui, &mut self.outdir, "", input_w);
                                if secondary_button(ui, p, "Browse").clicked() {
                                    if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                                        self.outdir = dir.to_string_lossy().into_owned();
                                    }
                                }
                            });
                        }

                        ui.add_space(SPACE_MD);
                        if compact {
                            ui.label(
                                RichText::new("Filename").size(LABEL_SIZE).color(p.muted),
                            );
                            ui.add_space(SPACE_XS);
                            text_input(
                                ui,
                                &mut self.custom_name,
                                "Optional custom filename",
                                ui.available_width(),
                            );
                        } else {
                            ui.horizontal(|ui| {
                                field_label(ui, p, "Filename", OPTION_LABEL_WIDTH);
                                let input_w = ui.available_width();
                                text_input(
                                    ui,
                                    &mut self.custom_name,
                                    "Optional custom filename",
                                    input_w,
                                );
                            });
                        }

                        let can_download = !self.selected_items.is_empty();
                        if !can_download {
                            ui.add_space(SPACE_MD);
                            ui.add(
                                Label::new(
                                    RichText::new("Select at least one carousel item to download.")
                                        .size(META_SIZE)
                                        .color(p.muted),
                                )
                                .wrap(),
                            );
                        }

                        ui.add_space(SPACE_MD);
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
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
