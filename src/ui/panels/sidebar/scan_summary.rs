use eframe::egui::{self, RichText, Sense};

use spacehound::format::{human_count, human_duration, human_size, percent};
use spacehound::model::Category;

use crate::ui::text::fit;

use super::SidebarData;

pub(super) fn show(ui: &mut egui::Ui, data: &SidebarData) {
    let palette = data.palette;
    let Some(info) = data.summary.as_ref() else {
        ui.label(
            RichText::new(
                "No scan yet. Pick a volume above, drop a folder on the window, or use Open…",
            )
            .size(11.0)
            .color(palette.dim),
        );
        return;
    };
    ui.label(RichText::new("Current scan").strong().size(13.0));
    ui.label(
        RichText::new(fit(&info.root, 230.0, 10.5))
            .size(10.5)
            .color(palette.dim),
    );
    ui.add_space(3.0);
    ui.label(
        RichText::new(human_size(info.size))
            .size(22.0)
            .strong()
            .color(palette.text),
    );
    ui.label(
        RichText::new(format!(
            "{} files in {} folders · {}",
            human_count(info.files),
            human_count(info.dirs),
            human_duration(info.elapsed_ms)
        ))
        .size(11.0)
        .color(palette.dim),
    );
    if info.cancelled {
        ui.label(
            RichText::new("partial scan")
                .size(10.5)
                .color(palette.error),
        );
    }
    if info.errors > 0 || info.links > 0 {
        ui.label(
            RichText::new(format!(
                "{} unreadable · {} symlinks skipped",
                info.errors, info.links
            ))
            .size(10.5)
            .color(palette.dim),
        );
    }
    if info.ads > 0 {
        ui.label(
            RichText::new(format!(
                "{} ADS streams · {}",
                info.ads,
                human_size(info.ads_bytes)
            ))
            .size(10.5)
            .color(palette.dim),
        );
    }

    ui.add_space(8.0);
    ui.label(RichText::new("File types").strong().size(13.0));
    let total = info.size.max(1);
    for (index, category) in Category::ALL.iter().enumerate() {
        let bytes = info.totals[index];
        if bytes == 0 {
            continue;
        }
        ui.horizontal(|ui| {
            let (swatch, _) = ui.allocate_exact_size(egui::vec2(10.0, 10.0), Sense::hover());
            ui.painter()
                .rect_filled(swatch, 2.0, palette.category(*category));
            ui.label(RichText::new(category.label()).size(11.0));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    RichText::new(format!("{}  {}", human_size(bytes), percent(bytes, total)))
                        .size(10.0)
                        .color(palette.dim),
                );
            });
        });
    }
}
