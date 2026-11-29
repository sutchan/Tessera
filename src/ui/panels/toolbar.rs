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
                    RichText::new(spacehound::APP_NAME)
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
                        .hint_text("Folder or file to scan")
                        .margin(egui::Margin::symmetric(6, 4)),
                );
                let enter = response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));

                if enter || ui.button(RichText::new("Scan").strong()).clicked() {
                    submit_path(app);
                }
                if scanning
                    && ui
                        .button(RichText::new("Stop").color(palette.error))
                        .clicked()
                {
                    app.stop_scan();
                }
                if ui.button("Open…").clicked() {
                    app.open_picker();
                }
                #[cfg(windows)]
                ui.checkbox(&mut app.scan_streams, "ADS")
                    .on_hover_text("Count NTFS alternate data streams on the next scan (slower)");
                if ui.button("JSON").clicked() {
                    app.export = Some(ExportDialog::new(ExportKind::Json));
                }
                if ui.button("CSV").clicked() {
                    app.export = Some(ExportDialog::new(ExportKind::Csv));
                }
                if ui.button("HTML").clicked() {
                    app.export = Some(ExportDialog::new(ExportKind::Html));
                }
                ui.separator();
                ui.label(RichText::new("Views").size(11.0).color(palette.dim));
                for layout in ViewLayout::ALL {
                    let selected = app.layout == layout;
                    if ui
                        .selectable_label(selected, RichText::new(layout.label()).size(11.0))
                        .on_hover_text(layout.description())
                        .clicked()
                    {
                        app.set_layout(layout);
                    }
                }
                if ui.button("?").clicked() {
                    app.help_open = true;
                }
            });
        });
}

fn submit_path(app: &mut App) {
    let text = app.path_input.trim().to_string();
    if text.is_empty() {
        app.set_status("Type a folder or a file to scan first.");
        return;
    }
    app.request_scan(PathBuf::from(text));
}
