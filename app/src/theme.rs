use eframe::egui::{self, Color32, CornerRadius, Stroke, Visuals};

pub const PANEL: Color32 = Color32::from_rgb(24, 26, 31);
pub const CARD: Color32 = Color32::from_rgb(31, 34, 41);
pub const BORDER: Color32 = Color32::from_rgb(52, 57, 68);
pub const TEXT: Color32 = Color32::from_rgb(228, 231, 238);
pub const MUTED: Color32 = Color32::from_rgb(150, 156, 170);
pub const ACCENT: Color32 = Color32::from_rgb(224, 106, 48);
pub const OK: Color32 = Color32::from_rgb(88, 190, 120);
pub const WARN: Color32 = Color32::from_rgb(230, 180, 70);
pub const ERR: Color32 = Color32::from_rgb(230, 95, 95);
pub const INFO: Color32 = Color32::from_rgb(110, 165, 235);

pub fn apply(ctx: &egui::Context) {
    let mut v = Visuals::dark();
    v.panel_fill = PANEL;
    v.window_fill = CARD;
    v.faint_bg_color = Color32::from_rgb(27, 29, 35);
    v.extreme_bg_color = Color32::from_rgb(14, 15, 18);
    v.override_text_color = Some(TEXT);
    v.selection.bg_fill = Color32::from_rgb(62, 48, 38);
    v.selection.stroke = Stroke::new(1.0, ACCENT);
    v.widgets.noninteractive.bg_fill = CARD;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT);
    v.widgets.inactive.bg_fill = Color32::from_rgb(40, 44, 53);
    v.widgets.inactive.weak_bg_fill = Color32::from_rgb(40, 44, 53);
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER);
    v.widgets.hovered.bg_fill = Color32::from_rgb(54, 58, 70);
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, ACCENT);
    v.widgets.active.bg_fill = Color32::from_rgb(72, 58, 46);
    v.widgets.active.bg_stroke = Stroke::new(1.0, ACCENT);
    v.window_corner_radius = CornerRadius::same(8);
    ctx.set_visuals(v);

    ctx.all_styles_mut(|style| {
        style.spacing.item_spacing = egui::vec2(8.0, 6.0);
        style.spacing.button_padding = egui::vec2(10.0, 5.0);
        style.text_styles.insert(egui::TextStyle::Heading, egui::FontId::proportional(20.0));
        style.text_styles.insert(egui::TextStyle::Body, egui::FontId::proportional(13.5));
        style.text_styles.insert(egui::TextStyle::Button, egui::FontId::proportional(13.5));
        style.text_styles.insert(egui::TextStyle::Monospace, egui::FontId::monospace(12.0));
    });
}

pub fn card(ui: &mut egui::Ui, title: &str, add: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(egui::Margin::same(12))
        .outer_margin(egui::Margin::symmetric(0, 4))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(title).strong().size(14.0).color(ACCENT));
            ui.add_space(4.0);
            add(ui);
        });
}

pub fn badge(ui: &mut egui::Ui, text: &str, color: Color32) {
    egui::Frame::new()
        .fill(Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 38))
        .stroke(Stroke::new(1.0, color))
        .corner_radius(CornerRadius::same(4))
        .inner_margin(egui::Margin::symmetric(8, 2))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(text).color(color).size(12.0).strong());
        });
}

pub fn kv(ui: &mut egui::Ui, key: &str, value: &str) {
    ui.horizontal(|ui| {
        ui.add_sized([170.0, 18.0], egui::Label::new(egui::RichText::new(key).color(MUTED)));
        ui.label(value);
    });
}

pub fn accent_button(text: &str) -> egui::Button<'static> {
    egui::Button::new(egui::RichText::new(text.to_string()).strong().color(Color32::BLACK))
        .fill(ACCENT)
}
