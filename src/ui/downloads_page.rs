use std::path::Path;

use egui::{Label, RichText};

use crate::core::downloader::DownloadState;
use crate::core::formats::{format_eta, format_size, format_speed};
use crate::core::queue_manager::DownloadManager;

use super::theme::{
    ThemePalette, CARD_TITLE_SIZE, LABEL_SIZE, META_SIZE, SPACE_LG, SPACE_MD, SPACE_SM, SPACE_XS,
};
use super::widgets::{
    card_with_actions, chip_label, destructive_button, empty_state, page_header_with_actions,
    primary_button, quiet_button, secondary_button, status_badge,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuickStart {
    YouTube,
    Instagram,
}

pub struct DownloadsPage {
    manager: DownloadManager,
}

impl DownloadsPage {
    pub fn new(manager: DownloadManager) -> Self {
        Self { manager }
    }

    pub fn ui(
        &mut self,
        ui: &mut egui::Ui,
        p: &ThemePalette,
        quick_start: &mut Option<QuickStart>,
    ) {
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
                ui.add_enabled_ui(active_count > 0, |ui| {
                    if secondary_button(ui, p, "Pause all").clicked() {
                        self.manager.pause_all();
                    }
                });
                ui.add_enabled_ui(paused_count > 0, |ui| {
                    if secondary_button(ui, p, "Resume all").clicked() {
                        self.manager.resume_all();
                    }
                });
                ui.add_enabled_ui(terminal_count > 0, |ui| {
                    if destructive_button(ui, p, "Clear finished").clicked() {
                        self.manager.dismiss_finished();
                    }
                });
            },
        );

        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new("Queue")
                    .size(LABEL_SIZE)
                    .strong()
                    .color(p.text),
            );
            chip_label(ui, p, &format!("{active_count} active"));
            chip_label(ui, p, &format!("{queued_count} queued"));
            chip_label(ui, p, &format!("{done_count} completed"));
            if paused_count > 0 {
                chip_label(ui, p, &format!("{paused_count} paused"));
            }
        });
        ui.add_space(SPACE_LG);

        if tasks.is_empty() {
            empty_state(
                ui,
                p,
                "No downloads yet",
                "Analyze a YouTube or Instagram link to start a download. Progress appears here in real time.",
                |ui| {
                    if primary_button(ui, p, "Open YouTube").clicked() {
                        *quick_start = Some(QuickStart::YouTube);
                    }
                    if secondary_button(ui, p, "Open Instagram").clicked() {
                        *quick_start = Some(QuickStart::Instagram);
                    }
                },
            );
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

                    let (badge_color, badge_bg, bar_color) = match state {
                        DownloadState::Queued => (p.muted, p.surface2, p.muted),
                        DownloadState::Downloading | DownloadState::Processing => {
                            (p.info, p.info_bg, p.info)
                        }
                        DownloadState::Paused => (p.warning, p.warning_bg, p.warning),
                        DownloadState::Completed => (p.success, p.success_bg, p.success),
                        DownloadState::Failed | DownloadState::Cancelled => {
                            (p.danger, p.danger_bg, p.danger)
                        }
                    };

                    card_with_actions(
                        ui,
                        p,
                        |ui| {
                            if state == DownloadState::Completed && !filepath.is_empty() {
                                if quiet_button(ui, p, "Open").clicked() {
                                    let _ = open::that(&filepath);
                                }
                                if quiet_button(ui, p, "Folder").clicked() {
                                    if let Some(parent) = Path::new(&filepath).parent() {
                                        let _ = open::that(parent);
                                    }
                                }
                            }
                            if matches!(state, DownloadState::Failed | DownloadState::Cancelled)
                                && secondary_button(ui, p, "Retry").clicked()
                            {
                                self.manager.retry(&task_arc);
                            }
                            if state.is_active() && secondary_button(ui, p, "Pause").clicked() {
                                self.manager.pause(&task_arc);
                            }
                            if state == DownloadState::Paused
                                && secondary_button(ui, p, "Resume").clicked()
                            {
                                self.manager.resume(&task_arc);
                            }
                            if !state.is_terminal() && destructive_button(ui, p, "Cancel").clicked()
                            {
                                self.manager.cancel(&task_arc);
                            }
                            if state.is_terminal() && destructive_button(ui, p, "Remove").clicked()
                            {
                                self.manager.remove(&task_arc);
                            }
                        },
                        |ui| {
                            ui.horizontal_wrapped(|ui| {
                                let plat_label = if platform == "instagram" {
                                    "Instagram"
                                } else {
                                    "YouTube"
                                };
                                chip_label(ui, p, plat_label);
                                status_badge(ui, p, state.label(), badge_color, badge_bg);
                            });
                            ui.add_space(SPACE_SM);
                            ui.add(
                                Label::new(
                                    RichText::new(&title)
                                        .size(CARD_TITLE_SIZE)
                                        .strong()
                                        .color(p.text),
                                )
                                .wrap(),
                            );
                            ui.add_space(SPACE_XS);
                            ui.label(
                                RichText::new(format!("{quality_text} · {container}"))
                                    .size(META_SIZE)
                                    .color(p.muted),
                            );

                            ui.add_space(SPACE_MD);
                            let progress = (percent as f32) / 100.0;
                            ui.add(
                                egui::ProgressBar::new(progress)
                                    .desired_width(ui.available_width())
                                    .fill(bar_color)
                                    .show_percentage(),
                            );

                            ui.add_space(SPACE_SM);
                            if !error.is_empty() {
                                ui.add(
                                    Label::new(
                                        RichText::new(&error).color(p.danger).size(META_SIZE),
                                    )
                                    .wrap(),
                                );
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
                                ui.add(
                                    Label::new(
                                        RichText::new(details).color(p.muted).size(META_SIZE),
                                    )
                                    .wrap(),
                                );
                            }
                        },
                    );
                    ui.add_space(SPACE_MD);
                }
            });
    }
}
