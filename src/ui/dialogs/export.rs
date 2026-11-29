use std::path::PathBuf;

use eframe::egui::{self, RichText};

use crate::app::App;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportKind {
    Json,
    Csv,
    Html,
}

impl ExportKind {
    pub fn label(self) -> &'static str {
        match self {
            ExportKind::Json => "JSON",
            ExportKind::Csv => "CSV",
            ExportKind::Html => "HTML",
        }
    }

    pub fn extension(self) -> &'static str {
        match self {
            ExportKind::Json => "json",
            ExportKind::Csv => "csv",
            ExportKind::Html => "html",
        }
    }
}

pub struct ExportDialog {
    pub kind: ExportKind,
    pub path: String,
    pub error: Option<String>,
}

impl ExportDialog {
    pub fn new(kind: ExportKind) -> Self {
        let folder = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let file = format!(
            "spacehound-report-{}.{}",
            spacehound::format::unix_now(),
            kind.extension()
        );
        Self {
            kind,
            path: folder.join(file).display().to_string(),
            error: None,
        }
    }
}

pub fn export(app: &mut App, ctx: &egui::Context) {
    let Some(mut dialog) = app.export.take() else {
        return;
    };
    let palette = app.palette;
    let mut open = true;
    let mut confirmed: Option<PathBuf> = None;
    let mut cancelled = false;

    egui::Window::new(format!("Export {} report", dialog.kind.label()))
        .open(&mut open)
        .resizable(false)
        .collapsible(false)
        .default_width(520.0)
        .show(ctx, |ui| {
            ui.label(
                RichText::new(match dialog.kind {
                    ExportKind::Json => {
                        "Full tree with names, byte sizes and folder structure (JSON)."
                    }
                    ExportKind::Csv => {
                        "One row per file, largest first: path, bytes, size, extension, category."
                    }
                    ExportKind::Html => {
                        "Self-contained page with an SVG treemap, legend and the largest files. Uses the active view's filter."
                    }
                })
                .size(11.5)
                .color(palette.dim),
            );
            ui.add_space(6.0);
            ui.label(RichText::new("Output file").size(11.5));
            let width = (ui.available_width() - 8.0).max(220.0);
            let response = ui.add_sized(
                [width, 24.0],
                egui::TextEdit::singleline(&mut dialog.path)
                    .id_salt("export-path-input")
                    .margin(egui::Margin::symmetric(6, 4)),
            );
            if response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter)) {
                confirmed = Some(PathBuf::from(dialog.path.trim()));
            }
            if let Some(error) = &dialog.error {
                ui.label(RichText::new(error).size(11.0).color(palette.error));
            }
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if ui.button(RichText::new("Export").strong()).clicked() {
                    confirmed = Some(PathBuf::from(dialog.path.trim()));
                }
                if ui.button("Cancel").clicked() {
                    cancelled = true;
                }
            });
        });

    if !open || cancelled {
        app.export = None;
        return;
    }
    if let Some(path) = confirmed {
        match app.export_to(dialog.kind, &path) {
            Ok(message) => {
                app.export = None;
                app.set_status(message);
            }
            Err(error) => {
                dialog.error = Some(error);
                app.export = Some(dialog);
            }
        }
    } else {
        app.export = Some(dialog);
    }
}
