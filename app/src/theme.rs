//! Dark theme, palette, gradients, small animations and shared UI building blocks.

use eframe::egui::{self, Color32, CornerRadius, Pos2, Rect, Stroke, Visuals};

pub const BG: Color32 = Color32::from_rgb(11, 13, 18);
pub const BG_TOP: Color32 = Color32::from_rgb(20, 23, 33);
pub const PANEL: Color32 = Color32::from_rgb(17, 20, 28);
pub const PANEL_BOTTOM: Color32 = Color32::from_rgb(12, 14, 20);
pub const CARD: Color32 = Color32::from_rgb(24, 28, 38);
pub const CARD_HOVER: Color32 = Color32::from_rgb(33, 39, 53);
pub const BORDER: Color32 = Color32::from_rgb(44, 51, 67);
pub const TEXT: Color32 = Color32::from_rgb(237, 240, 247);
pub const MUTED: Color32 = Color32::from_rgb(150, 159, 180);
pub const ACCENT: Color32 = Color32::from_rgb(255, 122, 52);
pub const ACCENT_HI: Color32 = Color32::from_rgb(255, 180, 88);
pub const ACCENT_SOFT: Color32 = Color32::from_rgb(70, 40, 23);
pub const OK: Color32 = Color32::from_rgb(64, 208, 150);
pub const WARN: Color32 = Color32::from_rgb(246, 188, 76);
pub const ERR: Color32 = Color32::from_rgb(244, 94, 86);
pub const INFO: Color32 = Color32::from_rgb(98, 168, 255);

pub fn with_alpha(c: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

pub fn lerp(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()))
}

pub fn ease_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

/// Smooth 0..1 oscillation for pulsing live indicators.
pub fn pulse(ctx: &egui::Context, speed: f32) -> f32 {
    let t = ctx.input(|i| i.time) as f32;
    0.5 + 0.5 * (t * speed).sin()
}

pub fn pulse_color(ctx: &egui::Context, color: Color32) -> Color32 {
    lerp(color, Color32::WHITE, 0.32 * pulse(ctx, 4.5))
}

pub fn vertical_gradient(painter: &egui::Painter, rect: Rect, top: Color32, bottom: Color32) {
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(rect.left_top(), top);
    mesh.colored_vertex(rect.right_top(), top);
    mesh.colored_vertex(rect.left_bottom(), bottom);
    mesh.colored_vertex(rect.right_bottom(), bottom);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(1, 3, 2);
    painter.add(egui::Shape::mesh(mesh));
}

pub fn horizontal_gradient(painter: &egui::Painter, rect: Rect, left: Color32, right: Color32) {
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(rect.left_top(), left);
    mesh.colored_vertex(rect.right_top(), right);
    mesh.colored_vertex(rect.left_bottom(), left);
    mesh.colored_vertex(rect.right_bottom(), right);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(1, 3, 2);
    painter.add(egui::Shape::mesh(mesh));
}

/// Soft radial glow built from a few translucent circles.
pub fn glow(painter: &egui::Painter, center: Pos2, radius: f32, color: Color32, strength: f32) {
    let steps = 8;
    for i in 0..steps {
        let t = (i as f32 + 1.0) / steps as f32;
        let r = radius * (1.0 - t * 0.72);
        let a = (strength * 255.0 * (0.25 + 0.75 * t) * 2.0 / steps as f32).min(255.0) as u8;
        if a > 0 {
            painter.circle_filled(center, r, with_alpha(color, a));
        }
    }
}

pub fn apply(ctx: &egui::Context) {
    let mut v = Visuals::dark();
    v.panel_fill = PANEL;
    v.window_fill = CARD;
    v.faint_bg_color = Color32::from_rgb(20, 23, 31);
    v.extreme_bg_color = Color32::from_rgb(9, 11, 15);
    v.override_text_color = Some(TEXT);
    v.selection.bg_fill = Color32::from_rgb(84, 50, 28);
    v.selection.stroke = Stroke::new(1.0, ACCENT);
    v.hyperlink_color = INFO;
    v.warn_fg_color = WARN;
    v.error_fg_color = ERR;
    v.window_stroke = Stroke::new(1.0, BORDER);
    v.widgets.noninteractive.bg_fill = CARD;
    v.widgets.noninteractive.weak_bg_fill = CARD;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT);
    v.widgets.inactive.bg_fill = Color32::from_rgb(36, 41, 54);
    v.widgets.inactive.weak_bg_fill = Color32::from_rgb(36, 41, 54);
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER);
    v.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT);
    v.widgets.hovered.bg_fill = Color32::from_rgb(49, 56, 73);
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(49, 56, 73);
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, ACCENT);
    v.widgets.hovered.fg_stroke = Stroke::new(1.0, TEXT);
    v.widgets.active.bg_fill = Color32::from_rgb(86, 54, 34);
    v.widgets.active.weak_bg_fill = Color32::from_rgb(86, 54, 34);
    v.widgets.active.bg_stroke = Stroke::new(1.0, ACCENT);
    v.widgets.open.bg_fill = Color32::from_rgb(36, 41, 54);
    v.window_corner_radius = CornerRadius::same(12);
    ctx.set_visuals(v);

    ctx.all_styles_mut(|style| {
        style.animation_time = 0.16;
        style.spacing.item_spacing = egui::vec2(8.0, 7.0);
        style.spacing.button_padding = egui::vec2(13.0, 6.5);
        style.spacing.interact_size.y = 27.0;
        style.spacing.scroll.bar_width = 9.0;
        style.text_styles.insert(egui::TextStyle::Heading, egui::FontId::proportional(22.0));
        style.text_styles.insert(egui::TextStyle::Body, egui::FontId::proportional(14.0));
        style.text_styles.insert(egui::TextStyle::Button, egui::FontId::proportional(13.5));
        style.text_styles.insert(egui::TextStyle::Monospace, egui::FontId::monospace(12.0));
    });
}

/// Page title with an accent gradient underline.
pub fn header(ui: &mut egui::Ui, title: &str) {
    ui.label(egui::RichText::new(title).strong().size(22.0).color(TEXT));
    ui.add_space(2.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(76.0, 3.0), egui::Sense::hover());
    horizontal_gradient(ui.painter(), rect, ACCENT, with_alpha(ACCENT, 0));
    ui.add_space(7.0);
}

/// Rounded card with a small accent bar next to the title and a subtle top highlight.
pub fn card(ui: &mut egui::Ui, title: &str, add: impl FnOnce(&mut egui::Ui)) {
    let width = ui.available_width();
    let resp = egui::Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::symmetric(16, 14))
        .outer_margin(egui::Margin::symmetric(0, 6))
        .show(ui, |ui| {
            ui.set_width((width - 32.0).max(0.0));
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(egui::vec2(4.0, 14.0), egui::Sense::hover());
                ui.painter().rect_filled(rect, CornerRadius::same(2), ACCENT);
                ui.add_space(2.0);
                ui.label(egui::RichText::new(title).strong().size(13.5).color(TEXT));
            });
            ui.add_space(6.0);
            add(ui);
        });
    let r = resp.response.rect;
    let hl = Rect::from_min_size(r.left_top() + egui::vec2(10.0, 0.0), egui::vec2((r.width() - 20.0).max(0.0), 1.0));
    ui.painter().rect_filled(hl, CornerRadius::same(1), with_alpha(Color32::WHITE, 10));
}

pub fn badge(ui: &mut egui::Ui, text: &str, color: Color32) -> egui::Response {
    egui::Frame::new()
        .fill(with_alpha(color, 38))
        .stroke(Stroke::new(1.0, with_alpha(color, 170)))
        .corner_radius(CornerRadius::same(11))
        .inner_margin(egui::Margin::symmetric(10, 2))
        .show(ui, |ui| ui.label(egui::RichText::new(text).color(color).size(11.5).strong()))
        .inner
}

/// Key/value row with a fixed-width muted key column.
pub fn kv(ui: &mut egui::Ui, key: &str, value: &str) {
    ui.horizontal(|ui| {
        ui.add_sized([185.0, 19.0], egui::Label::new(egui::RichText::new(key).color(MUTED)));
        ui.label(egui::RichText::new(value).color(TEXT));
    });
}

pub fn accent_button(text: &str) -> egui::Button<'static> {
    egui::Button::new(egui::RichText::new(text.to_string()).strong().color(Color32::from_rgb(26, 13, 6)))
        .fill(ACCENT)
        .corner_radius(CornerRadius::same(7))
}

pub fn primary_button(text: &str) -> egui::Button<'static> {
    accent_button(text).min_size(egui::vec2(0.0, 36.0))
}

/// Brand mark: rounded accent tile with "FB".
pub fn logo(ui: &mut egui::Ui, size: f32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    let p = ui.painter();
    glow(p, rect.center() + egui::vec2(0.0, 2.0), size * 1.15, ACCENT, 0.30);
    vertical_gradient(p, rect, ACCENT_HI, ACCENT);
    p.rect_stroke(rect, CornerRadius::same(8), Stroke::new(1.0, with_alpha(Color32::WHITE, 40)), egui::StrokeKind::Inside);
    p.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        "FB",
        egui::FontId::proportional(size * 0.44),
        Color32::from_rgb(26, 13, 6),
    );
}
