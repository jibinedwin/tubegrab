use std::path::Path;

use egui::{Label, RichText};

use crate::core::downloader::DownloadState;
use crate::core::formats::{format_eta, format_size, format_speed};
use crate::core::queue_manager::DownloadManager;

use super::theme::{ThemePalette, SPACE_LG, SPACE_MD};
use super::widgets::{
    card_frame, card_with_actions, chip_label, page_header_with_actions, secondary_button,
    status_badge,
};

pub struct DownloadsPage {
    manager: DownloadManager,
}

impl DownloadsPage {
    pub fn new(manager: DownloadManager) -> Self {
        Self { manager }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, p: &ThemePalette) {
        let tasks = self.manager.tasks_snapshot();
        let active_count = tasks
            .iter()
            .filter(|t| t.lock().unwrap().state.is_active())
            .count();
        let queued_count = tasks
            .iter()
            .filter(|t| t.lock().unwrap().state == DownloadState::Queued)
            .count();
        let done_count = tasks
            .iter()
            .filter(|t| t.lock().unwrap().state == DownloadState::Completed)
            .count();
        let paused_count = tasks
            .iter()
            .filter(|t| t.lock().unwrap().state == DownloadState::Paused)
            .count();
        let terminal_count = tasks
            .iter()
            .filter(|t| t.lock().unwrap().state.is_terminal())
            .count();

        page_header_with_actions(
            ui,
            p,
            "Downloads",
            "Monitor active transfers, pause or resume, and open completed files.",
            |ui| {
                ui.add_enabled_ui(terminal_count > 0, |ui| {
                    if secondary_button(ui, p, "Clear finished").clicked() {
                        self.manager.dismiss_finished();
                    }
                });
                ui.add_enabled_ui(paused_count > 0, |ui| {
                    if secondary_button(ui, p, "Resume all").clicked() {
                        self.manager.resume_all();
                    }
                });
                ui.add_enabled_ui(active_count > 0, |ui| {
                    if secondary_button(ui, p, "Pause all").clicked() {
                        self.manager.pause_all();
                    }
                });
            },
        );

        ui.horizontal(|ui| {
            chip_label(ui, p, &format!("{active_count} active"));
            chip_label(ui, p, &format!("{queued_count} queued"));
            chip_label(ui, p, &format!("{done_count} completed"));
        });
        ui.add_space(SPACE_LG);

        if tasks.is_empty() {
            card_frame(p).show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(36.0);
                    ui.label(
                        RichText::new("No downloads yet")
                            .size(16.0)
                            .strong()
                            .color(p.text),
                    );
                    ui.add_space(6.0);
                    ui.add(
                        Label::new(
                            RichText::new(
                                "Analyze a YouTube or Instagram link and start a download. Progress appears here in real time.",
                            )
                            .size(13.0)
                            .color(p.muted),
                        )
                        .wrap(),
                    );
                    ui.add_space(36.0);
                });
            });
            return;
        }

        if active_count > 0 {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(200));
        }

        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for task_arc in tasks.into_iter().rev() {
                    let (
                        platform,
                        title,
                        quality_text,
                        container,
                        state,
                        stage,
                        percent,
                        downloaded,
                        total,
                        speed,
                        eta,
                        error,
                        filepath,
                    ) = {
                        let t = task_arc.lock().unwrap();
                        (
                            t.spec.platform.clone(),
                            t.spec.title.clone(),
                            t.spec.quality_text(),
                            t.spec.container.to_uppercase(),
                            t.state,
                            t.stage.clone(),
                            t.percent(),
                            t.downloaded,
                            t.total,
                            t.speed,
                            t.eta,
                            t.error.clone(),
                            t.filepath.clone(),
                        )
                    };

                    let badge_color = match state {
                        DownloadState::Queued => p.muted,
                        DownloadState::Downloading | DownloadState::Processing => p.info,
                        DownloadState::Paused => p.warning,
                        DownloadState::Completed => p.success,
                        DownloadState::Failed | DownloadState::Cancelled => p.danger,
                    };

                    card_with_actions(
                        ui,
                        p,
                        |ui| {
                            if state.is_terminal() && secondary_button(ui, p, "Remove").clicked() {
                                self.manager.remove(&task_arc);
                            }
                            if matches!(state, DownloadState::Failed | DownloadState::Cancelled)
                                && secondary_button(ui, p, "Retry").clicked()
                            {
                                self.manager.retry(&task_arc);
                            }
                            if state == DownloadState::Completed && !filepath.is_empty() {
                                if secondary_button(ui, p, "Folder").clicked() {
                                    if let Some(parent) = Path::new(&filepath).parent() {
                                        let _ = open::that(parent);
                                    }
                                }
                                if secondary_button(ui, p, "Open").clicked() {
                                    let _ = open::that(&filepath);
                                }
                            }
                            if !state.is_terminal() && secondary_button(ui, p, "Cancel").clicked() {
                                self.manager.cancel(&task_arc);
                            }
                            if state == DownloadState::Paused
                                && secondary_button(ui, p, "Resume").clicked()
                            {
                                self.manager.resume(&task_arc);
                            }
                            if state.is_active() && secondary_button(ui, p, "Pause").clicked() {
                                self.manager.pause(&task_arc);
                            }
                        },
                        |ui| {
                            ui.horizontal(|ui| {
                                let plat_label = if platform == "instagram" {
                                    "Instagram"
                                } else {
                                    "YouTube"
                                };
                                chip_label(ui, p, plat_label);
                                status_badge(ui, state.label(), badge_color);
                            });
                            ui.add_space(6.0);
                            ui.add(
                                Label::new(RichText::new(&title).size(15.0).strong().color(p.text))
                                    .truncate(),
                            );
                            ui.add_space(2.0);
                            ui.label(
                                RichText::new(format!("{quality_text} · {container}"))
                                    .size(12.0)
                                    .color(p.muted),
                            );

                            ui.add_space(SPACE_MD);
                            let progress = (percent as f32) / 100.0;
                            ui.add(
                                egui::ProgressBar::new(progress)
                                    .desired_width(ui.available_width())
                                    .show_percentage(),
                            );

                            ui.add_space(6.0);
                            if !error.is_empty() {
                                ui.label(RichText::new(&error).color(p.danger).size(12.0));
                            } else {
                                let details = if state == DownloadState::Downloading {
                                    format!(
                                        "{stage} · {} / {} · {} · ETA {}",
                                        format_size(downloaded),
                                        format_size(total),
                                        format_speed(speed),
                                        format_eta(eta)
                                    )
                                } else if state == DownloadState::Completed && total > 0 {
                                    format!("Completed · {}", format_size(total))
                                } else {
                                    stage
                                };
                                ui.label(RichText::new(details).color(p.muted).size(12.0));
                            }
                        },
                    );
                    ui.add_space(SPACE_MD);
                }
            });
    }
}
