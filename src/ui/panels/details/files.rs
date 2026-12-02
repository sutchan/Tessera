use eframe::egui::{self, RichText};

use super::rows::row;
use super::DetailsData;

/// Returns the clicked file, if the "Largest files" list was used.
pub(super) fn show(ui: &mut egui::Ui, data: &DetailsData) -> Option<tessera::model::NodeId> {
    if data.top_files.is_empty() {
        return None;
    }
    let palette = data.palette;
    ui.add_space(8.0);
    ui.separator();
    ui.label(
        RichText::new(data.lang.t("Largest files", "最大文件"))
            .strong()
            .size(12.5),
    );
    ui.add_space(2.0);
    let mut clicked = None;
    for (id, name, size, color) in &data.top_files {
        if ui
            .push_id(("details-largest-file", *id), |ui| {
                row(
                    ui,
                    name,
                    tessera::format::human_size(*size),
                    None,
                    *color,
                    data.selected == Some(*id),
                    palette,
                    data.lang,
                )
            })
            .inner
            .clicked()
        {
            clicked = Some(*id);
        }
    }
    clicked
}
