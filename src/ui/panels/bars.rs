use eframe::egui::{self, RichText};

use spacehound::model::NodeId;

use crate::app::App;
use crate::ui::text::shorten;

pub fn breadcrumbs(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let focus = app.view().focus;
    let mut chain: Vec<(NodeId, String, bool)> = Vec::new();
    if let Some(tree) = &app.tree {
        let mut ancestors = tree.ancestors(focus);
        ancestors.push(focus);
        for id in ancestors {
            let label = if id == tree.root {
                shorten(&tree.root_path.display().to_string(), 16)
            } else {
                shorten(&tree.node(id).name, 22)
            };
            chain.push((id, label, id == focus));
        }
    }

    let mut clicked: Option<NodeId> = None;
    ui.horizontal(|ui| {
        if ui
            .small_button("Back")
            .on_hover_text("Previous folder")
            .clicked()
        {
            app.go_back();
        }
        if ui
            .small_button("Up")
            .on_hover_text("Parent folder")
            .clicked()
        {
            app.go_up();
        }
        if ui
            .small_button("Rescan")
            .on_hover_text("Scan again (F5)")
            .clicked()
        {
            app.rescan();
        }
        if !chain.is_empty() {
            ui.separator();
        }
        for (index, (id, label, is_focus)) in chain.iter().enumerate() {
            if index > 0 {
                ui.label(RichText::new("›").color(palette.dim).size(11.0));
            }
            if ui
                .selectable_label(*is_focus, RichText::new(label).size(11.5))
                .clicked()
            {
                clicked = Some(*id);
            }
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(format!("view {} of {}", app.active + 1, app.layout.count()))
                    .size(10.5)
                    .color(palette.dim),
            );
        });
    });
    if let Some(id) = clicked {
        app.focus_node(id);
    }
}

pub fn filter_bar(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let active = app.active;
    let mut changed = false;
    let mut clear = false;
    let mut depth_delta: i8 = 0;

    {
        let view = &mut app.views[active];
        ui.horizontal(|ui| {
            ui.label(RichText::new("Filter").size(11.0).color(palette.dim));
            let width = (ui.available_width() - 250.0).clamp(180.0, 520.0);
            let response = ui.add_sized(
                [width, 22.0],
                egui::TextEdit::singleline(&mut view.filter_text)
                    .id_salt(("view-filter-input", active))
                    .hint_text(">10mb   *.mp4   type:video   name:cache")
                    .margin(egui::Margin::symmetric(6, 3)),
            );
            if response.changed() {
                changed = true;
            }
            if ui.small_button("Clear").clicked() {
                clear = true;
            }
            ui.separator();
            ui.label(RichText::new("Depth").size(11.0).color(palette.dim));
            if ui.small_button("-").on_hover_text("Shallower").clicked() {
                depth_delta -= 1;
            }
            ui.label(
                RichText::new(view.depth_limit.to_string())
                    .size(11.5)
                    .strong(),
            );
            if ui.small_button("+").on_hover_text("Deeper").clicked() {
                depth_delta += 1;
            }
            if !view.filter.is_empty() {
                ui.separator();
                ui.label(
                    RichText::new(format!("showing {}", view.filter.describe()))
                        .size(11.0)
                        .color(palette.accent),
                );
            }
        });
    }

    if clear {
        app.clear_filter();
    } else if changed {
        app.apply_filter();
    }
    if depth_delta != 0 {
        let view = &mut app.views[app.active];
        let next = (view.depth_limit as i16 + depth_delta as i16).clamp(1, 9) as u8;
        view.depth_limit = next;
    }
}
