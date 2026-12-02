use std::path::PathBuf;

use eframe::egui::{self, RichText};

use crate::app::{App, ViewLayout};
use crate::ui::dialogs::{ExportDialog, ExportKind};

pub fn toolbar(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    egui::Panel::top("toolbar")
        .exact_size(46.0)
        .frame(
            egui::Frame::NONE
                .fill(palette.panel)
                .inner_margin(egui::Margin {
                    left: 10,
                    right: 10,
                    top: 7,
                    bottom: 7,
                }),
        )
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(tessera::APP_NAME)
                        .size(19.0)
                        .strong()
                        .color(palette.accent),
                );
                ui.add_space(6.0);

                let scanning = app.scanner.is_some();
                let buttons_width = if scanning { 670.0 } else { 610.0 };
                let input_width = (ui.available_width() - buttons_width).clamp(130.0, 700.0);
                let response = ui.add_sized(
                    [input_width, 24.0],
                    egui::TextEdit::singleline(&mut app.path_input)
                        .id_salt("scan-path-input")
                        .hint_text(app.lang.t("Folder or file to scan", "要扫描的文件夹或文件"))
                        .margin(egui::Margin::symmetric(6, 4)),
                );
                let enter = response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));

                if enter
                    || ui
                        .push_id("toolbar-scan", |ui| {
                            ui.button(RichText::new(app.lang.t("Scan", "扫描")).strong())
                        })
                        .inner
                        .clicked()
                {
                    submit_path(app);
                }
                if scanning
                    && ui
                        .push_id("toolbar-stop", |ui| {
                            ui.button(
                                RichText::new(app.lang.t("Stop", "停止")).color(palette.error),
                            )
                        })
                        .inner
                        .clicked()
                {
                    app.stop_scan();
                }
                if ui
                    .push_id("toolbar-open", |ui| ui.button(app.lang.t("Open…", "打开…")))
                    .inner
                    .clicked()
                {
                    app.open_picker();
                }
                #[cfg(windows)]
                if ui
                    .push_id("toolbar-ads", |ui| {
                        ui.checkbox(&mut app.settings.streams, app.lang.t("ADS", "数据流"))
                    })
                    .inner
                    .on_hover_text(app.lang.t(
                        "Count NTFS alternate data streams on the next scan (slower)",
                        "下一次扫描时统计 NTFS 备用数据流（较慢）",
                    ))
                    .changed()
                {
                    app.save_settings();
                }
                if ui
                    .push_id("toolbar-export-json", |ui| ui.button("JSON"))
                    .inner
                    .clicked()
                {
                    app.export = Some(ExportDialog::new(ExportKind::Json));
                }
                if ui
                    .push_id("toolbar-export-csv", |ui| ui.button("CSV"))
                    .inner
                    .clicked()
                {
                    app.export = Some(ExportDialog::new(ExportKind::Csv));
                }
                if ui
                    .push_id("toolbar-export-html", |ui| ui.button("HTML"))
                    .inner
                    .clicked()
                {
                    app.export = Some(ExportDialog::new(ExportKind::Html));
                }
                ui.separator();
                ui.label(
                    RichText::new(app.lang.t("Views", "视图"))
                        .size(11.0)
                        .color(palette.dim),
                );
                for layout in ViewLayout::ALL {
                    let selected = app.layout == layout;
                    if ui
                        .push_id(("toolbar-view-layout", layout.count()), |ui| {
                            ui.selectable_label(selected, RichText::new(layout.label()).size(11.0))
                        })
                        .inner
                        .on_hover_text(layout.description(app.lang))
                        .clicked()
                    {
                        app.set_layout(layout);
                    }
                }
                if ui
                    .push_id("toolbar-help", |ui| ui.button("?"))
                    .inner
                    .on_hover_text(app.lang.t("Help and shortcuts", "帮助与快捷键"))
                    .clicked()
                {
                    app.help_open = true;
                }
            });
        });
}

fn submit_path(app: &mut App) {
    let text = app.path_input.trim().to_string();
    if text.is_empty() {
        app.set_status(app.lang.t(
            "Type a folder or a file to scan first.",
            "请先输入要扫描的文件夹或文件。",
        ));
        return;
    }
    app.request_scan(PathBuf::from(text));
}
