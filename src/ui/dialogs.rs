//! Modal-ish windows: folder picker and report export.

use std::path::{Path, PathBuf};

use eframe::egui::{self, RichText};

use spacehound::tags::COLORS;

use crate::app::App;
use crate::ui::text::fit;
use crate::ui::treemap_view::packed;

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
                egui::TextEdit::singleline(&mut dialog.path).margin(egui::Margin::symmetric(6, 4)),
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

pub struct TagDialog {
    pub label: String,
    pub rule: String,
    pub color: u32,
    pub error: Option<String>,
}

impl TagDialog {
    pub fn new() -> Self {
        Self {
            label: String::new(),
            rule: String::new(),
            color: COLORS[0],
            error: None,
        }
    }
}

impl Default for TagDialog {
    fn default() -> Self {
        Self::new()
    }
}

pub fn tag_editor(app: &mut App, ctx: &egui::Context) {
    let Some(mut dialog) = app.tag_dialog.take() else {
        return;
    };
    let palette = app.palette;
    let mut open = true;
    let mut confirmed = false;
    let mut cancelled = false;

    egui::Window::new("Add color tag")
        .open(&mut open)
        .resizable(false)
        .collapsible(false)
        .default_width(420.0)
        .show(ctx, |ui| {
            ui.label(
                RichText::new(
                    "Files matching the rule take this color; folders get a strip when tagged content lives inside.",
                )
                .size(11.0)
                .color(palette.dim),
            );
            ui.add_space(6.0);
            ui.label(RichText::new("Name").size(11.5));
            ui.add_sized(
                [ui.available_width(), 24.0],
                egui::TextEdit::singleline(&mut dialog.label)
                    .hint_text("Caches")
                    .margin(egui::Margin::symmetric(6, 4)),
            );
            ui.label(RichText::new("Rule").size(11.5));
            let response = ui.add_sized(
                [ui.available_width(), 24.0],
                egui::TextEdit::singleline(&mut dialog.rule)
                    .hint_text("name:cache  ·  type:video  ·  >500mb  ·  *.log")
                    .margin(egui::Margin::symmetric(6, 4)),
            );
            if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                confirmed = true;
            }
            ui.label(
                RichText::new("Same syntax as the filter box; rules are ANDed.")
                    .size(10.0)
                    .color(palette.dim),
            );
            ui.add_space(6.0);
            ui.label(RichText::new("Color").size(11.5));
            ui.horizontal(|ui| {
                for color in COLORS {
                    let (rect, swatch) =
                        ui.allocate_exact_size(egui::vec2(26.0, 20.0), egui::Sense::click());
                    ui.painter().rect_filled(rect, 3.0, packed(color));
                    if dialog.color == color {
                        ui.painter().rect_stroke(
                            rect,
                            3.0,
                            egui::Stroke::new(1.5, palette.text),
                            egui::StrokeKind::Inside,
                        );
                    }
                    if swatch.clicked() {
                        dialog.color = color;
                    }
                }
            });
            if let Some(error) = &dialog.error {
                ui.add_space(4.0);
                ui.label(RichText::new(error).size(11.0).color(palette.error));
            }
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if ui.button(RichText::new("Add tag").strong()).clicked() {
                    confirmed = true;
                }
                if ui.button("Cancel").clicked() {
                    cancelled = true;
                }
            });
        });

    if confirmed {
        match app.add_tag(&dialog) {
            Ok(()) => {
                app.tag_dialog = None;
                app.set_status("Tag added — matching files now carry its color.");
            }
            Err(error) => {
                dialog.error = Some(error);
                app.tag_dialog = Some(dialog);
            }
        }
    } else if open && !cancelled {
        app.tag_dialog = Some(dialog);
    } else {
        app.tag_dialog = None;
    }
}

pub struct PickerEntry {
    pub name: String,
    pub path: PathBuf,
}

pub struct Picker {
    pub cwd: PathBuf,
    pub input: String,
    pub entries: Vec<PickerEntry>,
    pub error: Option<String>,
}

impl Picker {
    pub fn new(start: &Path) -> Self {
        let start = if start.is_dir() {
            start.to_path_buf()
        } else if start.is_file() {
            start
                .parent()
                .map(Path::to_path_buf)
                .unwrap_or_else(crate::app::home_dir)
        } else {
            crate::app::home_dir()
        };
        let mut picker = Self {
            cwd: start,
            input: String::new(),
            entries: Vec::new(),
            error: None,
        };
        picker.refresh();
        picker
    }

    pub fn refresh(&mut self) {
        self.entries.clear();
        self.error = None;
        self.input = self.cwd.display().to_string();
        let read = match std::fs::read_dir(&self.cwd) {
            Ok(read) => read,
            Err(err) => {
                self.error = Some(format!("Cannot read {}: {err}", self.cwd.display()));
                return;
            }
        };
        let mut entries = Vec::new();
        for entry in read.flatten().take(2500) {
            let path = entry.path();
            let is_dir = entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false);
            if !is_dir {
                continue;
            }
            entries.push(PickerEntry {
                name: entry.file_name().to_string_lossy().into_owned(),
                path,
            });
        }
        entries.sort_by_key(|a| a.name.to_lowercase());
        self.entries = entries;
    }

    pub fn go(&mut self, path: PathBuf) {
        if path.is_dir() {
            self.cwd = path;
            self.refresh();
        } else {
            self.error = Some(format!("Not a folder: {}", path.display()));
        }
    }

    pub fn up(&mut self) {
        if let Some(parent) = self.cwd.parent() {
            let parent = parent.to_path_buf();
            self.go(parent);
        }
    }
}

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
