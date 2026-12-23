use std::path::Path;

use egui::{Label, RichText};

use crate::core::formats::{format_size, quality_label};
use crate::core::storage::{HistoryEntry, Storage};

use super::theme::{
    ThemePalette, CARD_TITLE_SIZE, LABEL_SIZE, META_SIZE, SPACE_LG, SPACE_MD, SPACE_SM, SPACE_XS,
};
use super::widgets::{
    card_with_actions, chip_label, destructive_button, empty_state, page_header_with_actions,
    quiet_button, secondary_button, segmented_button, text_input,
};

pub struct HistoryPage {
    storage: Storage,
    search_query: String,
    platform_filter: String,
    entries: Vec<HistoryEntry>,
    needs_reload: bool,
}

impl HistoryPage {
    pub fn new(storage: Storage) -> Self {
        Self {
            storage,
            search_query: String::new(),
            platform_filter: String::new(),
            entries: Vec::new(),
            needs_reload: true,
        }
    }

    pub fn mark_dirty(&mut self) {
        self.needs_reload = true;
    }

    fn reload(&mut self) {
        self.entries = self
            .storage
            .history(None, &self.search_query, &self.platform_filter)
            .unwrap_or_default();
        self.needs_reload = false;
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, p: &ThemePalette) {
        if self.needs_reload {
            self.reload();
        }

        let has_entries = !self.entries.is_empty();
        page_header_with_actions(
            ui,
            p,
            "Download history",
            "Every completed download is saved to your local history file.",
            |ui| {
                if secondary_button(ui, p, "Refresh").clicked() {
                    self.reload();
                }
                ui.add_enabled_ui(has_entries, |ui| {
                    if destructive_button(ui, p, "Clear all").clicked() {
                        let _ = self.storage.clear_history();
                        self.reload();
                    }
                });
            },
        );

        // Search and filter toolbar
        let mut reload = false;
        ui.label(
            RichText::new("Search history")
                .size(LABEL_SIZE)
                .color(p.muted),
        );
        ui.add_space(SPACE_XS);
        let resp = text_input(
            ui,
            &mut self.search_query,
            "Search title or channel",
            ui.available_width(),
        );
        if resp.changed() {
            reload = true;
        }

        ui.add_space(SPACE_SM);
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Platform").size(LABEL_SIZE).color(p.muted));
            let filters = [
                ("", "All"),
                ("youtube", "YouTube"),
                ("instagram", "Instagram"),
            ];
            for (value, label) in filters {
                if segmented_button(ui, p, self.platform_filter == value, label).clicked() {
                    self.platform_filter = value.to_string();
                    reload = true;
                }
            }
            if (!self.search_query.is_empty() || !self.platform_filter.is_empty())
                && quiet_button(ui, p, "Clear filters").clicked()
            {
                self.search_query.clear();
                self.platform_filter.clear();
                reload = true;
            }
        });
        if reload {
            self.reload();
        }
        ui.add_space(SPACE_LG);

        if self.entries.is_empty() {
            let has_filters =
                !self.search_query.trim().is_empty() || !self.platform_filter.is_empty();
            if has_filters {
                let mut clear_filters = false;
                empty_state(
                    ui,
                    p,
                    "No matching downloads",
                    "No history entries match your search or platform filter.",
                    |ui| {
                        if secondary_button(ui, p, "Clear filters").clicked() {
                            clear_filters = true;
                        }
                    },
                );
                if clear_filters {
                    self.search_query.clear();
                    self.platform_filter.clear();
                    self.reload();
                }
            } else {
                empty_state(
                    ui,
                    p,
                    "History is empty",
                    "Downloads that finish appear here with their file location and quality.",
                    |_ui| {},
                );
            }
            return;
        }

        let entries_snapshot = self.entries.clone();
        let mut deleted_id: Option<i64> = None;

        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for entry in entries_snapshot {
                    card_with_actions(
                        ui,
                        p,
                        |ui| {
                            if !entry.filepath.is_empty() {
                                if Path::new(&entry.filepath).exists()
                                    && quiet_button(ui, p, "Open").clicked()
                                {
                                    let _ = open::that(&entry.filepath);
                                }
                                if quiet_button(ui, p, "Folder").clicked() {
                                    if let Some(parent) = Path::new(&entry.filepath).parent() {
                                        let _ = open::that(parent);
                                    }
                                }
                            }
                            if destructive_button(ui, p, "Delete").clicked() {
                                deleted_id = Some(entry.id);
                            }
                        },
                        |ui| {
                            ui.add(
                                Label::new(
                                    RichText::new(&entry.title)
                                        .size(CARD_TITLE_SIZE)
                                        .strong()
                                        .color(p.text),
                                )
                                .wrap(),
                            );
                            ui.add_space(SPACE_SM);

                            let plat = if entry.platform == "instagram" {
                                "Instagram"
                            } else {
                                "YouTube"
                            };
                            let qual = if entry.mode == "audio" {
                                if entry.quality.is_empty() || entry.quality == "best" {
                                    "Best audio".to_string()
                                } else {
                                    format!("{} kbps", entry.quality)
                                }
                            } else if let Ok(h) = entry.quality.parse::<u32>() {
                                if h > 0 {
                                    quality_label(h)
                                } else {
                                    "Best available".to_string()
                                }
                            } else {
                                "Best available".to_string()
                            };
                            ui.horizontal_wrapped(|ui| {
                                chip_label(ui, p, plat);
                                chip_label(ui, p, &entry.container.to_uppercase());
                                chip_label(ui, p, &qual);
                                if entry.filesize > 0 {
                                    chip_label(ui, p, &format_size(entry.filesize));
                                }
                                ui.label(
                                    RichText::new(&entry.created_at)
                                        .size(META_SIZE)
                                        .color(p.muted),
                                );
                            });
                        },
                    );
                    ui.add_space(SPACE_MD);
                }
            });

        if let Some(id) = deleted_id {
            let _ = self.storage.delete_history(id);
            self.reload();
        }
    }
}
