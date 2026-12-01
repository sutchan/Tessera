use eframe::egui::{self, Align2, FontId, Rect};

use spacehound::model::Tree;

use crate::app::View;
use crate::ui::text::fit;
use crate::ui::theme::Palette;

use super::path::relative_path;

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_header(
    painter: &egui::Painter,
    palette: &Palette,
    header: Rect,
    active: bool,
    index: usize,
    tree: &Tree,
    view: &View,
    lang: spacehound::i18n::Lang,
) {
    // Header: view number, path, depth and filter state.
    painter.rect_filled(
        header,
        3.0,
        if active {
            palette.panel_alt
        } else {
            palette.panel
        },
    );
    let number = format!("{}", index + 1);
    let number_width = 16.0;
    painter.text(
        header.min + egui::vec2(7.0, 3.0),
        Align2::LEFT_TOP,
        &number,
        FontId::proportional(10.5),
        if active { palette.accent } else { palette.dim },
    );
    let path = relative_path(tree, view.focus);
    let right_text = format!(
        "D{}  ·  {}",
        view.depth_limit,
        if view.filter_active() {
            view.filter.describe_for(lang)
        } else {
            lang.t("no filter", "无过滤").to_string()
        }
    );
    let right_width = 150.0f32.min(header.width() * 0.4);
    let name_width = (header.width() - number_width - right_width - 10.0).max(20.0);
    painter.text(
        header.min + egui::vec2(7.0 + number_width, 2.0),
        Align2::LEFT_TOP,
        fit(&path, name_width, 10.5),
        FontId::proportional(10.5),
        palette.text,
    );
    painter.text(
        header.right_top() + egui::vec2(-7.0, 4.0),
        Align2::RIGHT_TOP,
        fit(&right_text, right_width, 9.5),
        FontId::proportional(9.5),
        palette.dim,
    );
}
