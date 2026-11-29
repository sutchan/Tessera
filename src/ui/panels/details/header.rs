use eframe::egui::{self, RichText};

use spacehound::format::{human_count, human_size};

use crate::ui::text::{fit, shorten};
use crate::ui::treemap_view::packed;

use super::DetailsData;

/// Returns `Some(reveal)` when a file-manager button was pressed.
pub(super) fn show(ui: &mut egui::Ui, data: &DetailsData) -> Option<bool> {
    let palette = data.palette;
    ui.label(
        RichText::new(shorten(&data.focus_name, 34))
            .strong()
            .size(15.0)
            .color(palette.text),
    );
    ui.label(
        RichText::new(fit(&data.focus_path, 245.0, 10.0))
            .size(10.0)
            .color(palette.dim),
    );
    ui.add_space(4.0);
    ui.label(
        RichText::new(format!(
            "{}  ·  {} files  ·  {} folders",
            human_size(data.focus_size),
            human_count(data.focus_files),
            human_count(data.focus_dirs)
        ))
        .size(11.0)
        .color(palette.dim),
    );
    if data.focus_streams > 0 {
        ui.label(
            RichText::new(format!(
                "{} ADS streams · {}",
                data.focus_streams,
                human_size(data.focus_stream_bytes)
            ))
            .size(10.5)
            .color(palette.dim),
        );
    }
    if data.focus_tags != 0 {
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            for (index, (label, color)) in data.tag_list.iter().enumerate() {
                if data.focus_tags & (1 << index) == 0 {
                    continue;
                }
                ui.label(
                    RichText::new(format!("● {label}"))
                        .size(10.5)
                        .color(packed(*color)),
                );
            }
        });
    }

    let mut action = None;
    ui.add_space(5.0);
    ui.horizontal(|ui| {
        if ui
            .small_button("Reveal")
            .on_hover_text("Select this item in the system file manager")
            .clicked()
        {
            action = Some(true);
        }
        if ui
            .small_button("Open folder")
            .on_hover_text("Open the containing folder")
            .clicked()
        {
            action = Some(false);
        }
    });
    action
}
