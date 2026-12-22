use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use egui::{
    Align, Align2, Color32, ColorImage, CornerRadius, CursorIcon, FontId, Frame, Label, Layout,
    Margin, Response, RichText, Sense, Stroke, StrokeKind, TextureHandle, Ui,
};

use super::theme::{
    ThemePalette, CONTROL_HEIGHT, RADIUS_LG, RADIUS_MD, RADIUS_SM, SPACE_LG, SPACE_MD, SPACE_SM,
    SPACE_XS,
};

// ---------------------------------------------------------------------------
// Headers
// ---------------------------------------------------------------------------

pub fn page_header(ui: &mut Ui, p: &ThemePalette, title: &str, subtitle: &str) {
    ui.label(RichText::new(title).size(24.0).strong().color(p.text));
    ui.add_space(SPACE_XS);
    ui.label(RichText::new(subtitle).size(13.0).color(p.muted));
    ui.add_space(SPACE_LG);
}

/// Page header with right-aligned action buttons. Keeps the title column and
/// the action row on the same baseline on every page.
pub fn page_header_with_actions<F>(
    ui: &mut Ui,
    p: &ThemePalette,
    title: &str,
    subtitle: &str,
    actions: F,
) where
    F: FnOnce(&mut Ui),
{
    ui.horizontal(|ui| {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            actions(ui);
            ui.add_space(SPACE_XS);
            ui.with_layout(Layout::top_down(Align::Min), |ui| {
                ui.set_min_width(ui.available_width());
                ui.label(RichText::new(title).size(24.0).strong().color(p.text));
                ui.add_space(SPACE_XS);
                ui.add(Label::new(RichText::new(subtitle).size(13.0).color(p.muted)).wrap());
            });
        });
    });
    ui.add_space(SPACE_LG);
}

pub fn section_header(ui: &mut Ui, p: &ThemePalette, title: &str) {
    ui.label(RichText::new(title).size(15.5).strong().color(p.text));
    ui.add_space(SPACE_SM);
    ui.separator();
    ui.add_space(SPACE_MD);
}

// ---------------------------------------------------------------------------
// Containers
// ---------------------------------------------------------------------------

pub fn card_frame(p: &ThemePalette) -> Frame {
    Frame::new()
        .fill(p.surface)
        .stroke(Stroke::new(1.0_f32, p.border))
        .corner_radius(CornerRadius::same(RADIUS_LG))
        .inner_margin(Margin::same(18))
}

pub fn subtle_frame(p: &ThemePalette) -> Frame {
    Frame::new()
        .fill(p.surface2)
        .stroke(Stroke::new(1.0_f32, p.border))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::same(12))
}

/// Card with a top row of right-aligned actions and a left content column.
/// The content column gets all remaining width, so long titles truncate
/// cleanly and never overlap the buttons.
pub fn card_with_actions(
    ui: &mut Ui,
    p: &ThemePalette,
    actions: impl FnOnce(&mut Ui),
    body: impl FnOnce(&mut Ui),
) {
    card_frame(p).show(ui, |ui| {
        ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
            actions(ui);
            ui.add_space(SPACE_XS);
            ui.with_layout(Layout::top_down(Align::Min), |ui| {
                ui.set_min_width(ui.available_width());
                body(ui);
            });
        });
    });
}

// ---------------------------------------------------------------------------
// Small labels
// ---------------------------------------------------------------------------

/// Fixed-width form label so controls on consecutive rows line up.
pub fn field_label(ui: &mut Ui, p: &ThemePalette, text: &str, width: f32) {
    ui.allocate_ui_with_layout(
        egui::vec2(width, CONTROL_HEIGHT),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.set_min_size(egui::vec2(width, CONTROL_HEIGHT));
            ui.set_max_width(width);
            ui.add(Label::new(RichText::new(text).size(13.0).color(p.muted)).truncate());
        },
    );
}

pub fn chip_label(ui: &mut Ui, p: &ThemePalette, text: &str) {
    Frame::new()
        .fill(p.surface2)
        .stroke(Stroke::new(1.0_f32, p.border))
        .corner_radius(CornerRadius::same(RADIUS_SM))
        .inner_margin(Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(11.5).color(p.muted));
        });
}

pub fn status_badge(ui: &mut Ui, text: &str, color: Color32) {
    let bg = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 28);
    Frame::new()
        .fill(bg)
        .stroke(Stroke::new(1.0_f32, color))
        .corner_radius(CornerRadius::same(RADIUS_SM))
        .inner_margin(Margin::symmetric(8, 2))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(11.0).strong().color(color));
        });
}

/// Inline message box (error, warning, status).
pub fn banner(ui: &mut Ui, text: &str, color: Color32) {
    let fill = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 24);
    let stroke = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 110);
    Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.0_f32, stroke))
        .corner_radius(CornerRadius::same(RADIUS_MD))
        .inner_margin(Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.add(Label::new(RichText::new(text).size(12.5).color(color)).wrap());
        });
}

/// Text input with a consistent height and padding.
pub fn text_input(ui: &mut Ui, value: &mut String, hint: &str, width: f32) -> Response {
    ui.add(
        egui::TextEdit::singleline(value)
            .hint_text(hint)
            .desired_width(width)
            .margin(Margin::symmetric(10, 8)),
    )
}

// ---------------------------------------------------------------------------
// Buttons
// ---------------------------------------------------------------------------

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()))
}

#[derive(Clone, Copy)]
struct ButtonColors {
    fill: Color32,
    hover: Color32,
    active: Color32,
    stroke: Color32,
    text: Color32,
    hover_stroke: Color32,
    disabled_fill: Color32,
    disabled_stroke: Color32,
    disabled_text: Color32,
}

fn draw_button(ui: &mut Ui, text: &str, min_width: f32, c: ButtonColors) -> Response {
    let font = FontId::proportional(13.5);
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_string(), font.clone(), c.text);
    let width = (galley.size().x + 28.0).max(min_width);
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(width, CONTROL_HEIGHT), Sense::click());
    let enabled = ui.is_enabled();

    let (fill, stroke, text_color) = if !enabled {
        (c.disabled_fill, c.disabled_stroke, c.disabled_text)
    } else if response.is_pointer_button_down_on() {
        (c.active, c.hover_stroke, c.text)
    } else if response.hovered() {
        (c.hover, c.hover_stroke, c.text)
    } else {
        (c.fill, c.stroke, c.text)
    };

    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(RADIUS_MD), fill);
    painter.rect_stroke(
        rect,
        CornerRadius::same(RADIUS_MD),
        Stroke::new(1.0_f32, stroke),
        StrokeKind::Inside,
    );
    painter.text(rect.center(), Align2::CENTER_CENTER, text, font, text_color);

    if enabled {
        response.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        response
    }
}

pub fn primary_button(ui: &mut Ui, p: &ThemePalette, text: &str) -> Response {
    let c = ButtonColors {
        fill: p.accent,
        hover: mix(p.accent, Color32::WHITE, 0.12),
        active: mix(p.accent, Color32::BLACK, 0.12),
        stroke: p.accent,
        text: Color32::WHITE,
        hover_stroke: mix(p.accent, Color32::WHITE, 0.25),
        disabled_fill: p.surface2,
        disabled_stroke: p.border,
        disabled_text: p.muted,
    };
    draw_button(ui, text, 112.0, c)
}

pub fn secondary_button(ui: &mut Ui, p: &ThemePalette, text: &str) -> Response {
    let c = ButtonColors {
        fill: p.surface2,
        hover: mix(p.surface2, p.text, 0.07),
        active: mix(p.surface2, p.text, 0.13),
        stroke: p.border,
        text: p.text,
        hover_stroke: p.accent,
        disabled_fill: p.surface2,
        disabled_stroke: p.border,
        disabled_text: p.muted,
    };
    draw_button(ui, text, 76.0, c)
}

pub fn segmented_button(ui: &mut Ui, p: &ThemePalette, selected: bool, text: &str) -> Response {
    let (fill, text_color) = if selected {
        (p.accent, Color32::WHITE)
    } else {
        (p.surface2, p.muted)
    };
    let c = ButtonColors {
        fill,
        hover: if selected {
            mix(p.accent, Color32::WHITE, 0.12)
        } else {
            mix(p.surface2, p.text, 0.07)
        },
        active: if selected {
            mix(p.accent, Color32::BLACK, 0.12)
        } else {
            mix(p.surface2, p.text, 0.13)
        },
        stroke: if selected { p.accent } else { p.border },
        text: text_color,
        hover_stroke: p.accent,
        disabled_fill: p.surface2,
        disabled_stroke: p.border,
        disabled_text: p.muted,
    };
    draw_button(ui, text, 100.0, c)
}

// ---------------------------------------------------------------------------
// Thumbnails
// ---------------------------------------------------------------------------

#[cfg(windows)]
fn download_thumbnail_bytes(url: &str) -> Option<Vec<u8>> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::System::Com::Urlmon::URLDownloadToFileW;
    use windows_sys::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};

    static COUNTER: AtomicU64 = AtomicU64::new(1);
    let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!(
        "tubegrab_thumb_{}_{seq}.tmp",
        std::process::id()
    ));
    let url_w: Vec<u16> = url.encode_utf16().chain(std::iter::once(0)).collect();
    let path_w: Vec<u16> = path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    let ok = unsafe {
        let hr_init = CoInitializeEx(std::ptr::null(), COINIT_MULTITHREADED as u32);
        let hr = URLDownloadToFileW(
            std::ptr::null_mut(),
            url_w.as_ptr(),
            path_w.as_ptr(),
            0,
            std::ptr::null_mut(),
        );
        if hr_init >= 0 {
            CoUninitialize();
        }
        hr == 0
    };
    if !ok {
        let _ = std::fs::remove_file(&path);
        return None;
    }

    let bytes = std::fs::read(&path).ok();
    let _ = std::fs::remove_file(&path);
    bytes
}

#[cfg(not(windows))]
fn download_thumbnail_bytes(_url: &str) -> Option<Vec<u8>> {
    None
}

pub fn spawn_thumbnail_fetch(
    rt: &tokio::runtime::Handle,
    url: String,
    target: Arc<Mutex<Option<ColorImage>>>,
    ctx: egui::Context,
) {
    if url.is_empty() {
        return;
    }
    rt.spawn_blocking(move || {
        let Some(bytes) = download_thumbnail_bytes(&url) else {
            return;
        };
        let Ok(img) = image::load_from_memory(&bytes) else {
            return;
        };
        let img = if img.width() > 640 || img.height() > 640 {
            img.thumbnail(640, 640)
        } else {
            img
        };
        let rgba = img.to_rgba8();
        let size = [rgba.width() as usize, rgba.height() as usize];
        let color_img = ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
        *target.lock().unwrap() = Some(color_img);
        ctx.request_repaint();
    });
}

pub fn poll_thumbnail_texture(
    ctx: &egui::Context,
    name: &str,
    pending: &Arc<Mutex<Option<ColorImage>>>,
    texture: &mut Option<TextureHandle>,
) {
    if let Some(img) = pending.lock().unwrap().take() {
        *texture = Some(ctx.load_texture(name, img, egui::TextureOptions::LINEAR));
    }
}
