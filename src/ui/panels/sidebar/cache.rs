use eframe::egui::{self, RichText};

use spacehound::format::human_size;

use crate::ui::text::fit;

use super::{SidebarActions, SidebarData};

pub(super) fn show(ui: &mut egui::Ui, data: &SidebarData, actions: &mut SidebarActions) {
    if data.cached.is_empty() && !data.snapshot_available {
        return;
    }
    let palette = data.palette;
    ui.add_space(8.0);
    ui.separator();
    ui.add_space(4.0);
    ui.label(RichText::new("Cached scans").strong().size(13.0));
    for (index, path, size) in &data.cached {
        ui.horizontal(|ui| {
            if ui
                .small_button("Open")
                .on_hover_text("Show this scan without touching the disk")
                .clicked()
            {
                actions.open_cache = Some(*index);
            }
            ui.label(
                RichText::new(fit(path, 150.0, 10.0))
                    .size(10.0)
                    .color(palette.text),
            )
            .on_hover_text(path);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    RichText::new(human_size(*size))
                        .size(10.0)
                        .color(palette.dim),
                );
            });
        });
    }
    if data.snapshot_available
        && ui
            .small_button("Restore last scan")
            .on_hover_text("Load the snapshot saved by the last scan; it may be stale")
            .clicked()
    {
        actions.restore_snapshot = true;
    }
}
