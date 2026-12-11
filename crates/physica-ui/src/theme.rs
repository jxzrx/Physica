use eframe::egui::{
    self, Color32, CornerRadius, FontFamily, FontId, RichText, Stroke, TextStyle, Visuals,
};
use std::collections::BTreeMap;

pub const BG: Color32 = Color32::from_rgb(7, 9, 12);
pub const SURFACE: Color32 = Color32::from_rgb(14, 17, 22);
pub const ELEVATED: Color32 = Color32::from_rgb(21, 26, 33);
pub const BORDER: Color32 = Color32::from_rgb(37, 44, 53);
pub const TEXT: Color32 = Color32::from_rgb(233, 237, 242);
pub const MUTED: Color32 = Color32::from_rgb(154, 165, 178);
pub const ACCENT: Color32 = Color32::from_rgb(114, 217, 245);
pub const WARNING: Color32 = Color32::from_rgb(242, 185, 91);
pub const ERROR: Color32 = Color32::from_rgb(255, 107, 112);

pub fn apply(ctx: &egui::Context) {
    let mut visuals = Visuals::dark();
    visuals.override_text_color = Some(TEXT);
    visuals.panel_fill = BG;
    visuals.window_fill = SURFACE;
    visuals.faint_bg_color = SURFACE;
    visuals.extreme_bg_color = Color32::from_rgb(5, 7, 10);
    visuals.window_stroke = Stroke::new(1.0, BORDER);
    visuals.window_corner_radius = CornerRadius::same(3);
    visuals.widgets.noninteractive.bg_fill = SURFACE;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, MUTED);
    visuals.widgets.inactive.bg_fill = ELEVATED;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT);
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(30, 40, 48);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, ACCENT);
    visuals.widgets.active.bg_fill = Color32::from_rgb(25, 61, 70);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, ACCENT);
    visuals.selection.bg_fill = Color32::from_rgb(25, 61, 70);
    visuals.selection.stroke = Stroke::new(1.0, ACCENT);
    ctx.set_visuals(visuals.clone());

    let mut text_styles = BTreeMap::new();
    text_styles.insert(TextStyle::Small, FontId::new(11.0, FontFamily::Monospace));
    text_styles.insert(TextStyle::Body, FontId::new(13.0, FontFamily::Proportional));
    text_styles.insert(TextStyle::Button, FontId::new(13.0, FontFamily::Monospace));
    text_styles.insert(TextStyle::Heading, FontId::new(19.0, FontFamily::Monospace));
    text_styles.insert(
        TextStyle::Monospace,
        FontId::new(13.0, FontFamily::Monospace),
    );
    ctx.all_styles_mut(|style| {
        style.text_styles = text_styles.clone();
        style.spacing.item_spacing = egui::vec2(8.0, 6.0);
        style.spacing.button_padding = egui::vec2(10.0, 5.0);
        style.spacing.window_margin = egui::Margin::same(12);
        style.visuals = visuals.clone();
    });
}

pub fn section_heading(ui: &mut egui::Ui, text: &str) {
    ui.add_space(4.0);
    ui.colored_label(
        ACCENT,
        egui::RichText::new(text.to_uppercase())
            .monospace()
            .strong(),
    );
    ui.separator();
}

pub fn muted(ui: &mut egui::Ui, text: impl Into<RichText>) {
    ui.colored_label(MUTED, text);
}
