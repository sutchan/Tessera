//! The Tessera mark, drawn from the same 64×64 geometry as the packaged icon.

use eframe::egui::{self, Color32, Rect, Sense, Stroke, StrokeKind, Vec2};

const BLUE: Color32 = Color32::from_rgb(0x4f, 0x8c, 0xff);
const TEAL: Color32 = Color32::from_rgb(0x2f, 0xb3, 0xa6);
const AMBER: Color32 = Color32::from_rgb(0xff, 0xc2, 0x4b);
const INK: Color32 = Color32::from_rgb(0x10, 0x13, 0x18);
const BORDER: Color32 = Color32::from_rgb(0x2a, 0x33, 0x41);

/// A compact app-icon badge for the toolbar. The returned response covers only
/// the square, so callers can attach hover text or a double-click action.
pub fn app_icon(ui: &mut egui::Ui, size: f32) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    if ui.is_rect_visible(rect) {
        paint(ui.painter(), rect);
    }
    response
}

fn paint(painter: &egui::Painter, rect: Rect) {
    let scale = rect.width() / 64.0;
    painter.rect(
        rect,
        (14.0 * scale) as u8,
        INK,
        Stroke::new(1.5 * scale, BORDER),
        StrokeKind::Inside,
    );
    for (x, y, w, h, color) in [
        (8.0, 8.0, 23.0, 18.0, BLUE),
        (35.0, 8.0, 21.0, 18.0, TEAL),
        (18.0, 30.0, 28.0, 26.0, AMBER),
    ] {
        let min = rect.min + Vec2::new(x, y) * scale;
        let tile = Rect::from_min_size(min, Vec2::new(w, h) * scale);
        painter.rect_filled(tile, (4.2 * scale) as u8, color);
    }
}
