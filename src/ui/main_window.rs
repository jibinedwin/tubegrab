use eframe::egui::{
    self, Align, Align2, CornerRadius, CursorIcon, FontId, Layout, RichText, Sense,
};
use tokio::runtime::Runtime;

use crate::core::config;
use crate::core::queue_manager::DownloadManager;
use crate::core::storage::Storage;

use super::about_page::AboutPage;
use super::downloads_page::DownloadsPage;
use super::history_page::HistoryPage;
use super::home_page::HomePage;
use super::instagram_page::InstagramPage;
use super::settings_page::SettingsPage;
use super::theme::{apply_theme, palette, ThemePalette, PAGE_MAX_WIDTH, SPACE_SM, SPACE_XL};

const NAV_HEIGHT: f32 = 38.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Page {
    Youtube,
    Instagram,
    Downloads,
    History,
    Settings,
    About,
}

/// Sidebar navigation item drawn by hand so labels, badges and the active
/// highlight line up to the pixel.
fn sidebar_item(
    ui: &mut egui::Ui,
    p: &ThemePalette,
    label: &str,
    selected: bool,
    badge: Option<usize>,
    muted: bool,
) -> egui::Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, NAV_HEIGHT), Sense::click());
    let hovered = response.hovered();

    let painter = ui.painter();
    if selected {
        painter.rect_filled(rect, CornerRadius::same(8), p.accent);
    } else if hovered {
        painter.rect_filled(rect, CornerRadius::same(8), p.surface2);
    }

    let text_color = if selected {
        egui::Color32::WHITE
    } else if muted {
        p.muted
    } else {
        p.text
    };
    painter.text(
        egui::pos2(rect.left() + 12.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(14.0),
        text_color,
    );

    if let Some(count) = badge {
        let badge_rect = egui::Rect::from_center_size(
            egui::pos2(rect.right() - 24.0, rect.center().y),
            egui::vec2(26.0, 20.0),
        );
        let fill = if selected {
            egui::Color32::from_rgba_unmultiplied(255, 255, 255, 56)
        } else {
            p.surface
        };
        painter.rect_filled(badge_rect, CornerRadius::same(10), fill);
        let count_color = if selected {
            egui::Color32::WHITE
        } else {
            p.muted
        };
        painter.text(
            badge_rect.center(),
            Align2::CENTER_CENTER,
            count.to_string(),
            FontId::proportional(11.0),
            count_color,
        );
    }

    response.on_hover_cursor(CursorIcon::PointingHand)
}

pub struct TubeGrabApp {
    _rt: Runtime,
    storage: Storage,
    manager: DownloadManager,
    active_page: Page,
    dark_mode: bool,
    home_page: HomePage,
    instagram_page: InstagramPage,
    downloads_page: DownloadsPage,
    history_page: HistoryPage,
    settings_page: SettingsPage,
    about_page: AboutPage,
}

impl TubeGrabApp {
    pub fn new(cc: &eframe::CreationContext<'_>, rt: Runtime, storage: Storage) -> Self {
        let dark_mode = storage.get_str("theme") != "light";
        apply_theme(&cc.egui_ctx, dark_mode);

        let handle = rt.handle().clone();
        let manager = DownloadManager::new(storage.clone(), handle.clone());

        let home_page = HomePage::new(storage.clone(), manager.clone(), handle.clone());
        let instagram_page = InstagramPage::new(storage.clone(), manager.clone(), handle);
        let downloads_page = DownloadsPage::new(manager.clone());
        let history_page = HistoryPage::new(storage.clone());
        let settings_page = SettingsPage::new(storage.clone());
        let about_page = AboutPage::new(storage.clone());

        Self {
            _rt: rt,
            storage,
            manager,
            active_page: Page::Youtube,
            dark_mode,
            home_page,
            instagram_page,
            downloads_page,
            history_page,
            settings_page,
            about_page,
        }
    }
}

impl eframe::App for TubeGrabApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let prev_dark = self.dark_mode;
        let p = palette(self.dark_mode);

        let active_downloads = self
            .manager
            .tasks_snapshot()
            .iter()
            .filter(|t| t.lock().unwrap().state.is_active())
            .count();

        egui::SidePanel::left("sidebar")
            .exact_width(224.0)
            .frame(
                egui::Frame::new()
                    .fill(p.sidebar)
                    .stroke(egui::Stroke::new(1.0_f32, p.border))
                    .inner_margin(egui::Margin::same(16)),
            )
            .show(ctx, |ui| {
                // Brand
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(egui::vec2(32.0, 32.0), Sense::hover());
                    let painter = ui.painter();
                    painter.rect_filled(rect, CornerRadius::same(8), p.accent);
                    painter.text(
                        rect.center(),
                        Align2::CENTER_CENTER,
                        "T",
                        FontId::proportional(17.0),
                        egui::Color32::WHITE,
                    );
                    ui.add_space(2.0);
                    ui.vertical(|ui| {
                        ui.add_space(1.0);
                        ui.label(
                            RichText::new(config::APP_NAME)
                                .size(17.0)
                                .strong()
                                .color(p.text),
                        );
                        ui.label(RichText::new("Media Downloader").size(11.0).color(p.muted));
                    });
                });
                ui.add_space(SPACE_XL);

                // Main navigation
                let nav_items: [(Page, &str, Option<usize>); 5] = [
                    (Page::Youtube, "YouTube", None),
                    (Page::Instagram, "Instagram", None),
                    (
                        Page::Downloads,
                        "Downloads",
                        if active_downloads > 0 {
                            Some(active_downloads)
                        } else {
                            None
                        },
                    ),
                    (Page::History, "History", None),
                    (Page::Settings, "Settings", None),
                ];
                for (page, label, badge) in nav_items {
                    if sidebar_item(ui, &p, label, self.active_page == page, badge, false).clicked()
                    {
                        if page == Page::History {
                            self.history_page.mark_dirty();
                        }
                        self.active_page = page;
                    }
                    ui.add_space(4.0);
                }

                // Footer
                ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                    ui.label(
                        RichText::new(format!("v{} · local only", config::APP_VERSION))
                            .size(11.0)
                            .color(p.muted),
                    );
                    ui.add_space(SPACE_SM);
                    ui.separator();
                    ui.add_space(SPACE_SM);

                    let theme_label = if self.dark_mode {
                        "Switch to light mode"
                    } else {
                        "Switch to dark mode"
                    };
                    if sidebar_item(ui, &p, theme_label, false, None, true).clicked() {
                        self.dark_mode = !self.dark_mode;
                        let _ = self
                            .storage
                            .set_str("theme", if self.dark_mode { "dark" } else { "light" });
                    }
                    if sidebar_item(
                        ui,
                        &p,
                        "About",
                        self.active_page == Page::About,
                        None,
                        false,
                    )
                    .clicked()
                    {
                        self.active_page = Page::About;
                    }
                });
            });

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(p.window)
                    .inner_margin(egui::Margin::symmetric(28, 24)),
            )
            .show(ctx, |ui| {
                let avail = ui.available_rect_before_wrap();
                let content_w = avail.width().min(PAGE_MAX_WIDTH);
                let pad = ((avail.width() - content_w) * 0.5).max(0.0);
                let content_rect = egui::Rect::from_min_size(
                    egui::pos2(avail.left() + pad, avail.top()),
                    egui::vec2(content_w, avail.height()),
                );

                ui.allocate_new_ui(
                    egui::UiBuilder::new()
                        .max_rect(content_rect)
                        .layout(Layout::top_down(Align::Min)),
                    |ui| {
                        ui.set_width(content_w);
                        let mut go_downloads = false;
                        match self.active_page {
                            Page::Youtube => self.home_page.ui(ui, &p, &mut go_downloads),
                            Page::Instagram => {
                                self.instagram_page.ui(ui, &p, &mut go_downloads)
                            }
                            Page::Downloads => self.downloads_page.ui(ui, &p),
                            Page::History => self.history_page.ui(ui, &p),
                            Page::Settings => {
                                self.settings_page.ui(ui, &p, &mut self.dark_mode)
                            }
                            Page::About => self.about_page.ui(ui, &p),
                        }
                        if go_downloads {
                            self.active_page = Page::Downloads;
                        }
                    },
                );
            });

        if self.dark_mode != prev_dark {
            apply_theme(ctx, self.dark_mode);
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.manager.shutdown();
    }
}
