use eframe::egui::{self, RichText};

use spacehound::format::human_size;

use super::{SidebarActions, SidebarData};

pub(super) fn show(ui: &mut egui::Ui, data: &SidebarData, actions: &mut SidebarActions) {
    let palette = data.palette;
    ui.horizontal(|ui| {
        ui.label(RichText::new("Volumes").strong().size(13.0));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.small_button("Refresh").clicked() {
                actions.refresh = true;
            }
        });
    });
    ui.add_space(2.0);

    for disk in &data.disks {
        ui.horizontal(|ui| {
            let name = format!(
                "{}{}",
                disk.label,
                if disk.removable { "  (removable)" } else { "" }
            );
            if ui
                .add(egui::Button::new(RichText::new(name).strong().size(12.0)).frame(false))
                .on_hover_text(format!("Scan {} · {}", disk.mount.display(), disk.kind))
                .clicked()
            {
                actions.scan_request = Some(disk.mount.clone());
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    RichText::new(format!("{} free", human_size(disk.free)))
                        .size(10.0)
                        .color(palette.dim),
                );
            });
        });
        ui.add(
            egui::ProgressBar::new(disk.used_fraction())
                .desired_width(ui.available_width())
                .fill(palette.accent)
                .text(
                    RichText::new(format!(
                        "{} / {}",
                        human_size(disk.used()),
                        human_size(disk.total)
                    ))
                    .size(9.5),
                ),
        );
        ui.add_space(3.0);
    }

    ui.add_space(4.0);
    ui.horizontal(|ui| {
        if ui.button("Home folder").clicked() {
            actions.scan_request = Some(crate::app::home_dir());
        }
    });
    ui.add_space(8.0);
    ui.separator();
    ui.add_space(4.0);
}
