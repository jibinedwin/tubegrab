use std::path::Path;

use egui::{Label, RichText};

use crate::core::formats::{format_size, quality_label};
use crate::core::storage::{HistoryEntry, Storage};

use super::theme::{ThemePalette, SPACE_LG};
use super::widgets::{
    card_frame, card_with_actions, chip_label, page_header_with_actions, secondary_button,
    text_input,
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

        page_header_with_actions(
            ui,
            p,
            "Download history",
            "Every completed download is saved to your local history file.",
            |ui| {
                let has_entries = !self.entries.is_empty();
                ui.add_enabled_ui(has_entries, |ui| {
                    if secondary_button(ui, p, "Clear all").clicked() {
                        let _ = self.storage.clear_history();
                        self.reload();
                    }
                });
                if secondary_button(ui, p, "Refresh").clicked() {
                    self.reload();
                }
            },
        );

        // Search and filter toolbar
        let mut reload = false;
        ui.horizontal(|ui| {
            let combo_w = 156.0;
            let search_w = (ui.available_width() - combo_w - 8.0).max(180.0);
            let resp = text_input(
                ui,
                &mut self.search_query,
                "Search title or channel",
                search_w,
            );
            if resp.changed() {
                reload = true;
            }

            let plat_label = match self.platform_filter.as_str() {
                "youtube" => "YouTube",
                "instagram" => "Instagram",
                _ => "All platforms",
            };
            egui::ComboBox::from_id_salt("hist_plat")
                .width(combo_w)
                .selected_text(plat_label)
                .show_ui(ui, |ui| {
                    if ui
                        .selectable_value(&mut self.platform_filter, String::new(), "All platforms")
                        .clicked()
                    {
                        reload = true;
                    }
                    if ui
                        .selectable_value(
                            &mut self.platform_filter,
                            "youtube".to_string(),
                            "YouTube",
                        )
                        .clicked()
                    {
                        reload = true;
                    }
                    if ui
                        .selectable_value(
                            &mut self.platform_filter,
                            "instagram".to_string(),
                            "Instagram",
                        )
                        .clicked()
                    {
                        reload = true;
                    }
                });
        });
        if reload {
            self.reload();
        }
        ui.add_space(SPACE_LG);

        if self.entries.is_empty() {
            card_frame(p).show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(36.0);
                    ui.label(
                        RichText::new("History is empty")
                            .size(16.0)
                            .strong()
                            .color(p.text),
                    );
                    ui.add_space(6.0);
                    ui.add(
                        Label::new(
                            RichText::new(
                                "Downloads that finish appear here with their file location and quality.",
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
                            if secondary_button(ui, p, "Delete").clicked() {
                                deleted_id = Some(entry.id);
                            }
                            if !entry.filepath.is_empty() {
                                if secondary_button(ui, p, "Folder").clicked() {
                                    if let Some(parent) = Path::new(&entry.filepath).parent() {
                                        let _ = open::that(parent);
                                    }
                                }
                                if Path::new(&entry.filepath).exists()
                                    && secondary_button(ui, p, "Open").clicked()
                                {
                                    let _ = open::that(&entry.filepath);
                                }
                            }
                        },
                        |ui| {
                            ui.add(
                                Label::new(
                                    RichText::new(&entry.title)
                                        .size(14.5)
                                        .strong()
                                        .color(p.text),
                                )
                                .truncate(),
                            );
                            ui.add_space(6.0);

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
                                    RichText::new(&entry.created_at).size(11.5).color(p.muted),
                                );
                            });
                        },
                    );
                    ui.add_space(10.0);
                }
            });

        if let Some(id) = deleted_id {
            let _ = self.storage.delete_history(id);
            self.reload();
        }
    }
}
