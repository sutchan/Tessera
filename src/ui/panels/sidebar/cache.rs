use eframe::egui::{self, RichText};

use tessera::format::human_size;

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
    ui.label(
        RichText::new(data.lang.t("Cached scans", "已缓存扫描"))
            .strong()
            .size(13.0),
    );
    for (index, path, size) in &data.cached {
        ui.horizontal(|ui| {
            if ui
                .push_id(("sidebar-cache-open", path), |ui| {
                    ui.small_button(data.lang.t("Open", "打开"))
                })
                .inner
                .on_hover_text(data.lang.t(
                    "Show this scan without touching the disk",
                    "直接显示这次扫描，不重新读取磁盘",
                ))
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
            .push_id("sidebar-restore-snapshot", |ui| {
                ui.small_button(data.lang.t("Restore last scan", "恢复上次扫描"))
            })
            .inner
            .on_hover_text(data.lang.t(
                "Load the snapshot saved by the last scan; it may be stale",
                "载入上次扫描保存的快照；数据可能已过时",
            ))
            .clicked()
    {
        actions.restore_snapshot = true;
    }
}
