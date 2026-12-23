use egui::{Color32, Context, CornerRadius, Stroke, Ui, Visuals};

/// Maximum width of the page content column. Wider windows center the column.
pub const PAGE_MAX_WIDTH: f32 = 1000.0;

/// Width of the desktop sidebar.
pub const SIDEBAR_WIDTH: f32 = 224.0;

/// Window-size tiers. The app is a native desktop program; these values drive
/// compact, standard, and wide layouts inside the resizable window.
pub const COMPACT_MAX_WIDTH: f32 = 1024.0;
pub const WIDE_MIN_WIDTH: f32 = 1360.0;

/// Shared spacing scale. Use these instead of ad-hoc numbers.
pub const SPACE_XS: f32 = 4.0;
pub const SPACE_SM: f32 = 8.0;
pub const SPACE_MD: f32 = 12.0;
pub const SPACE_LG: f32 = 16.0;
pub const SPACE_XL: f32 = 24.0;

/// Shared corner radii.
pub const RADIUS_SM: u8 = 6;
pub const RADIUS_MD: u8 = 8;
pub const RADIUS_LG: u8 = 12;

/// Minimum heights for interactive controls.
pub const CONTROL_HEIGHT: f32 = 40.0;
pub const COMPACT_CONTROL_HEIGHT: f32 = 44.0;
pub const NAV_HEIGHT: f32 = 44.0;

/// Typography roles.
pub const PAGE_TITLE_SIZE: f32 = 24.0;
pub const CARD_TITLE_SIZE: f32 = 16.5;
pub const SECTION_TITLE_SIZE: f32 = 16.0;
pub const BODY_SIZE: f32 = 14.0;
pub const LABEL_SIZE: f32 = 13.0;
pub const META_SIZE: f32 = 12.0;

/// Width of the label column in form rows.
pub const LABEL_WIDTH: f32 = 190.0;

/// Width of folder text fields in Settings on standard windows.
pub const FIELD_WIDTH: f32 = 340.0;

#[derive(Debug, Clone, Copy)]
pub struct ThemePalette {
    pub window: Color32,
    pub sidebar: Color32,
    pub surface: Color32,
    pub surface2: Color32,
    pub surface_hover: Color32,
    pub border: Color32,
    pub border_strong: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub accent: Color32,
    pub accent_hover: Color32,
    pub accent_pressed: Color32,
    pub on_accent: Color32,
    pub accent_soft: Color32,
    pub success: Color32,
    pub success_bg: Color32,
    pub warning: Color32,
    pub warning_bg: Color32,
    pub danger: Color32,
    pub danger_bg: Color32,
    pub info: Color32,
    pub info_bg: Color32,
    pub focus: Color32,
}

pub fn palette(dark: bool) -> ThemePalette {
    if dark {
        ThemePalette {
            window: Color32::from_rgb(0x0b, 0x0f, 0x16),
            sidebar: Color32::from_rgb(0x0f, 0x14, 0x1d),
            surface: Color32::from_rgb(0x14, 0x1b, 0x25),
            surface2: Color32::from_rgb(0x1b, 0x24, 0x31),
            surface_hover: Color32::from_rgb(0x24, 0x30, 0x41),
            border: Color32::from_rgb(0x2a, 0x36, 0x47),
            border_strong: Color32::from_rgb(0x44, 0x56, 0x6e),
            text: Color32::from_rgb(0xf3, 0xf6, 0xfa),
            muted: Color32::from_rgb(0xa8, 0xb4, 0xc5),
            accent: Color32::from_rgb(0xe1, 0x1d, 0x48),
            accent_hover: Color32::from_rgb(0xc8, 0x1e, 0x44),
            accent_pressed: Color32::from_rgb(0xa8, 0x13, 0x38),
            on_accent: Color32::from_rgb(0xff, 0xff, 0xff),
            accent_soft: Color32::from_rgb(0x3a, 0x16, 0x22),
            success: Color32::from_rgb(0x34, 0xd3, 0x99),
            success_bg: Color32::from_rgb(0x11, 0x38, 0x2b),
            warning: Color32::from_rgb(0xfb, 0xbf, 0x24),
            warning_bg: Color32::from_rgb(0x3a, 0x2b, 0x0c),
            danger: Color32::from_rgb(0xff, 0x8a, 0x8a),
            danger_bg: Color32::from_rgb(0x3d, 0x18, 0x1c),
            info: Color32::from_rgb(0x8a, 0xb8, 0xff),
            info_bg: Color32::from_rgb(0x16, 0x2c, 0x49),
            focus: Color32::from_rgb(0x93, 0xc5, 0xfd),
        }
    } else {
        ThemePalette {
            window: Color32::from_rgb(0xf2, 0xf5, 0xf9),
            sidebar: Color32::from_rgb(0xf8, 0xfa, 0xfc),
            surface: Color32::from_rgb(0xfc, 0xfd, 0xff),
            surface2: Color32::from_rgb(0xed, 0xf1, 0xf6),
            surface_hover: Color32::from_rgb(0xe2, 0xe8, 0xf0),
            border: Color32::from_rgb(0xd8, 0xe0, 0xeb),
            border_strong: Color32::from_rgb(0xa9, 0xb6, 0xc7),
            text: Color32::from_rgb(0x10, 0x18, 0x28),
            muted: Color32::from_rgb(0x56, 0x61, 0x76),
            accent: Color32::from_rgb(0xe1, 0x1d, 0x48),
            accent_hover: Color32::from_rgb(0xc8, 0x1e, 0x44),
            accent_pressed: Color32::from_rgb(0xa8, 0x13, 0x38),
            on_accent: Color32::from_rgb(0xff, 0xff, 0xff),
            accent_soft: Color32::from_rgb(0xfc, 0xe7, 0xec),
            success: Color32::from_rgb(0x04, 0x78, 0x57),
            success_bg: Color32::from_rgb(0xe6, 0xf5, 0xef),
            warning: Color32::from_rgb(0x9a, 0x4a, 0x06),
            warning_bg: Color32::from_rgb(0xff, 0xf4, 0xe5),
            danger: Color32::from_rgb(0xb4, 0x23, 0x18),
            danger_bg: Color32::from_rgb(0xfd, 0xec, 0xec),
            info: Color32::from_rgb(0x1d, 0x4e, 0xd8),
            info_bg: Color32::from_rgb(0xe8, 0xf0, 0xfe),
            focus: Color32::from_rgb(0x1d, 0x4e, 0xd8),
        }
    }
}

pub fn screen_width(ctx: &Context) -> f32 {
    ctx.input(|i| i.screen_rect.width())
}

pub fn is_compact_width(width: f32) -> bool {
    width < COMPACT_MAX_WIDTH
}

pub fn is_wide_width(width: f32) -> bool {
    width >= WIDE_MIN_WIDTH
}

pub fn is_compact_ctx(ctx: &Context) -> bool {
    is_compact_width(screen_width(ctx))
}

pub fn is_compact(ui: &Ui) -> bool {
    is_compact_ctx(ui.ctx())
}

pub fn control_height(ui: &Ui) -> f32 {
    if is_compact(ui) {
        COMPACT_CONTROL_HEIGHT
    } else {
        CONTROL_HEIGHT
    }
}

pub fn apply_theme(ctx: &egui::Context, dark: bool, compact: bool) {
    let p = palette(dark);
    let theme = if dark {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    };
    ctx.set_theme(theme);
    let mut visuals = if dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };

    visuals.window_fill = p.window;
    visuals.panel_fill = p.window;
    visuals.window_stroke = Stroke::new(1.0_f32, p.border);
    visuals.extreme_bg_color = p.surface2;
    visuals.faint_bg_color = p.surface;
    visuals.selection.bg_fill = p.accent;
    visuals.selection.stroke = Stroke::new(1.0_f32, p.on_accent);
    visuals.hyperlink_color = p.info;

    // Non-interactive surfaces (cards, separators, labels).
    visuals.widgets.noninteractive.bg_fill = p.surface;
    visuals.widgets.noninteractive.weak_bg_fill = p.surface;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(RADIUS_MD);

    // Default control state.
    visuals.widgets.inactive.bg_fill = p.surface2;
    visuals.widgets.inactive.weak_bg_fill = p.surface2;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.text);
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.border);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(RADIUS_MD);
    visuals.widgets.inactive.expansion = 0.0;

    // Hover state.
    visuals.widgets.hovered.bg_fill = p.surface_hover;
    visuals.widgets.hovered.weak_bg_fill = p.surface_hover;
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.text);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.border_strong);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(RADIUS_MD);
    visuals.widgets.hovered.expansion = 0.0;

    // Active / pressed state.
    visuals.widgets.active.bg_fill = p.accent_soft;
    visuals.widgets.active.weak_bg_fill = p.accent_soft;
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.text);
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.accent);
    visuals.widgets.active.corner_radius = CornerRadius::same(RADIUS_MD);
    visuals.widgets.active.expansion = 0.0;

    // Open state (menus, combos).
    visuals.widgets.open.bg_fill = p.surface_hover;
    visuals.widgets.open.weak_bg_fill = p.surface_hover;
    visuals.widgets.open.fg_stroke = Stroke::new(1.0_f32, p.text);
    visuals.widgets.open.bg_stroke = Stroke::new(1.0_f32, p.accent);
    visuals.widgets.open.corner_radius = CornerRadius::same(RADIUS_MD);

    visuals.window_corner_radius = CornerRadius::same(RADIUS_LG);

    let control_h = if compact {
        COMPACT_CONTROL_HEIGHT
    } else {
        CONTROL_HEIGHT
    };
    ctx.style_mut_of(theme, |style| {
        style.visuals = visuals;
        style.spacing.item_spacing = egui::vec2(SPACE_SM, SPACE_SM);
        style.spacing.button_padding = egui::vec2(14.0, if compact { 10.0 } else { 8.0 });
        style.spacing.interact_size = egui::vec2(control_h, control_h);
        style.spacing.combo_width = 180.0;
    });
}
