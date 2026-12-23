use std::sync::{Arc, Mutex};

use egui::{Align, Label, Layout, RichText, TextureHandle};
use tokio::runtime::Handle;

use crate::core::downloader::DownloadSpec;
use crate::core::extractor::{extract_video_info, VideoInfo};
use crate::core::formats::{
    audio_quality_label, format_size, quality_label, AUDIO_BITRATES, AUDIO_CONTAINERS,
    VIDEO_CONTAINERS,
};
use crate::core::queue_manager::DownloadManager;
use crate::core::storage::Storage;
use crate::core::url_utils::normalize_url;

use super::theme::{
    is_compact, ThemePalette, CARD_TITLE_SIZE, LABEL_SIZE, META_SIZE, SECTION_TITLE_SIZE, SPACE_LG,
    SPACE_MD, SPACE_SM, SPACE_XS,
};
use super::widgets::{
    banner, card, chip_label, field_label, loading_indicator, page_header, poll_thumbnail_texture,
    preview_placeholder, primary_button, quiet_button, segmented_button, spawn_thumbnail_fetch,
    text_input, BannerKind, ThumbnailResult,
};

const OPTION_LABEL_WIDTH: f32 = 64.0;

pub struct HomePage {
    storage: Storage,
    manager: DownloadManager,
    rt: Handle,
    url_input: String,
    analyzing: bool,
    error_msg: String,
    status_msg: String,
    info: Option<VideoInfo>,
    mode: String,
    selected_height: u32,
    video_container: String,
    audio_container: String,
    selected_bitrate: u32,
    custom_name: String,
    pending_result: Arc<Mutex<Option<Result<VideoInfo, String>>>>,
    pending_thumb: Arc<Mutex<Option<ThumbnailResult>>>,
    thumb_texture: Option<TextureHandle>,
    thumb_failed: bool,
}

impl HomePage {
    pub fn new(storage: Storage, manager: DownloadManager, rt: Handle) -> Self {
        let video_container = storage.get_str("video_format");
        let audio_container = storage.get_str("audio_format");
        let selected_height = storage.get_u64("video_quality", 0) as u32;
        let selected_bitrate = storage.get_u64("audio_quality", 0) as u32;

        Self {
            storage,
            manager,
            rt,
            url_input: String::new(),
            analyzing: false,
            error_msg: String::new(),
            status_msg: String::new(),
            info: None,
            mode: "video".to_string(),
            selected_height,
            video_container: if video_container.is_empty() {
                "mp4".to_string()
            } else {
                video_container
            },
            audio_container: if audio_container.is_empty() {
                "mp3".to_string()
            } else {
                audio_container
            },
            selected_bitrate,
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
                    if self.selected_height > 0 && !info.heights.contains(&self.selected_height) {
                        self.selected_height = 0;
                    }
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
            "yt_thumb",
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
                    "Download YouTube media",
                    "Paste a YouTube link to inspect available video and audio streams.",
                );

                // ---------------------------------------------------------
                // Link form
                // ---------------------------------------------------------
                let compact = is_compact(ui);
                card(ui, p, |ui| {
                    ui.label(RichText::new("Video link").size(LABEL_SIZE).color(p.muted));
                    ui.add_space(SPACE_XS);

                    let mut clear_clicked = false;
                    let mut analyze_clicked = false;

                    let resp = if compact {
                        let resp = text_input(
                            ui,
                            &mut self.url_input,
                            "https://www.youtube.com/watch?v=...",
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
                                "https://www.youtube.com/watch?v=...",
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

                    ui.add_space(SPACE_MD);
                    ui.add(
                        Label::new(
                            RichText::new(
                                "Download only content you own or have permission to save.",
                            )
                            .size(META_SIZE)
                            .color(p.muted),
                        )
                        .wrap(),
                    );
                });

                // ---------------------------------------------------------
                // Preview + options
                // ---------------------------------------------------------
                if let Some(info) = self.info.clone() {
                    ui.add_space(SPACE_LG);
                    card(ui, p, |ui| {
                        let compact = is_compact(ui);
                        let preview_size = if compact {
                            let width = ui.available_width().min(360.0);
                            egui::vec2(width, width * 9.0 / 16.0)
                        } else {
                            egui::vec2(280.0, 158.0)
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
                            ui.add(
                                Label::new(
                                    RichText::new(&info.title)
                                        .size(CARD_TITLE_SIZE)
                                        .strong()
                                        .color(p.text),
                                )
                                .wrap(),
                            );
                            if !info.channel.is_empty() {
                                ui.add_space(SPACE_XS);
                                ui.add(
                                    Label::new(
                                        RichText::new(&info.channel)
                                            .size(LABEL_SIZE)
                                            .color(p.muted),
                                    )
                                    .wrap(),
                                );
                            }
                            ui.add_space(SPACE_MD);
                            ui.horizontal_wrapped(|ui| {
                                chip_label(ui, p, &info.duration_text());
                                if info.view_count > 0 {
                                    chip_label(ui, p, &format!("{} views", info.view_count));
                                }
                                if !info.audio_source.is_empty() {
                                    chip_label(ui, p, &info.audio_source);
                                }
                            });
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

                        ui.add_space(SPACE_LG);
                        ui.label(
                            RichText::new("Download options")
                                .size(SECTION_TITLE_SIZE)
                                .strong()
                                .color(p.text),
                        );
                        ui.add_space(SPACE_SM);
                        ui.horizontal_wrapped(|ui| {
                            if segmented_button(ui, p, self.mode == "video", "Video").clicked() {
                                self.mode = "video".to_string();
                            }
                            if segmented_button(ui, p, self.mode == "audio", "Audio only").clicked()
                            {
                                self.mode = "audio".to_string();
                            }
                        });
                        ui.add_space(SPACE_MD);

                        if self.mode == "video" {
                            ui.horizontal_wrapped(|ui| {
                                field_label(ui, p, "Quality", OPTION_LABEL_WIDTH);
                                let current_text = if self.selected_height == 0 {
                                    format!(
                                        "Best available (~{})",
                                        format_size(info.size_for_height(0))
                                    )
                                } else {
                                    format!(
                                        "{} (~{})",
                                        quality_label(self.selected_height),
                                        format_size(info.size_for_height(self.selected_height))
                                    )
                                };
                                egui::ComboBox::from_id_salt("yt_quality")
                                    .width(230.0)
                                    .selected_text(current_text)
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(
                                            &mut self.selected_height,
                                            0,
                                            format!(
                                                "Best available (~{})",
                                                format_size(info.size_for_height(0))
                                            ),
                                        );
                                        for &h in &info.heights {
                                            let sz = format_size(info.size_for_height(h));
                                            ui.selectable_value(
                                                &mut self.selected_height,
                                                h,
                                                format!("{} (~{sz})", quality_label(h)),
                                            );
                                        }
                                    });

                                ui.add_space(SPACE_SM);
                                field_label(ui, p, "Format", OPTION_LABEL_WIDTH);
                                egui::ComboBox::from_id_salt("yt_vcontainer")
                                    .width(120.0)
                                    .selected_text(self.video_container.to_uppercase())
                                    .show_ui(ui, |ui| {
                                        for &ext in VIDEO_CONTAINERS {
                                            ui.selectable_value(
                                                &mut self.video_container,
                                                ext.to_string(),
                                                ext.to_uppercase(),
                                            );
                                        }
                                    });
                            });
                        } else {
                            ui.horizontal_wrapped(|ui| {
                                field_label(ui, p, "Bitrate", OPTION_LABEL_WIDTH);
                                egui::ComboBox::from_id_salt("yt_abitrate")
                                    .width(230.0)
                                    .selected_text(format!(
                                        "{} (~{})",
                                        audio_quality_label(self.selected_bitrate),
                                        format_size(info.audio_size_for(self.selected_bitrate))
                                    ))
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(
                                            &mut self.selected_bitrate,
                                            0,
                                            format!(
                                                "Best available (~{})",
                                                format_size(info.audio_size_for(0))
                                            ),
                                        );
                                        for &kbps in AUDIO_BITRATES {
                                            let sz = format_size(info.audio_size_for(kbps));
                                            ui.selectable_value(
                                                &mut self.selected_bitrate,
                                                kbps,
                                                format!("{} (~{sz})", audio_quality_label(kbps)),
                                            );
                                        }
                                    });

                                ui.add_space(SPACE_SM);
                                field_label(ui, p, "Format", OPTION_LABEL_WIDTH);
                                egui::ComboBox::from_id_salt("yt_acontainer")
                                    .width(120.0)
                                    .selected_text(self.audio_container.to_uppercase())
                                    .show_ui(ui, |ui| {
                                        for &ext in AUDIO_CONTAINERS {
                                            ui.selectable_value(
                                                &mut self.audio_container,
                                                ext.to_string(),
                                                ext.to_uppercase(),
                                            );
                                        }
                                    });
                            });
                        }

                        ui.add_space(SPACE_MD);
                        if compact {
                            ui.label(RichText::new("Filename").size(LABEL_SIZE).color(p.muted));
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

                        ui.add_space(SPACE_MD);
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if primary_button(ui, p, "Download").clicked() {
                                let spec = DownloadSpec {
                                    url: info.url.clone(),
                                    video_id: info.video_id.clone(),
                                    title: info.title.clone(),
                                    channel: info.channel.clone(),
                                    thumbnail: info.thumbnail.clone(),
                                    duration: info.duration,
                                    mode: self.mode.clone(),
                                    height: if self.mode == "video" {
                                        self.selected_height
                                    } else {
                                        0
                                    },
                                    container: if self.mode == "video" {
                                        self.video_container.clone()
                                    } else {
                                        self.audio_container.clone()
                                    },
                                    audio_kbps: if self.mode == "audio" {
                                        self.selected_bitrate
                                    } else {
                                        0
                                    },
                                    outdir: self.storage.get_str("download_dir"),
                                    temp_dir: self.storage.get_str("temp_dir"),
                                    custom_name: self.custom_name.trim().to_string(),
                                    ffmpeg: String::new(),
                                    auto_name: self.storage.get_bool("auto_filename", true),
                                    platform: "youtube".to_string(),
                                    playlist_item: 0,
                                };
                                let (_task, created) = self.manager.add_task(spec);
                                self.status_msg = if created {
                                    "Added to downloads.".to_string()
                                } else {
                                    "Already in the download queue.".to_string()
                                };
                                *go_downloads = true;
                            }
                        });
                    });
                }
            });
    }

    fn start_analyze(&mut self, ctx: egui::Context) {
        self.error_msg.clear();
        self.status_msg.clear();
        if let Err(e) = normalize_url(&self.url_input) {
            self.error_msg = e.to_string();
            return;
        }
        self.analyzing = true;
        let url = self.url_input.clone();
        let out = self.pending_result.clone();
        self.rt.spawn(async move {
            let res = extract_video_info(&url).await.map_err(|e| e.to_string());
            *out.lock().unwrap() = Some(res);
            ctx.request_repaint();
        });
    }
}
