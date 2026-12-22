use std::sync::{Arc, Mutex};

use egui::{ColorImage, Label, Layout, RichText, TextureHandle};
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

use super::theme::{ThemePalette, SPACE_LG, SPACE_MD, SPACE_SM};
use super::widgets::{
    banner, card_frame, chip_label, field_label, page_header, poll_thumbnail_texture,
    primary_button, secondary_button, segmented_button, spawn_thumbnail_fetch, subtle_frame,
    text_input,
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
    pending_thumb: Arc<Mutex<Option<ColorImage>>>,
    thumb_texture: Option<TextureHandle>,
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
            "yt_thumb",
            &self.pending_thumb,
            &mut self.thumb_texture,
        );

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
                card_frame(p).show(ui, |ui| {
                    ui.label(RichText::new("Video link").size(13.0).color(p.muted));
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        let buttons_w = 76.0 + 112.0 + 16.0;
                        let input_w = (ui.available_width() - buttons_w).max(180.0);
                        let resp = text_input(
                            ui,
                            &mut self.url_input,
                            "https://www.youtube.com/watch?v=...",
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

                    ui.add_space(10.0);
                    ui.label(
                        RichText::new("Download only content you own or have permission to save.")
                            .size(11.5)
                            .color(p.muted),
                    );
                });

                // ---------------------------------------------------------
                // Preview + options
                // ---------------------------------------------------------
                if let Some(info) = self.info.clone() {
                    ui.add_space(SPACE_LG);
                    card_frame(p).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            if let Some(tex) = &self.thumb_texture {
                                ui.image((tex.id(), egui::vec2(280.0, 158.0)));
                            } else {
                                subtle_frame(p).show(ui, |ui| {
                                    ui.allocate_ui(egui::vec2(256.0, 134.0), |ui| {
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
                                ui.add(
                                    Label::new(
                                        RichText::new(&info.title)
                                            .size(17.0)
                                            .strong()
                                            .color(p.text),
                                    )
                                    .truncate(),
                                );
                                if !info.channel.is_empty() {
                                    ui.add_space(4.0);
                                    ui.add(
                                        Label::new(
                                            RichText::new(&info.channel).size(13.0).color(p.muted),
                                        )
                                        .truncate(),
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
                            });
                        });

                        ui.add_space(SPACE_MD);
                        ui.separator();
                        ui.add_space(SPACE_MD);

                        ui.horizontal(|ui| {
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
                            ui.horizontal(|ui| {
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

                                ui.add_space(SPACE_MD);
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
                            ui.horizontal(|ui| {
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

                                ui.add_space(SPACE_MD);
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
                        ui.separator();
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
