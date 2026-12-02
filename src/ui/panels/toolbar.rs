use std::path::PathBuf;

use eframe::egui::{self, RichText};

use crate::app::{App, ViewLayout};
use crate::ui::dialogs::{ExportDialog, ExportKind};

use super::toolbar_actions;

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
                let brand = ui
                    .add(
                        egui::Label::new(
                            RichText::new(tessera::APP_NAME)
                                .size(19.0)
                                .strong()
                                .color(palette.accent),
                        )
                        .sense(egui::Sense::click()),
                    )
                    .on_hover_text(app.lang.t(
                        "Double-click to scan the next disk volume",
                        "双击扫描下一个磁盘卷",
                    ));
                if brand.double_clicked() {
                    app.cycle_volume();
                }
                ui.add_space(4.0);
                toolbar_actions::volume_switch(app, ui);
                ui.add_space(6.0);

                let scanning = app.scanner.is_some();
                let compact = ui.available_width() < 720.0;
                let buttons_width = if scanning { 590.0 } else { 545.0 };
                let input_width = (ui.available_width() - buttons_width).clamp(112.0, 700.0);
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
                if !compact {
                    ui.label(
                        RichText::new(app.lang.t("Views", "视图"))
                            .size(11.0)
                            .color(palette.dim),
                    );
                }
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
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    toolbar_actions::settings_button(app, ui);
                    toolbar_actions::help_icon(app, ui);
                });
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
