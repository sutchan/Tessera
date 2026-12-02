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
                if ui.available_width() >= 1040.0 {
                    let mark = crate::ui::brand::app_icon(ui, 20.0);
                    if mark
                        .on_hover_text(app.lang.t(
                            "Tessera — double-click to scan the next disk volume",
                            "Tessera — 双击扫描下一个磁盘卷",
                        ))
                        .double_clicked()
                    {
                        app.cycle_volume();
                    }
                    ui.add_space(5.0);
                }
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
                let buttons_width = 450.0;
                let input_width = (ui.available_width() - buttons_width).clamp(112.0, 720.0);
                let response = ui.add_sized(
                    [input_width, 24.0],
                    egui::TextEdit::singleline(&mut app.path_input)
                        .id_salt("scan-path-input")
                        .hint_text(app.lang.t("Folder or file to scan", "要扫描的文件夹或文件"))
                        .margin(egui::Margin::symmetric(6, 4)),
                );
                let enter = response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));

                let primary = if scanning {
                    ui.push_id("toolbar-stop", |ui| {
                        ui.add_sized(
                            [58.0, 24.0],
                            egui::Button::new(
                                RichText::new(app.lang.t("Stop", "停止")).color(palette.error),
                            )
                            .fill(palette.panel_alt)
                            .stroke(egui::Stroke::new(1.0, palette.error)),
                        )
                    })
                    .inner
                    .on_hover_text(app.lang.t("Stop the current scan", "停止当前扫描"))
                } else {
                    ui.push_id("toolbar-scan", |ui| {
                        ui.add_sized(
                            [58.0, 24.0],
                            egui::Button::new(
                                RichText::new(app.lang.t("Scan", "扫描"))
                                    .strong()
                                    .color(palette.text),
                            )
                            .fill(palette.accent_soft)
                            .stroke(egui::Stroke::new(1.0, palette.accent)),
                        )
                    })
                    .inner
                    .on_hover_text(app.lang.t("Scan the path on the left", "扫描左侧路径"))
                };
                if enter {
                    submit_path(app);
                } else if primary.clicked() {
                    if scanning {
                        app.stop_scan();
                    } else {
                        submit_path(app);
                    }
                }

                if ui
                    .push_id("toolbar-open", |ui| ui.button(app.lang.t("Open…", "打开…")))
                    .inner
                    .clicked()
                {
                    app.open_picker();
                }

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
                                        (
                                            ExportKind::Json,
                                            app.lang.t("full tree data", "完整树数据"),
                                        ),
                                        (ExportKind::Csv, app.lang.t("file list", "文件清单")),
                                        (
                                            ExportKind::Html,
                                            app.lang.t("visual report", "可视化报告"),
                                        ),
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
                                                    egui::Button::new(
                                                        RichText::new(label).size(12.0),
                                                    ),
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

                ui.separator();
                ui.scope(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    for layout in ViewLayout::ALL {
                        let selected = app.layout == layout;
                        if ui
                            .push_id(("toolbar-view-layout", layout.count()), |ui| {
                                ui.selectable_label(
                                    selected,
                                    RichText::new(layout.label()).size(11.0),
                                )
                            })
                            .inner
                            .on_hover_text(layout.description(app.lang))
                            .clicked()
                        {
                            app.set_layout(layout);
                        }
                    }
                });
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
