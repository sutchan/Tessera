use eframe::egui::{self, Align2, Color32, FontId, Sense, Stroke, StrokeKind};

use crate::ui::text::fit;
use crate::ui::theme::Palette;

#[allow(clippy::too_many_arguments)]
pub(super) fn row(
    ui: &mut egui::Ui,
    name: &str,
    size: String,
    percent_text: Option<String>,
    swatch: Color32,
    selected: bool,
    palette: Palette,
    lang: tessera::i18n::Lang,
) -> egui::Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 21.0), Sense::click());
    if response.hovered() {
        ui.painter().rect_filled(rect, 3.0, palette.panel_alt);
    } else if selected {
        ui.painter().rect_filled(rect, 3.0, palette.accent_soft);
    }
    if selected {
        ui.painter().rect_stroke(
            rect,
            3.0,
            Stroke::new(1.0, palette.accent),
            StrokeKind::Inside,
        );
    }

    let swatch_rect =
        egui::Rect::from_min_size(rect.min + egui::vec2(4.0, 6.0), egui::vec2(8.0, 9.0));
    ui.painter().rect_filled(swatch_rect, 2.0, swatch);

    let right_width = 92.0;
    let name_width = (width - right_width - 22.0).max(20.0);
    ui.painter().text(
        rect.min + egui::vec2(16.0, 5.0),
        Align2::LEFT_TOP,
        fit(name, name_width, 11.0),
        FontId::proportional(11.0),
        palette.text,
    );

    let mut right = size;
    if let Some(extra) = percent_text {
        right.push_str("  ");
        right.push_str(&extra);
    }
    ui.painter().text(
        rect.right_center() - egui::vec2(6.0, 0.0),
        Align2::RIGHT_CENTER,
        right,
        FontId::proportional(10.0),
        palette.dim,
    );

    // Both callers only navigate/select inside Tessera; neither opens the
    // file with a system application, so do not promise "open" here.
    response.on_hover_text(format!(
        "{name}\n{}",
        lang.t(
            "Click to select · double-click a folder to zoom in",
            "单击选中 · 双击文件夹放大"
        )
    ))
}
