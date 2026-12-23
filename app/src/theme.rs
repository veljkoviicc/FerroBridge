//! Dark theme, palette and shared UI building blocks.

use eframe::egui::{self, Color32, CornerRadius, Stroke, Visuals};

pub const BG: Color32 = Color32::from_rgb(15, 17, 21);
pub const PANEL: Color32 = Color32::from_rgb(21, 23, 28);
pub const CARD: Color32 = Color32::from_rgb(28, 31, 38);
pub const BORDER: Color32 = Color32::from_rgb(46, 51, 62);
pub const TEXT: Color32 = Color32::from_rgb(232, 235, 242);
pub const MUTED: Color32 = Color32::from_rgb(140, 147, 162);
pub const ACCENT: Color32 = Color32::from_rgb(232, 110, 48);
pub const ACCENT_SOFT: Color32 = Color32::from_rgb(58, 36, 26);
pub const OK: Color32 = Color32::from_rgb(76, 195, 138);
pub const WARN: Color32 = Color32::from_rgb(229, 177, 67);
pub const ERR: Color32 = Color32::from_rgb(229, 83, 75);
pub const INFO: Color32 = Color32::from_rgb(91, 156, 245);

pub fn apply(ctx: &egui::Context) {
    let mut v = Visuals::dark();
    v.panel_fill = PANEL;
    v.window_fill = CARD;
    v.faint_bg_color = Color32::from_rgb(25, 27, 33);
    v.extreme_bg_color = Color32::from_rgb(12, 13, 16);
    v.override_text_color = Some(TEXT);
    v.selection.bg_fill = Color32::from_rgb(70, 50, 36);
    v.selection.stroke = Stroke::new(1.0, ACCENT);
    v.hyperlink_color = INFO;
    v.warn_fg_color = WARN;
    v.error_fg_color = ERR;
    v.window_stroke = Stroke::new(1.0, BORDER);
    v.widgets.noninteractive.bg_fill = CARD;
    v.widgets.noninteractive.weak_bg_fill = CARD;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT);
    v.widgets.inactive.bg_fill = Color32::from_rgb(39, 43, 52);
    v.widgets.inactive.weak_bg_fill = Color32::from_rgb(39, 43, 52);
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER);
    v.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT);
    v.widgets.hovered.bg_fill = Color32::from_rgb(52, 57, 70);
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(52, 57, 70);
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, ACCENT);
    v.widgets.hovered.fg_stroke = Stroke::new(1.0, TEXT);
    v.widgets.active.bg_fill = Color32::from_rgb(74, 58, 46);
    v.widgets.active.weak_bg_fill = Color32::from_rgb(74, 58, 46);
    v.widgets.active.bg_stroke = Stroke::new(1.0, ACCENT);
    v.widgets.open.bg_fill = Color32::from_rgb(39, 43, 52);
    v.window_corner_radius = CornerRadius::same(10);
    ctx.set_visuals(v);

    ctx.all_styles_mut(|style| {
        style.spacing.item_spacing = egui::vec2(8.0, 7.0);
        style.spacing.button_padding = egui::vec2(12.0, 6.0);
        style.spacing.interact_size.y = 26.0;
        style.text_styles.insert(egui::TextStyle::Heading, egui::FontId::proportional(22.0));
        style.text_styles.insert(egui::TextStyle::Body, egui::FontId::proportional(13.5));
        style.text_styles.insert(egui::TextStyle::Button, egui::FontId::proportional(13.5));
        style.text_styles.insert(egui::TextStyle::Monospace, egui::FontId::monospace(12.0));
    });
}

/// Rounded card with a small accent bar next to the title.
pub fn card(ui: &mut egui::Ui, title: &str, add: impl FnOnce(&mut egui::Ui)) {
    let width = ui.available_width();
    egui::Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(egui::Margin::same(14))
        .outer_margin(egui::Margin::symmetric(0, 5))
        .show(ui, |ui| {
            ui.set_width((width - 28.0).max(0.0));
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(egui::vec2(4.0, 14.0), egui::Sense::hover());
                ui.painter().rect_filled(rect, CornerRadius::same(2), ACCENT);
                ui.add_space(2.0);
                ui.label(egui::RichText::new(title).strong().size(13.5).color(TEXT));
            });
            ui.add_space(4.0);
            add(ui);
        });
}

pub fn badge(ui: &mut egui::Ui, text: &str, color: Color32) -> egui::Response {
    egui::Frame::new()
        .fill(Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 34))
        .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 190)))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::symmetric(9, 2))
        .show(ui, |ui| ui.label(egui::RichText::new(text).color(color).size(11.5).strong()))
        .inner
}

/// Key/value row with a fixed-width muted key column.
pub fn kv(ui: &mut egui::Ui, key: &str, value: &str) {
    ui.horizontal(|ui| {
        ui.add_sized([185.0, 18.0], egui::Label::new(egui::RichText::new(key).color(MUTED)));
        ui.label(egui::RichText::new(value).color(TEXT));
    });
}

pub fn accent_button(text: &str) -> egui::Button<'static> {
    egui::Button::new(egui::RichText::new(text.to_string()).strong().color(Color32::from_rgb(20, 12, 8)))
        .fill(ACCENT)
        .corner_radius(CornerRadius::same(6))
}

pub fn primary_button(text: &str) -> egui::Button<'static> {
    accent_button(text).min_size(egui::vec2(0.0, 34.0))
}
