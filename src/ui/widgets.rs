use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use egui::{
    Align, Align2, Color32, ColorImage, CornerRadius, CursorIcon, FontId, Frame, Label, Layout,
    Margin, Response, RichText, Sense, Stroke, StrokeKind, TextureHandle, Ui, WidgetInfo,
    WidgetType,
};

use super::theme::{
    control_height, is_compact, ThemePalette, BODY_SIZE, CARD_TITLE_SIZE, LABEL_SIZE, META_SIZE,
    PAGE_TITLE_SIZE, RADIUS_LG, RADIUS_MD, RADIUS_SM, SECTION_TITLE_SIZE, SPACE_LG, SPACE_MD,
    SPACE_SM, SPACE_XL, SPACE_XS,
};

// ---------------------------------------------------------------------------
// Headers
// ---------------------------------------------------------------------------

pub fn page_header(ui: &mut Ui, p: &ThemePalette, title: &str, subtitle: &str) {
    ui.label(
        RichText::new(title)
            .size(PAGE_TITLE_SIZE)
            .strong()
            .color(p.text),
    );
    ui.add_space(SPACE_XS);
    ui.add(Label::new(
        RichText::new(subtitle).size(BODY_SIZE).color(p.muted),
    ));
    ui.add_space(SPACE_LG);
}

/// Page header with an action row. Actions wrap naturally below the subtitle
/// so the title and buttons never compete for the same narrow row.
pub fn page_header_with_actions<F>(
    ui: &mut Ui,
    p: &ThemePalette,
    title: &str,
    subtitle: &str,
    actions: F,
) where
    F: FnOnce(&mut Ui),
{
    ui.label(
        RichText::new(title)
            .size(PAGE_TITLE_SIZE)
            .strong()
            .color(p.text),
    );
    ui.add_space(SPACE_XS);
    ui.add(Label::new(
        RichText::new(subtitle).size(BODY_SIZE).color(p.muted),
    ));
    ui.add_space(SPACE_MD);
    ui.horizontal_wrapped(|ui| actions(ui));
    ui.add_space(SPACE_LG);
}

pub fn section_header(ui: &mut Ui, p: &ThemePalette, title: &str) {
    ui.label(
        RichText::new(title)
            .size(SECTION_TITLE_SIZE)
            .strong()
            .color(p.text),
    );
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
        .inner_margin(Margin::same(20))
}

/// Full-width card. Short content must not make a card narrower than its
/// neighbours, so the content column always fills the parent width.
pub fn card<R>(
    ui: &mut Ui,
    p: &ThemePalette,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> egui::InnerResponse<R> {
    card_frame(p).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        add_contents(ui)
    })
}

/// Quiet nested surface. It uses a fill shift instead of another border.
pub fn subtle_frame(p: &ThemePalette) -> Frame {
    Frame::new()
        .fill(p.surface2)
        .corner_radius(CornerRadius::same(RADIUS_MD))
        .inner_margin(Margin::same(12))
}

/// Card with content first and a wrapped action row below. Giving the body the
/// full width keeps long titles and paths readable at every window size.
pub fn card_with_actions(
    ui: &mut Ui,
    p: &ThemePalette,
    actions: impl FnOnce(&mut Ui),
    body: impl FnOnce(&mut Ui),
) {
    card(ui, p, |ui| {
        body(ui);
        ui.add_space(SPACE_MD);
        ui.horizontal_wrapped(|ui| actions(ui));
    });
}

// ---------------------------------------------------------------------------
// Small labels and helpers
// ---------------------------------------------------------------------------

/// Fixed-width form label so controls on consecutive rows line up.
pub fn field_label(ui: &mut Ui, p: &ThemePalette, text: &str, width: f32) {
    let height = control_height(ui);
    ui.allocate_ui_with_layout(
        egui::vec2(width, height),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.set_min_size(egui::vec2(width, height));
            ui.set_max_width(width);
            ui.add(Label::new(RichText::new(text).size(LABEL_SIZE).color(p.muted)).truncate());
        },
    );
}

/// A form row that keeps the label beside the control on standard windows and
/// stacks the label above the control on compact windows.
pub fn form_row<R>(
    ui: &mut Ui,
    p: &ThemePalette,
    label: &str,
    label_width: f32,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> R {
    if is_compact(ui) {
        ui.label(RichText::new(label).size(LABEL_SIZE).color(p.muted));
        ui.add_space(SPACE_XS);
        add_contents(ui)
    } else {
        ui.horizontal(|ui| {
            field_label(ui, p, label, label_width);
            add_contents(ui)
        })
        .inner
    }
}

pub fn chip_label(ui: &mut Ui, p: &ThemePalette, text: &str) {
    Frame::new()
        .fill(p.surface2)
        .corner_radius(CornerRadius::same(RADIUS_SM))
        .inner_margin(Margin::symmetric(9, 4))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(META_SIZE).color(p.muted));
        });
}

fn status_dot(ui: &mut Ui, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(8.0, 8.0), Sense::hover());
    ui.painter().circle_filled(rect.center(), 3.5, color);
}

pub fn status_badge(
    ui: &mut Ui,
    _p: &ThemePalette,
    text: &str,
    color: Color32,
    background: Color32,
) {
    Frame::new()
        .fill(background)
        .corner_radius(CornerRadius::same(RADIUS_SM))
        .inner_margin(Margin::symmetric(10, 4))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                status_dot(ui, color);
                ui.label(RichText::new(text).size(META_SIZE).strong().color(color));
            });
        });
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BannerKind {
    Success,
    Error,
    Warning,
    Info,
}

/// Inline message box. It uses an opaque state background, a text label, and a
/// shape marker so state is never carried by color alone.
pub fn banner(ui: &mut Ui, p: &ThemePalette, kind: BannerKind, text: &str) {
    let (fg, bg, heading) = match kind {
        BannerKind::Success => (p.success, p.success_bg, "Success"),
        BannerKind::Error => (p.danger, p.danger_bg, "Error"),
        BannerKind::Warning => (p.warning, p.warning_bg, "Warning"),
        BannerKind::Info => (p.info, p.info_bg, "Notice"),
    };
    Frame::new()
        .fill(bg)
        .corner_radius(CornerRadius::same(RADIUS_MD))
        .inner_margin(Margin::symmetric(14, 10))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 7.0;
                status_dot(ui, fg);
                ui.label(RichText::new(heading).size(LABEL_SIZE).strong().color(fg));
            });
            ui.add_space(SPACE_XS);
            ui.add(Label::new(RichText::new(text).size(13.5).color(p.text)).wrap());
        });
}

/// Text input with consistent padding. The compact layout uses a slightly
/// taller input so the target stays comfortable.
pub fn text_input(ui: &mut Ui, value: &mut String, hint: &str, width: f32) -> Response {
    let vertical_padding = if is_compact(ui) { 12 } else { 10 };
    ui.add(
        egui::TextEdit::singleline(value)
            .hint_text(hint)
            .desired_width(width)
            .margin(Margin::symmetric(12, vertical_padding)),
    )
}

// ---------------------------------------------------------------------------
// Priority and state helpers
// ---------------------------------------------------------------------------

/// Draw the small brand mark shared by the navigation shell and About page.
pub fn brand_mark(ui: &mut Ui, p: &ThemePalette, size: f32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(RADIUS_MD), p.accent);
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        "T",
        FontId::proportional(size * 0.55),
        p.on_accent,
    );
}

/// Shared empty state. It keeps the message short and leaves room for a clear
/// next action supplied by the page.
pub fn empty_state<F>(ui: &mut Ui, p: &ThemePalette, title: &str, body: &str, actions: F)
where
    F: FnOnce(&mut Ui),
{
    card(ui, p, |ui| {
        ui.add_space(SPACE_XL);
        ui.label(
            RichText::new(title)
                .size(CARD_TITLE_SIZE)
                .strong()
                .color(p.text),
        );
        ui.add_space(SPACE_SM);
        ui.add(Label::new(RichText::new(body).size(BODY_SIZE).color(p.muted)).wrap());
        ui.add_space(SPACE_MD);
        ui.horizontal_wrapped(|ui| actions(ui));
        ui.add_space(SPACE_XL);
    });
}

/// Placeholder shown while a thumbnail loads or when it cannot be loaded.
pub fn preview_placeholder(
    ui: &mut Ui,
    p: &ThemePalette,
    size: egui::Vec2,
    message: &str,
    loading: bool,
) {
    Frame::new()
        .fill(p.surface2)
        .corner_radius(CornerRadius::same(RADIUS_MD))
        .inner_margin(Margin::same(0))
        .show(ui, |ui| {
            ui.allocate_ui_with_layout(size, Layout::top_down(Align::Center), |ui| {
                let content_h = if loading { 56.0 } else { 20.0 };
                ui.add_space(((size.y - content_h) * 0.5).max(0.0));
                if loading {
                    ui.spinner();
                    ui.add_space(SPACE_XS);
                }
                ui.label(RichText::new(message).size(META_SIZE).color(p.muted));
            });
        });
}

pub fn loading_indicator(ui: &mut Ui) {
    ui.spinner();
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
    indicator: Color32,
    focus: Color32,
}

fn paint_check(painter: &egui::Painter, center: egui::Pos2, color: Color32, stroke_width: f32) {
    let stroke = Stroke::new(stroke_width, color);
    let p0 = egui::pos2(center.x - 4.0, center.y);
    let p1 = egui::pos2(center.x - 1.0, center.y + 3.5);
    let p2 = egui::pos2(center.x + 5.0, center.y - 4.0);
    painter.line_segment([p0, p1], stroke);
    painter.line_segment([p1, p2], stroke);
}

fn draw_button(
    ui: &mut Ui,
    text: &str,
    min_width: f32,
    c: ButtonColors,
    indicator: Option<bool>,
) -> Response {
    let font = FontId::proportional(BODY_SIZE);
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_string(), font.clone(), c.text);
    let indicator_width = if indicator.is_some() { 20.0 } else { 0.0 };
    let width = (galley.size().x + indicator_width + 32.0).max(min_width);
    let height = control_height(ui);
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, height), Sense::click());
    let enabled = ui.is_enabled();

    let (fill, stroke, text_color, indicator_color) = if !enabled {
        (
            c.disabled_fill,
            c.disabled_stroke,
            c.disabled_text,
            c.disabled_text,
        )
    } else if response.is_pointer_button_down_on() {
        (c.active, c.hover_stroke, c.text, c.indicator)
    } else if response.hovered() {
        (c.hover, c.hover_stroke, c.text, c.indicator)
    } else {
        (c.fill, c.stroke, c.text, c.indicator)
    };

    let painter = ui.painter();
    let radius = CornerRadius::same(RADIUS_MD);
    painter.rect_filled(rect, radius, fill);
    painter.rect_stroke(
        rect,
        radius,
        Stroke::new(1.0_f32, stroke),
        StrokeKind::Inside,
    );

    let content_w = galley.size().x + indicator_width;
    let start_x = rect.center().x - content_w * 0.5;
    if let Some(selected) = indicator {
        let center = egui::pos2(start_x + 7.0, rect.center().y);
        if selected {
            paint_check(painter, center, text_color, 2.0);
        } else {
            painter.circle_stroke(center, 5.5, Stroke::new(1.5_f32, indicator_color));
        }
    }
    painter.text(
        egui::pos2(start_x + indicator_width, rect.center().y),
        Align2::LEFT_CENTER,
        text,
        font,
        text_color,
    );

    if enabled && response.has_focus() {
        painter.rect_stroke(
            rect.expand(2.0),
            CornerRadius::same(RADIUS_MD + 2),
            Stroke::new(2.0_f32, c.focus),
            StrokeKind::Inside,
        );
    }

    let response = if enabled {
        response.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        response
    };
    if let Some(selected) = indicator {
        response.widget_info(|| WidgetInfo::selected(WidgetType::Button, enabled, selected, text));
    } else {
        response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, text));
    }
    response
}

pub fn primary_button(ui: &mut Ui, p: &ThemePalette, text: &str) -> Response {
    let c = ButtonColors {
        fill: p.accent,
        hover: p.accent_hover,
        active: p.accent_pressed,
        stroke: p.accent,
        text: p.on_accent,
        hover_stroke: p.accent_hover,
        disabled_fill: p.surface2,
        disabled_stroke: p.border,
        disabled_text: p.muted,
        indicator: p.on_accent,
        focus: p.focus,
    };
    draw_button(ui, text, 112.0, c, None)
}

pub fn secondary_button(ui: &mut Ui, p: &ThemePalette, text: &str) -> Response {
    let c = ButtonColors {
        fill: p.surface2,
        hover: p.surface_hover,
        active: mix(p.surface_hover, p.text, 0.08),
        stroke: p.border,
        text: p.text,
        hover_stroke: p.border_strong,
        disabled_fill: p.surface2,
        disabled_stroke: p.border,
        disabled_text: p.muted,
        indicator: p.muted,
        focus: p.focus,
    };
    draw_button(ui, text, 76.0, c, None)
}

/// Low-emphasis action for navigation-like tasks such as Open and Folder.
pub fn quiet_button(ui: &mut Ui, p: &ThemePalette, text: &str) -> Response {
    let c = ButtonColors {
        fill: Color32::TRANSPARENT,
        hover: p.surface2,
        active: p.surface_hover,
        stroke: Color32::TRANSPARENT,
        text: p.text,
        hover_stroke: Color32::TRANSPARENT,
        disabled_fill: Color32::TRANSPARENT,
        disabled_stroke: Color32::TRANSPARENT,
        disabled_text: p.muted,
        indicator: p.muted,
        focus: p.focus,
    };
    draw_button(ui, text, 64.0, c, None)
}

/// Destructive action. It uses the danger surface and text so it never reads as
/// ordinary navigation or as the primary action.
pub fn destructive_button(ui: &mut Ui, p: &ThemePalette, text: &str) -> Response {
    let c = ButtonColors {
        fill: p.danger_bg,
        hover: mix(p.danger_bg, p.danger, 0.10),
        active: mix(p.danger_bg, p.danger, 0.18),
        stroke: p.danger,
        text: p.danger,
        hover_stroke: p.danger,
        disabled_fill: p.surface2,
        disabled_stroke: p.border,
        disabled_text: p.muted,
        indicator: p.danger,
        focus: p.focus,
    };
    draw_button(ui, text, 84.0, c, None)
}

pub fn segmented_button(ui: &mut Ui, p: &ThemePalette, selected: bool, text: &str) -> Response {
    let c = if selected {
        ButtonColors {
            fill: p.accent,
            hover: p.accent_hover,
            active: p.accent_pressed,
            stroke: p.accent,
            text: p.on_accent,
            hover_stroke: p.accent_hover,
            disabled_fill: p.surface2,
            disabled_stroke: p.border,
            disabled_text: p.muted,
            indicator: p.on_accent,
            focus: p.focus,
        }
    } else {
        ButtonColors {
            fill: p.surface2,
            hover: p.surface_hover,
            active: mix(p.surface_hover, p.text, 0.08),
            stroke: p.border,
            text: p.text,
            hover_stroke: p.border_strong,
            disabled_fill: p.surface2,
            disabled_stroke: p.border,
            disabled_text: p.muted,
            indicator: p.muted,
            focus: p.focus,
        }
    };
    draw_button(ui, text, 100.0, c, Some(selected))
}

// ---------------------------------------------------------------------------
// Thumbnails
// ---------------------------------------------------------------------------

pub type ThumbnailResult = Result<ColorImage, ()>;

#[cfg(windows)]
fn download_thumbnail_bytes(url: &str) -> Option<Vec<u8>> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::System::Com::Urlmon::URLDownloadToFileW;
    use windows_sys::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};

    static COUNTER: AtomicU64 = AtomicU64::new(1);
    let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
    let path =
        std::env::temp_dir().join(format!("tubegrab_thumb_{}_{seq}.tmp", std::process::id()));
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
    target: Arc<Mutex<Option<ThumbnailResult>>>,
    ctx: egui::Context,
) {
    if url.is_empty() {
        *target.lock().unwrap() = Some(Err(()));
        ctx.request_repaint();
        return;
    }
    rt.spawn_blocking(move || {
        let result = download_thumbnail_bytes(&url)
            .and_then(|bytes| image::load_from_memory(&bytes).ok())
            .map(|img| {
                let img = if img.width() > 640 || img.height() > 640 {
                    img.thumbnail(640, 640)
                } else {
                    img
                };
                let rgba = img.to_rgba8();
                let size = [rgba.width() as usize, rgba.height() as usize];
                ColorImage::from_rgba_unmultiplied(size, rgba.as_raw())
            })
            .ok_or(());
        *target.lock().unwrap() = Some(result);
        ctx.request_repaint();
    });
}

/// Returns `true` when the thumbnail fetch failed, so the page can show a
/// stable fallback instead of an endless loading message.
pub fn poll_thumbnail_texture(
    ctx: &egui::Context,
    name: &str,
    pending: &Arc<Mutex<Option<ThumbnailResult>>>,
    texture: &mut Option<TextureHandle>,
) -> bool {
    match pending.lock().unwrap().take() {
        Some(Ok(img)) => {
            *texture = Some(ctx.load_texture(name, img, egui::TextureOptions::LINEAR));
            false
        }
        Some(Err(())) => true,
        None => false,
    }
}
