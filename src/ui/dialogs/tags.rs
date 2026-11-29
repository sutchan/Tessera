use eframe::egui::{self, RichText};

use spacehound::tags::COLORS;

use crate::app::App;
use crate::ui::treemap_view::packed;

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
                egui::TextEdit::singleline(&mut dialog.label).id_salt("tag-label-input")
                    .hint_text("Caches")
                    .margin(egui::Margin::symmetric(6, 4)),
            );
            ui.label(RichText::new("Rule").size(11.5));
            let response = ui.add_sized(
                [ui.available_width(), 24.0],
                egui::TextEdit::singleline(&mut dialog.rule).id_salt("tag-rule-input")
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
