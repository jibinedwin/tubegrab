use egui::{Color32, CornerRadius, Stroke, Visuals};

/// Maximum width of the page content column. Wider windows center the column.
pub const PAGE_MAX_WIDTH: f32 = 1000.0;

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

/// Height of inputs and buttons. Keeps every control on the same row aligned.
pub const CONTROL_HEIGHT: f32 = 34.0;

/// Width of the label column in form rows.
pub const LABEL_WIDTH: f32 = 190.0;

/// Width of folder text fields in Settings.
pub const FIELD_WIDTH: f32 = 340.0;

#[derive(Debug, Clone, Copy)]
pub struct ThemePalette {
    pub window: Color32,
    pub sidebar: Color32,
    pub surface: Color32,
    pub surface2: Color32,
    pub border: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub accent: Color32,
    pub success: Color32,
    pub danger: Color32,
    pub warning: Color32,
    pub info: Color32,
}

pub fn palette(dark: bool) -> ThemePalette {
    if dark {
        ThemePalette {
            window: Color32::from_rgb(0x0d, 0x0f, 0x14),
            sidebar: Color32::from_rgb(0x11, 0x14, 0x1b),
            surface: Color32::from_rgb(0x16, 0x1a, 0x22),
            surface2: Color32::from_rgb(0x1d, 0x22, 0x2c),
            border: Color32::from_rgb(0x25, 0x2b, 0x37),
            text: Color32::from_rgb(0xee, 0xf1, 0xf6),
            muted: Color32::from_rgb(0x98, 0xa2, 0xb3),
            accent: Color32::from_rgb(0xff, 0x3b, 0x5c),
            success: Color32::from_rgb(0x34, 0xd3, 0x99),
            danger: Color32::from_rgb(0xff, 0x6b, 0x6b),
            warning: Color32::from_rgb(0xfb, 0xbf, 0x24),
            info: Color32::from_rgb(0x60, 0xa5, 0xfa),
        }
    } else {
        ThemePalette {
            window: Color32::from_rgb(0xf4, 0xf6, 0xfa),
            sidebar: Color32::from_rgb(0xff, 0xff, 0xff),
            surface: Color32::from_rgb(0xff, 0xff, 0xff),
            surface2: Color32::from_rgb(0xf2, 0xf5, 0xfa),
            border: Color32::from_rgb(0xe1, 0xe6, 0xef),
            text: Color32::from_rgb(0x12, 0x18, 0x26),
            muted: Color32::from_rgb(0x66, 0x70, 0x85),
            accent: Color32::from_rgb(0xe8, 0x26, 0x4a),
            success: Color32::from_rgb(0x05, 0x96, 0x69),
            danger: Color32::from_rgb(0xdc, 0x26, 0x26),
            warning: Color32::from_rgb(0xb4, 0x53, 0x09),
            info: Color32::from_rgb(0x25, 0x63, 0xeb),
        }
    }
}

pub fn apply_theme(ctx: &egui::Context, dark: bool) {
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
    visuals.selection.stroke = Stroke::new(1.0_f32, Color32::WHITE);
    visuals.hyperlink_color = p.info;

    // Non-interactive surfaces (cards, separators, labels).
    visuals.widgets.noninteractive.bg_fill = p.surface;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(RADIUS_MD);

    // Default control state.
    visuals.widgets.inactive.bg_fill = p.surface2;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.text);
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.border);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(RADIUS_MD);
    visuals.widgets.inactive.expansion = 0.0;

    // Hover state: same surface, accent border for a clear cue.
    visuals.widgets.hovered.bg_fill = p.surface2;
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.text);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.accent);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(RADIUS_MD);
    visuals.widgets.hovered.expansion = 0.0;

    // Active / pressed state.
    visuals.widgets.active.bg_fill = p.surface2;
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.text);
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.accent);
    visuals.widgets.active.corner_radius = CornerRadius::same(RADIUS_MD);
    visuals.widgets.active.expansion = 0.0;

    // Open state (menus, combos).
    visuals.widgets.open.bg_fill = p.surface2;
    visuals.widgets.open.fg_stroke = Stroke::new(1.0_f32, p.text);
    visuals.widgets.open.bg_stroke = Stroke::new(1.0_f32, p.accent);
    visuals.widgets.open.corner_radius = CornerRadius::same(RADIUS_MD);

    visuals.window_corner_radius = CornerRadius::same(RADIUS_LG);

    ctx.style_mut_of(theme, |style| {
        style.visuals = visuals;
        style.spacing.item_spacing = egui::vec2(SPACE_SM, SPACE_SM);
        style.spacing.button_padding = egui::vec2(12.0, 6.0);
        style.spacing.interact_size = egui::vec2(36.0, CONTROL_HEIGHT);
        style.spacing.combo_width = 180.0;
    });
}
