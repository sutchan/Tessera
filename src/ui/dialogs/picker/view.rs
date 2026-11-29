use std::path::PathBuf;

use eframe::egui::{self, RichText};

use crate::app::App;
use crate::ui::text::fit;

use super::model::MAX_PICKER_DIRS;

pub fn picker(app: &mut App, ctx: &egui::Context) {
    if !app.picker_open {
        return;
    }
    let palette = app.palette;
    let disks = app.disks.clone();
    let mut open = true;
    let mut close_requested = false;
    let mut chosen: Option<PathBuf> = None;
    let mut navigate: Option<PathBuf> = None;
    let mut scan_current = false;

    egui::Window::new("Choose a folder")
        .open(&mut open)
        .resizable(true)
        .collapsible(false)
        .default_size([640.0, 540.0])
        .show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Volumes").size(11.0).color(palette.dim));
                for disk in &disks {
                    if ui
                        .small_button(&disk.label)
                        .on_hover_text(format!(
                            "{} free of {}",
                            spacehound::format::human_size(disk.free),
                            spacehound::format::human_size(disk.total)
                        ))
                        .clicked()
                    {
                        navigate = Some(disk.mount.clone());
                    }
                }
            });
            ui.separator();

            ui.horizontal(|ui| {
                if ui.small_button("Up").clicked() {
                    app.picker.up();
                }
                let response = ui.add_sized(
                    [(ui.available_width() - 70.0).max(160.0), 24.0],
                    egui::TextEdit::singleline(&mut app.picker.input)
                        .id_salt("picker-path-input")
                        .margin(egui::Margin::symmetric(6, 4)),
                );
                if response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter)) {
                    navigate = Some(PathBuf::from(app.picker.input.trim()));
                }
                if ui.button("Go").clicked() {
                    navigate = Some(PathBuf::from(app.picker.input.trim()));
                }
            });

            if let Some(error) = &app.picker.error {
                ui.label(RichText::new(error).size(11.0).color(palette.error));
            }

            ui.add_space(4.0);
            egui::Frame::NONE
                .fill(palette.canvas)
                .corner_radius(4)
                .inner_margin(4.0)
                .show(ui, |ui| {
                    egui::ScrollArea::vertical()
                        .auto_shrink([false; 2])
                        .max_height((ui.available_height() - 52.0).max(120.0))
                        .show(ui, |ui| {
                            if app.picker.entries.is_empty() {
                                ui.label(
                                    RichText::new("No sub-folders here.")
                                        .size(11.0)
                                        .color(palette.dim),
                                );
                            }
                            let mut clicked_entry: Option<PathBuf> = None;
                            for entry in &app.picker.entries {
                                let label = format!(
                                    "  {}",
                                    fit(&entry.name, ui.available_width() - 20.0, 11.5)
                                );
                                if ui.selectable_label(false, label).clicked() {
                                    clicked_entry = Some(entry.path.clone());
                                }
                            }
                            if app.picker.truncated {
                                ui.label(
                                    RichText::new(format!(
                                        "Showing the first {MAX_PICKER_DIRS} sub-folders."
                                    ))
                                    .size(10.0)
                                    .color(palette.dim),
                                );
                            }
                            if let Some(path) = clicked_entry {
                                app.picker.go(path);
                            }
                        });
                });

            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(fit(&app.picker.cwd.display().to_string(), 330.0, 10.5))
                        .size(10.5)
                        .color(palette.dim),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .button(RichText::new("Scan this folder").strong())
                        .clicked()
                    {
                        scan_current = true;
                    }
                    if ui.button("Cancel").clicked() {
                        close_requested = true;
                    }
                });
            });
        });

    if let Some(path) = navigate {
        app.picker.go(path);
    }
    if close_requested {
        open = false;
    }
    if scan_current {
        chosen = Some(app.picker.cwd.clone());
    }
    if let Some(path) = chosen {
        app.picker_open = false;
        app.request_scan(path);
        return;
    }
    app.picker_open = open;
}
