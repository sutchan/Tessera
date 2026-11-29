use eframe::egui::{self, RichText, Sense};

use crate::ui::text::fit;
use crate::ui::treemap_view::packed;

use super::{SidebarActions, SidebarData};

pub(super) fn show(ui: &mut egui::Ui, data: &SidebarData, actions: &mut SidebarActions) {
    let palette = data.palette;
    ui.add_space(8.0);
    ui.separator();
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new("Color tags").strong().size(13.0));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(format!(
                    "{}/{}",
                    data.tags.len(),
                    spacehound::tags::MAX_TAGS
                ))
                .size(10.0)
                .color(palette.dim),
            );
        });
    });
    if data.tags.is_empty() {
        ui.label(
            RichText::new("No tags yet — add one to paint matches.")
                .size(10.5)
                .color(palette.dim),
        );
    }
    for (index, tag) in data.tags.iter().enumerate() {
        ui.horizontal(|ui| {
            let (swatch, _) = ui.allocate_exact_size(egui::vec2(9.0, 9.0), Sense::hover());
            ui.painter().rect_filled(swatch, 2.0, packed(tag.color));
            ui.label(RichText::new(&tag.label).size(11.0))
                .on_hover_text(format!("Rule: {}", tag.rule()));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("×").on_hover_text("Remove tag").clicked() {
                    actions.remove_tag = Some(index);
                }
            });
        });
        ui.label(
            RichText::new(fit(&format!("  {}", tag.rule()), 215.0, 9.5))
                .size(9.5)
                .color(palette.dim),
        );
    }
    if !data.tags_full && ui.small_button("+ Add tag").clicked() {
        actions.add_tag = true;
    }
}
