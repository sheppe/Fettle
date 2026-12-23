// SPDX-License-Identifier: MIT
//! Explicit Fettle visual design system (UI-T0): palette, spacing grid, radii
//! and type scale installed once per egui context. Shared by the desktop app
//! and kittest tests so UI assertions can refer to the same tokens.

use egui::{Color32, CornerRadius, FontFamily, FontId, Margin, RichText, Stroke, TextStyle, Vec2};

/// Surfaces (UI review P1-1).
pub const WINDOW_BG: Color32 = Color32::from_rgb(0x15, 0x17, 0x1b);
pub const PANEL_BG: Color32 = Color32::from_rgb(0x1c, 0x1f, 0x25);
pub const VIEWPORT_BG: Color32 = Color32::from_rgb(0x0e, 0x11, 0x16);
pub const BORDER: Color32 = Color32::from_rgb(0x2c, 0x32, 0x3c);
pub const RAISED: Color32 = Color32::from_rgb(0x26, 0x2b, 0x34);
pub const HOVER: Color32 = Color32::from_rgb(0x30, 0x37, 0x44);
pub const PRESSED: Color32 = Color32::from_rgb(0x36, 0x3e, 0x4d);
pub const INPUT_BG: Color32 = Color32::from_rgb(0x12, 0x15, 0x1a);
pub const BORDER_STRONG: Color32 = Color32::from_rgb(0x3a, 0x43, 0x52);

/// Text roles (>= 4.5:1 contrast on panels/instructions). Never use `.weak()`
/// for instruction copy; use these explicit roles instead.
pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(0xe7, 0xea, 0xf0);
pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(0xb1, 0xba, 0xc7);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(0x8e, 0x99, 0xa8);

/// Semantic accents.
pub const ACCENT: Color32 = Color32::from_rgb(0x2f, 0xb6, 0xa8);
pub const ACCENT_HOVER: Color32 = Color32::from_rgb(0x3a, 0xc7, 0xb8);
pub const ACCENT_ON: Color32 = Color32::from_rgb(0x0b, 0x1f, 0x1c);
pub const ACCENT_SOFT: Color32 = Color32::from_rgba_premultiplied(8, 29, 27, 41);
pub const ERROR: Color32 = Color32::from_rgb(0xff, 0x6b, 0x5a);
pub const WARNING: Color32 = Color32::from_rgb(0xf0, 0xb2, 0x4a);
pub const SUCCESS: Color32 = Color32::from_rgb(0x58, 0xc4, 0x8a);
pub const AXIS_X: Color32 = Color32::from_rgb(0xe5, 0x53, 0x4b);
pub const AXIS_Y: Color32 = Color32::from_rgb(0x57, 0xb8, 0x5c);
pub const AXIS_Z: Color32 = Color32::from_rgb(0x4a, 0x8f, 0xe7);
pub const CARD_SCRIM: Color32 = Color32::from_rgba_premultiplied(18, 22, 30, 235);
pub const ERROR_BG: Color32 = Color32::from_rgba_premultiplied(36, 15, 13, 36);
pub const WARNING_BG: Color32 = Color32::from_rgba_premultiplied(29, 22, 9, 31);

/// Base spacing grid (8 px) and layout constants.
pub const GRID: f32 = 8.0;
pub const PANEL_PAD: f32 = 12.0;
pub const ROW_GAP: f32 = 8.0;
pub const RADIUS: f32 = 6.0;
pub const CONTROL_H: f32 = 30.0;
pub const PANEL_W: f32 = 240.0;
pub const STATUS_H: f32 = 30.0;
pub const TOOLBAR_H: f32 = 40.0;

/// Type scale.
pub const BODY_SIZE: f32 = 13.5;
pub const SMALL_SIZE: f32 = 11.5;
pub const BUTTON_SIZE: f32 = 12.5;
pub const PANEL_TITLE_SIZE: f32 = 15.0;
pub const DIALOG_TITLE_SIZE: f32 = 17.0;

/// Install the explicit Fettle dark theme. Idempotent; call once per context
/// at startup (app and tests share this helper).
pub fn install(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
    ctx.style_mut_of(egui::Theme::Dark, apply_to_style);
}

fn apply_to_style(style: &mut egui::Style) {
    // Type scale.
    style.text_styles.insert(
        TextStyle::Body,
        FontId::new(BODY_SIZE, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Button,
        FontId::new(BUTTON_SIZE, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Small,
        FontId::new(SMALL_SIZE, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Heading,
        FontId::new(PANEL_TITLE_SIZE, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Monospace,
        FontId::new(12.5, FontFamily::Monospace),
    );

    // 8 px spacing grid, roomy control height, 6 px radii.
    style.spacing.item_spacing = Vec2::new(GRID, 6.0);
    style.spacing.button_padding = Vec2::new(8.0, 6.0);
    style.spacing.interact_size = Vec2::new(30.0, CONTROL_H);
    style.spacing.window_margin = Margin::same(PANEL_PAD as i8);
    style.spacing.menu_margin = Margin::same(GRID as i8);
    style.spacing.indent = 16.0;
    style.spacing.scroll.bar_width = 8.0;
    // Surface-coloured scrollbar handle (no bright foreground line when idle);
    // keep floating bars so they never steal layout width from fixed panels.
    style.spacing.scroll.foreground_color = false;

    // Dark palette.
    let mut v = egui::Visuals::dark();
    v.dark_mode = true;
    v.override_text_color = Some(TEXT_PRIMARY);
    v.weak_text_color = Some(TEXT_MUTED);
    v.panel_fill = PANEL_BG;
    v.window_fill = WINDOW_BG;
    v.extreme_bg_color = VIEWPORT_BG;
    v.text_edit_bg_color = Some(INPUT_BG);
    v.code_bg_color = RAISED;
    v.faint_bg_color = RAISED;
    v.window_stroke = Stroke::new(1.0, BORDER);
    v.window_corner_radius = CornerRadius::same(8);
    v.menu_corner_radius = CornerRadius::same(6);
    v.hyperlink_color = ACCENT;
    v.warn_fg_color = WARNING;
    v.error_fg_color = ERROR;
    v.selection.bg_fill = Color32::from_rgba_unmultiplied(0x2f, 0xb6, 0xa8, 64);
    v.selection.stroke = Stroke::new(1.5, ACCENT);

    let r = CornerRadius::same(RADIUS as u8);
    v.widgets.noninteractive = egui::style::WidgetVisuals {
        bg_fill: PANEL_BG,
        weak_bg_fill: PANEL_BG,
        bg_stroke: Stroke::new(1.0, BORDER),
        corner_radius: r,
        fg_stroke: Stroke::new(1.0, TEXT_PRIMARY),
        expansion: 0.0,
    };
    v.widgets.inactive = egui::style::WidgetVisuals {
        bg_fill: RAISED,
        weak_bg_fill: RAISED,
        bg_stroke: Stroke::new(1.0, BORDER),
        corner_radius: r,
        fg_stroke: Stroke::new(1.0, TEXT_PRIMARY),
        expansion: 0.0,
    };
    v.widgets.hovered = egui::style::WidgetVisuals {
        bg_fill: HOVER,
        weak_bg_fill: HOVER,
        bg_stroke: Stroke::new(1.0, ACCENT),
        corner_radius: r,
        fg_stroke: Stroke::new(1.0, TEXT_PRIMARY),
        expansion: 0.0,
    };
    v.widgets.active = egui::style::WidgetVisuals {
        bg_fill: PRESSED,
        weak_bg_fill: PRESSED,
        bg_stroke: Stroke::new(2.0, ACCENT),
        corner_radius: r,
        fg_stroke: Stroke::new(1.0, TEXT_PRIMARY),
        expansion: 0.0,
    };
    v.widgets.open = egui::style::WidgetVisuals {
        bg_fill: HOVER,
        weak_bg_fill: HOVER,
        bg_stroke: Stroke::new(1.0, ACCENT),
        corner_radius: r,
        fg_stroke: Stroke::new(1.0, TEXT_PRIMARY),
        expansion: 0.0,
    };
    style.visuals = v;
}

/// Panel/section title: 15 px semibold primary.
pub fn panel_title(text: impl Into<String>) -> RichText {
    RichText::new(text)
        .size(PANEL_TITLE_SIZE)
        .strong()
        .color(TEXT_PRIMARY)
}

/// Dialog title: 17 px semibold primary.
pub fn dialog_title(text: impl Into<String>) -> RichText {
    RichText::new(text)
        .size(DIALOG_TITLE_SIZE)
        .strong()
        .color(TEXT_PRIMARY)
}

/// Primary/instruction body copy at the explicit readable text role (never
/// `.weak()`).
pub fn body(text: impl Into<String>) -> RichText {
    RichText::new(text).size(BODY_SIZE).color(TEXT_PRIMARY)
}

/// Secondary instruction/detail copy at >= 4.5:1 contrast.
pub fn secondary(text: impl Into<String>) -> RichText {
    RichText::new(text).size(BODY_SIZE).color(TEXT_SECONDARY)
}

/// Small label / micro copy (never used for instructions).
pub fn small_muted(text: impl Into<String>) -> RichText {
    RichText::new(text).size(SMALL_SIZE).color(TEXT_MUTED)
}

/// Accent-filled primary button (dark text on teal, 28 px minimum height).
pub fn primary_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    let text = RichText::new(label)
        .size(BUTTON_SIZE)
        .strong()
        .color(ACCENT_ON);
    ui.add(
        egui::Button::new(text)
            .fill(ACCENT)
            .stroke(Stroke::new(1.0, ACCENT))
            .corner_radius(CornerRadius::same(RADIUS as u8))
            .min_size(Vec2::new(0.0, CONTROL_H)),
    )
}

/// Standard 28 px toolbar / action button.
pub fn control_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(label).size(BUTTON_SIZE).color(TEXT_PRIMARY))
            .min_size(Vec2::new(0.0, CONTROL_H)),
    )
}
