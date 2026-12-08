//! Export drop-down kept separate from the main toolbar row so each file
//! stays focused and under the 200-line module limit.

use eframe::egui::{self, RichText};

use crate::app::App;
use crate::ui::dialogs::{ExportDialog, ExportKind};

pub(super) fn export_menu(app: &mut App, ui: &mut egui::Ui) {
    let mut export = None;
    let has_tree = app.tree.is_some();
    ui.add_enabled_ui(has_tree, |ui| {
        let menu = ui
            .push_id("toolbar-export-menu", |ui| {
                ui.menu_button(
                    RichText::new(app.lang.t("Export ▼", "导出 ▼")).size(12.5),
                    |ui| {
                        ui.set_min_width(216.0);
                        for (kind, description) in [
                            (ExportKind::Json, app.lang.t("full tree data", "完整树数据")),
                            (ExportKind::Csv, app.lang.t("file list", "文件清单")),
                            (ExportKind::Html, app.lang.t("visual report", "可视化报告")),
                        ] {
                            let label = format!("{}  ·  {}", kind.label(), description);
                            let id = match kind {
                                ExportKind::Json => "toolbar-export-json",
                                ExportKind::Csv => "toolbar-export-csv",
                                ExportKind::Html => "toolbar-export-html",
                            };
                            if ui
                                .push_id(id, |ui| {
                                    ui.add_sized(
                                        [216.0, 24.0],
                                        egui::Button::new(RichText::new(label).size(12.0)),
                                    )
                                })
                                .inner
                                .clicked()
                            {
                                export = Some(kind);
                                ui.close();
                            }
                        }
                    },
                )
            })
            .inner;
        menu.response.on_hover_text(app.lang.t(
            "Export the current scan as JSON, CSV or HTML",
            "把当前扫描导出为 JSON、CSV 或 HTML",
        ));
    });
    if let Some(kind) = export {
        app.export = Some(ExportDialog::new(kind));
    }
}
