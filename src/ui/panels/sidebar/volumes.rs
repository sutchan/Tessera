use eframe::egui::{self, RichText};

use tessera::format::human_size;

use super::{SidebarActions, SidebarData};

pub(super) fn show(ui: &mut egui::Ui, data: &SidebarData, actions: &mut SidebarActions) {
    let palette = data.palette;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(data.lang.t("Volumes", "磁盘卷"))
                .strong()
                .size(13.0),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .push_id("sidebar-volumes-refresh", |ui| {
                    ui.small_button(data.lang.t("Refresh", "刷新"))
                })
                .inner
                .clicked()
            {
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
                if disk.removable {
                    data.lang.t("  (removable)", "（可移动）")
                } else {
                    ""
                }
            );
            if ui
                .push_id(("sidebar-volume", &disk.mount), |ui| {
                    ui.add(egui::Button::new(RichText::new(name).strong().size(12.0)).frame(false))
                })
                .inner
                .on_hover_text(format!(
                    "{} {} · {}",
                    data.lang.t("Scan", "扫描"),
                    disk.mount.display(),
                    disk.kind
                ))
                .clicked()
            {
                actions.scan_request = Some(disk.mount.clone());
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    RichText::new(format!(
                        "{} {}",
                        human_size(disk.free),
                        data.lang.t("free", "可用")
                    ))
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
        if ui
            .push_id("sidebar-home-folder", |ui| {
                ui.button(data.lang.t("Home folder", "主目录"))
            })
            .inner
            .clicked()
        {
            actions.scan_request = Some(crate::app::home_dir());
        }
    });
    ui.add_space(8.0);
    ui.separator();
    ui.add_space(4.0);
}
