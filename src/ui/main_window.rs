use eframe::egui::{
    self, Align, Align2, CornerRadius, CursorIcon, FontId, Layout, RichText, Sense, Stroke,
    StrokeKind, WidgetInfo, WidgetType,
};
use tokio::runtime::Runtime;

use crate::core::config;
use crate::core::queue_manager::DownloadManager;
use crate::core::storage::Storage;

use super::about_page::AboutPage;
use super::downloads_page::{DownloadsPage, QuickStart};
use super::history_page::HistoryPage;
use super::home_page::HomePage;
use super::instagram_page::InstagramPage;
use super::settings_page::SettingsPage;
use super::theme::{
    apply_theme, is_compact_ctx, is_wide_width, palette, screen_width, ThemePalette, META_SIZE,
    NAV_HEIGHT, PAGE_MAX_WIDTH, RADIUS_MD, RADIUS_SM, SIDEBAR_WIDTH, SPACE_SM, SPACE_XL, SPACE_XS,
};
use super::widgets::{brand_mark, quiet_button};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Page {
    Youtube,
    Instagram,
    Downloads,
    History,
    Settings,
    About,
}

fn paint_nav_text(
    painter: &egui::Painter,
    pos: egui::Pos2,
    label: &str,
    font: FontId,
    color: egui::Color32,
    strong: bool,
) {
    painter.text(pos, Align2::LEFT_CENTER, label, font.clone(), color);
    if strong {
        painter.text(
            egui::pos2(pos.x + 0.45, pos.y),
            Align2::LEFT_CENTER,
            label,
            font,
            color,
        );
    }
}

fn paint_badge(
    painter: &egui::Painter,
    p: &ThemePalette,
    center: egui::Pos2,
    count: usize,
    selected: bool,
) {
    let badge_rect = egui::Rect::from_center_size(center, egui::vec2(28.0, 20.0));
    let (fill, color) = if selected {
        (p.on_accent, p.accent)
    } else {
        (p.surface, p.text)
    };
    painter.rect_filled(badge_rect, CornerRadius::same(RADIUS_SM), fill);
    painter.text(
        badge_rect.center(),
        Align2::CENTER_CENTER,
        count.to_string(),
        FontId::proportional(12.0),
        color,
    );
}

fn paint_focus_ring(ui: &egui::Ui, p: &ThemePalette, rect: egui::Rect) {
    ui.painter().rect_stroke(
        rect.expand(2.0),
        CornerRadius::same(RADIUS_MD + 2),
        Stroke::new(2.0_f32, p.focus),
        StrokeKind::Inside,
    );
}

/// Sidebar navigation item drawn by hand so labels, badges and the active
/// indicator line up to the pixel.
fn sidebar_item(
    ui: &mut egui::Ui,
    p: &ThemePalette,
    label: &str,
    selected: bool,
    badge: Option<usize>,
    muted: bool,
    selectable: bool,
) -> egui::Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, NAV_HEIGHT), Sense::click());
    let enabled = ui.is_enabled();
    let hovered = response.hovered() && enabled;
    let font = FontId::proportional(14.0);

    let painter = ui.painter();
    if selected {
        painter.rect_filled(rect, CornerRadius::same(RADIUS_MD), p.accent);
        let marker = egui::Rect::from_min_size(
            egui::pos2(rect.left() + 6.0, rect.center().y - 10.0),
            egui::vec2(3.0, 20.0),
        );
        painter.rect_filled(marker, CornerRadius::same(2), p.on_accent);
    } else if hovered {
        painter.rect_filled(rect, CornerRadius::same(RADIUS_MD), p.surface2);
    } else if enabled && response.is_pointer_button_down_on() {
        painter.rect_filled(rect, CornerRadius::same(RADIUS_MD), p.surface_hover);
    }

    let text_color = if selected {
        p.on_accent
    } else if muted {
        p.muted
    } else {
        p.text
    };
    let text_x = rect.left() + if selected { 16.0 } else { 12.0 };
    paint_nav_text(
        painter,
        egui::pos2(text_x, rect.center().y),
        label,
        font,
        text_color,
        selected,
    );

    if let Some(count) = badge {
        paint_badge(
            painter,
            p,
            egui::pos2(rect.right() - 22.0, rect.center().y),
            count,
            selected,
        );
    }

    if enabled && response.has_focus() {
        paint_focus_ring(ui, p, rect);
    }

    let response = if enabled {
        response.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        response
    };
    if selectable {
        response.widget_info(|| WidgetInfo::selected(WidgetType::Button, enabled, selected, label));
    } else {
        response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, label));
    }
    response
}

/// Compact top-navigation item. Selected items use a check-like bottom marker
/// and heavier text in addition to the accent fill.
fn top_nav_item(
    ui: &mut egui::Ui,
    p: &ThemePalette,
    label: &str,
    selected: bool,
    badge: Option<usize>,
    muted: bool,
) -> egui::Response {
    let font = FontId::proportional(14.0);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font.clone(), p.text);
    let badge_width = if badge.is_some() { 30.0 } else { 0.0 };
    let width = galley.size().x + 28.0 + badge_width;
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, NAV_HEIGHT), Sense::click());
    let enabled = ui.is_enabled();
    let hovered = response.hovered() && enabled;

    let painter = ui.painter();
    if selected {
        painter.rect_filled(rect, CornerRadius::same(RADIUS_MD), p.accent);
        let marker = egui::Rect::from_min_max(
            egui::pos2(rect.left() + 10.0, rect.bottom() - 6.0),
            egui::pos2(rect.right() - 10.0, rect.bottom() - 3.0),
        );
        painter.rect_filled(marker, CornerRadius::same(2), p.on_accent);
    } else if hovered {
        painter.rect_filled(rect, CornerRadius::same(RADIUS_MD), p.surface2);
    } else if enabled && response.is_pointer_button_down_on() {
        painter.rect_filled(rect, CornerRadius::same(RADIUS_MD), p.surface_hover);
    }

    let text_color = if selected {
        p.on_accent
    } else if muted {
        p.muted
    } else {
        p.text
    };
    let text_y = rect.center().y - if selected { 1.5 } else { 0.0 };
    paint_nav_text(
        painter,
        egui::pos2(rect.left() + 14.0, text_y),
        label,
        font,
        text_color,
        selected,
    );

    if let Some(count) = badge {
        paint_badge(
            painter,
            p,
            egui::pos2(rect.right() - 20.0, rect.center().y),
            count,
            selected,
        );
    }

    if enabled && response.has_focus() {
        paint_focus_ring(ui, p, rect);
    }

    let response = if enabled {
        response.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        response
    };
    response.widget_info(|| WidgetInfo::selected(WidgetType::Button, enabled, selected, label));
    response
}

fn brand_block(ui: &mut egui::Ui, p: &ThemePalette) {
    ui.horizontal(|ui| {
        brand_mark(ui, p, 32.0);
        ui.add_space(SPACE_SM);
        ui.vertical(|ui| {
            ui.label(
                RichText::new(config::APP_NAME)
                    .size(17.0)
                    .strong()
                    .color(p.text),
            );
            ui.add_space(1.0);
            ui.label(
                RichText::new("Media Downloader")
                    .size(META_SIZE)
                    .color(p.muted),
            );
        });
    });
}

pub struct TubeGrabApp {
    _rt: Runtime,
    storage: Storage,
    manager: DownloadManager,
    active_page: Page,
    dark_mode: bool,
    applied_dark: bool,
    compact_layout: bool,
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
        apply_theme(&cc.egui_ctx, dark_mode, false);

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
            applied_dark: dark_mode,
            compact_layout: false,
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
        let compact = is_compact_ctx(ctx);
        if self.dark_mode != self.applied_dark || compact != self.compact_layout {
            apply_theme(ctx, self.dark_mode, compact);
            self.applied_dark = self.dark_mode;
            self.compact_layout = compact;
        }

        let wide = is_wide_width(screen_width(ctx));
        let p = palette(self.dark_mode);

        let active_downloads = self
            .manager
            .tasks_snapshot()
            .iter()
            .filter(|t| t.lock().unwrap().state.is_active())
            .count();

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
        let theme_label = if self.dark_mode {
            "Switch to light mode"
        } else {
            "Switch to dark mode"
        };
        let mut quick_start: Option<QuickStart> = None;

        if compact {
            egui::TopBottomPanel::top("compact_nav")
                .frame(
                    egui::Frame::new()
                        .fill(p.sidebar)
                        .stroke(Stroke::new(1.0_f32, p.border))
                        .inner_margin(egui::Margin::symmetric(16, 10)),
                )
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        brand_block(ui, &p);
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if quiet_button(ui, &p, theme_label).clicked() {
                                self.dark_mode = !self.dark_mode;
                                let _ = self.storage.set_str(
                                    "theme",
                                    if self.dark_mode { "dark" } else { "light" },
                                );
                            }
                            ui.add_space(SPACE_SM);
                            ui.label(
                                RichText::new(format!("v{} · local only", config::APP_VERSION))
                                    .size(META_SIZE)
                                    .color(p.muted),
                            );
                        });
                    });
                    ui.add_space(SPACE_SM);
                    ui.horizontal_wrapped(|ui| {
                        for (page, label, badge) in nav_items {
                            if top_nav_item(ui, &p, label, self.active_page == page, badge, false)
                                .clicked()
                            {
                                if page == Page::History {
                                    self.history_page.mark_dirty();
                                }
                                self.active_page = page;
                            }
                        }
                        if top_nav_item(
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
        } else {
            egui::SidePanel::left("sidebar")
                .exact_width(SIDEBAR_WIDTH)
                .resizable(false)
                .frame(
                    egui::Frame::new()
                        .fill(p.sidebar)
                        .stroke(Stroke::new(1.0_f32, p.border))
                        .inner_margin(egui::Margin::same(16)),
                )
                .show(ctx, |ui| {
                    brand_block(ui, &p);
                    ui.add_space(SPACE_XL);

                    // Main navigation
                    for (page, label, badge) in nav_items {
                        if sidebar_item(ui, &p, label, self.active_page == page, badge, false, true)
                            .clicked()
                        {
                            if page == Page::History {
                                self.history_page.mark_dirty();
                            }
                            self.active_page = page;
                        }
                        ui.add_space(SPACE_XS);
                    }

                    // Footer
                    ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                        ui.label(
                            RichText::new(format!("v{} · local only", config::APP_VERSION))
                                .size(META_SIZE)
                                .color(p.muted),
                        );
                        ui.add_space(SPACE_SM);
                        ui.separator();
                        ui.add_space(SPACE_SM);

                        if sidebar_item(ui, &p, theme_label, false, None, true, false).clicked() {
                            self.dark_mode = !self.dark_mode;
                            let _ = self
                                .storage
                                .set_str("theme", if self.dark_mode { "dark" } else { "light" });
                        }
                        ui.add_space(SPACE_XS);
                        if sidebar_item(
                            ui,
                            &p,
                            "About",
                            self.active_page == Page::About,
                            None,
                            false,
                            true,
                        )
                        .clicked()
                        {
                            self.active_page = Page::About;
                        }
                    });
                });
        }

        let (margin_x, margin_y): (i8, i8) = if compact {
            (16, 16)
        } else if wide {
            (32, 28)
        } else {
            (24, 24)
        };

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(p.window)
                    .inner_margin(egui::Margin::symmetric(margin_x, margin_y)),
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
                            Page::Instagram => self.instagram_page.ui(ui, &p, &mut go_downloads),
                            Page::Downloads => self.downloads_page.ui(ui, &p, &mut quick_start),
                            Page::History => self.history_page.ui(ui, &p),
                            Page::Settings => self.settings_page.ui(ui, &p, &mut self.dark_mode),
                            Page::About => self.about_page.ui(ui, &p),
                        }
                        if go_downloads {
                            self.active_page = Page::Downloads;
                        }
                        if let Some(quick) = quick_start {
                            self.active_page = match quick {
                                QuickStart::YouTube => Page::Youtube,
                                QuickStart::Instagram => Page::Instagram,
                            };
                        }
                    },
                );
            });

        if self.dark_mode != self.applied_dark {
            apply_theme(ctx, self.dark_mode, compact);
            self.applied_dark = self.dark_mode;
            self.compact_layout = compact;
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.manager.shutdown();
    }
}
