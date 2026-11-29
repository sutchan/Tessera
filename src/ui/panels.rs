//! Toolbar, breadcrumb/filter bars, the volumes sidebar and the details panel.

use std::path::PathBuf;

use eframe::egui::{self, Align2, Color32, FontId, RichText, Sense, Stroke, StrokeKind};

use spacehound::format::{human_count, human_duration, human_size, percent};
use spacehound::model::{Category, NodeId};

use crate::app::App;
use crate::ui::dialogs::{ExportDialog, ExportKind};
use crate::ui::text::{fit, shorten};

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
                let buttons_width = if scanning { 430.0 } else { 360.0 };
                let input_width = (ui.available_width() - buttons_width).clamp(150.0, 760.0);
                let response = ui.add_sized(
                    [input_width, 24.0],
                    egui::TextEdit::singleline(&mut app.path_input)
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
                if ui.button("JSON").clicked() {
                    app.export = Some(ExportDialog::new(ExportKind::Json));
                }
                if ui.button("CSV").clicked() {
                    app.export = Some(ExportDialog::new(ExportKind::Csv));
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

pub fn breadcrumbs(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let mut chain: Vec<(NodeId, String, bool)> = Vec::new();
    if let Some(tree) = &app.tree {
        let mut ancestors = tree.ancestors(app.focus);
        ancestors.push(app.focus);
        for id in ancestors {
            let label = if id == tree.root {
                shorten(&tree.root_path.display().to_string(), 16)
            } else {
                shorten(&tree.node(id).name, 22)
            };
            chain.push((id, label, id == app.focus));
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
    });
    if let Some(id) = clicked {
        app.focus_node(id);
    }
}

pub fn filter_bar(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    ui.horizontal(|ui| {
        ui.label(RichText::new("Filter").size(11.0).color(palette.dim));
        let width = (ui.available_width() - 250.0).clamp(180.0, 520.0);
        let response = ui.add_sized(
            [width, 22.0],
            egui::TextEdit::singleline(&mut app.filter_text)
                .hint_text(">10mb   *.mp4   type:video   name:cache")
                .margin(egui::Margin::symmetric(6, 3)),
        );
        if response.changed() {
            app.apply_filter();
        }
        if ui.small_button("Clear").clicked() {
            app.clear_filter();
        }
        ui.separator();
        ui.label(RichText::new("Depth").size(11.0).color(palette.dim));
        if ui.small_button("-").on_hover_text("Shallower").clicked() {
            app.depth_limit = app.depth_limit.saturating_sub(1).max(1);
        }
        ui.label(
            RichText::new(app.depth_limit.to_string())
                .size(11.5)
                .strong(),
        );
        if ui.small_button("+").on_hover_text("Deeper").clicked() {
            app.depth_limit = (app.depth_limit + 1).min(9);
        }
        if !app.filter.is_empty() {
            ui.separator();
            ui.label(
                RichText::new(format!("showing {}", app.filter.describe()))
                    .size(11.0)
                    .color(palette.accent),
            );
        }
    });
}

pub fn sidebar(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let disks = app.disks.clone();
    let summary = app.tree.as_ref().map(|tree| {
        (
            tree.root_path.clone(),
            tree.total_size(),
            tree.total_files(),
            tree.total_dirs(),
            tree.elapsed_ms,
            tree.permission_errors,
            tree.skipped_links,
            tree.cancelled,
            tree.category_totals(),
        )
    });

    egui::Panel::left("volumes")
        .resizable(true)
        .default_size(252.0)
        .min_size(210.0)
        .max_size(380.0)
        .frame(
            egui::Frame::NONE.fill(palette.panel).inner_margin(egui::Margin {
                left: 10,
                right: 8,
                top: 4,
                bottom: 6,
            }),
        )
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false; 2])
                .show(ui, |ui| {
                    let mut refresh = false;
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Volumes").strong().size(13.0));
                        ui.with_layout(
                            egui::Layout::right_to_left(egui::Align::Center),
                            |ui| {
                                if ui.small_button("Refresh").clicked() {
                                    refresh = true;
                                }
                            },
                        );
                    });
                    ui.add_space(2.0);

                    let mut scan_request: Option<PathBuf> = None;
                    for disk in &disks {
                        ui.horizontal(|ui| {
                            let name = format!(
                                "{}{}",
                                disk.label,
                                if disk.removable { "  (removable)" } else { "" }
                            );
                            if ui
                                .add(egui::Button::new(RichText::new(name).strong().size(12.0)).frame(false))
                                .on_hover_text(format!("Scan {} · {}", disk.mount.display(), disk.kind))
                                .clicked()
                            {
                                scan_request = Some(disk.mount.clone());
                            }
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        RichText::new(format!("{} free", human_size(disk.free)))
                                            .size(10.0)
                                            .color(palette.dim),
                                    );
                                },
                            );
                        });
                        ui.add(
                            egui::ProgressBar::new(disk.used_fraction())
                                .desired_width(ui.available_width())
                                .fill(palette.accent)
                                .text(
                                    RichText::new(format!(
                                        "{} / {}",
                                        human_size(disk.used()),
                                        human_size(disk.total)
                                    ))
                                    .size(9.5),
                                ),
                        );
                        ui.add_space(3.0);
                    }
                    if refresh {
                        app.disks = crate::app::DiskInfo::list();
                    }

                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        if ui.button("Home folder").clicked() {
                            scan_request = Some(crate::app::home_dir());
                        }
                    });

                    ui.add_space(8.0);
                    ui.separator();
                    ui.add_space(4.0);

                    if let Some(info) = summary {
                        let (root, size, files, dirs, elapsed, errors, links, cancelled, totals) = info;
                        ui.label(RichText::new("Current scan").strong().size(13.0));
                        ui.label(
                            RichText::new(fit(&root.display().to_string(), 230.0, 10.5))
                                .size(10.5)
                                .color(palette.dim),
                        );
                        ui.add_space(3.0);
                        ui.label(RichText::new(human_size(size)).size(22.0).strong().color(palette.text));
                        ui.label(
                            RichText::new(format!(
                                "{} files in {} folders · {}",
                                human_count(files),
                                human_count(dirs),
                                human_duration(elapsed)
                            ))
                            .size(11.0)
                            .color(palette.dim),
                        );
                        if cancelled {
                            ui.label(
                                RichText::new("partial scan")
                                    .size(10.5)
                                    .color(palette.error),
                            );
                        }
                        if errors > 0 || links > 0 {
                            ui.label(
                                RichText::new(format!(
                                    "{} unreadable · {} symlinks skipped",
                                    errors, links
                                ))
                                .size(10.5)
                                .color(palette.dim),
                            );
                        }

                        ui.add_space(8.0);
                        ui.label(RichText::new("File types").strong().size(13.0));
                        let total = size.max(1);
                        for (index, category) in Category::ALL.iter().enumerate() {
                            let bytes = totals[index];
                            if bytes == 0 {
                                continue;
                            }
                            ui.horizontal(|ui| {
                                let (swatch, _) = ui.allocate_exact_size(
                                    egui::vec2(10.0, 10.0),
                                    Sense::hover(),
                                );
                                ui.painter().rect_filled(swatch, 2.0, palette.category(*category));
                                ui.label(RichText::new(category.label()).size(11.0));
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        ui.label(
                                            RichText::new(format!(
                                                "{}  {}",
                                                human_size(bytes),
                                                percent(bytes, total)
                                            ))
                                            .size(10.0)
                                            .color(palette.dim),
                                        );
                                    },
                                );
                            });
                        }
                    } else {
                        ui.label(
                            RichText::new("No scan yet. Pick a volume above, drop a folder on the window, or use Open…")
                                .size(11.0)
                                .color(palette.dim),
                        );
                    }

                    if let Some(path) = scan_request {
                        app.request_scan(path);
                    }
                });
        });
}

pub fn details(app: &mut App, ui: &mut egui::Ui) {
    if app.tree.is_none() {
        return;
    }
    let palette = app.palette;
    let filter_active = !app.filter.is_empty();

    let (focus_name, focus_path, focus_size, focus_files, focus_dirs, children) = {
        let tree = app.tree.as_ref().expect("checked above");
        let node = tree.node(app.focus);
        let mut children: Vec<(NodeId, String, u64, Color32, bool, u64)> = tree
            .children(app.focus)
            .iter()
            .filter_map(|id| {
                let child = tree.node(*id);
                let weight = if filter_active {
                    app.filtered.get(*id as usize).copied().unwrap_or(0)
                } else {
                    child.size
                };
                if weight == 0 {
                    return None;
                }
                let color = if child.is_dir() {
                    palette.dir_header
                } else {
                    palette.category(child.category)
                };
                Some((
                    *id,
                    child.name.clone(),
                    child.size,
                    color,
                    child.is_dir(),
                    weight,
                ))
            })
            .collect();
        children.sort_by(|a, b| b.5.cmp(&a.5).then_with(|| a.1.cmp(&b.1)));
        children.truncate(200);
        (
            node.name.clone(),
            tree.path_string(app.focus),
            node.size,
            node.files,
            node.dirs,
            children,
        )
    };

    let top_files: Vec<(NodeId, String, u64, Color32)> = app
        .top_files
        .iter()
        .filter_map(|id| {
            let node = app.tree.as_ref()?.node(*id);
            Some((
                *id,
                node.name.clone(),
                node.size,
                palette.category(node.category),
            ))
        })
        .collect();

    egui::Panel::right("details")
        .resizable(true)
        .default_size(272.0)
        .min_size(228.0)
        .max_size(420.0)
        .frame(
            egui::Frame::NONE
                .fill(palette.panel)
                .inner_margin(egui::Margin {
                    left: 10,
                    right: 10,
                    top: 4,
                    bottom: 6,
                }),
        )
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false; 2])
                .show(ui, |ui| {
                    ui.label(
                        RichText::new(shorten(&focus_name, 34))
                            .strong()
                            .size(15.0)
                            .color(palette.text),
                    );
                    ui.label(
                        RichText::new(fit(&focus_path, 245.0, 10.0))
                            .size(10.0)
                            .color(palette.dim),
                    );
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(format!(
                            "{}  ·  {} files  ·  {} folders",
                            human_size(focus_size),
                            human_count(focus_files),
                            human_count(focus_dirs)
                        ))
                        .size(11.0)
                        .color(palette.dim),
                    );
                    ui.add_space(6.0);
                    ui.separator();

                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Contents").strong().size(12.5));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                RichText::new(format!("{}", children.len()))
                                    .size(10.5)
                                    .color(palette.dim),
                            );
                        });
                    });
                    ui.add_space(2.0);

                    let mut action: Option<(NodeId, bool)> = None;
                    for (id, name, size, color, _is_dir, weight) in &children {
                        let response = row(
                            ui,
                            *id,
                            name,
                            human_size(*size),
                            Some(percent(*size, focus_size)),
                            *color,
                            app.selected == Some(*id),
                            palette.text,
                            palette.dim,
                            palette,
                        );
                        if response.double_clicked() {
                            action = Some((*id, true));
                        } else if response.clicked() {
                            action = Some((*id, false));
                        }
                        if filter_active && *weight != *size {
                            // Filter keeps a subset; show that next to the real size.
                            let _ = weight;
                        }
                    }
                    if children.is_empty() {
                        ui.label(
                            RichText::new("Empty, or everything is filtered out.")
                                .size(11.0)
                                .color(palette.dim),
                        );
                    }

                    if let Some((id, zoom)) = action {
                        if zoom {
                            app.reveal(id);
                        } else {
                            app.selected = Some(id);
                            if let Some(tree) = &app.tree {
                                if tree.node(id).is_dir() {
                                    app.focus_node(id);
                                }
                            }
                        }
                    }

                    if !top_files.is_empty() {
                        ui.add_space(8.0);
                        ui.separator();
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Largest files").strong().size(12.5));
                        });
                        ui.add_space(2.0);
                        for (id, name, size, color) in &top_files {
                            if row(
                                ui,
                                *id,
                                name,
                                human_size(*size),
                                None,
                                *color,
                                app.selected == Some(*id),
                                palette.text,
                                palette.dim,
                                palette,
                            )
                            .clicked()
                            {
                                app.reveal(*id);
                            }
                        }
                    }
                });
        });
}

#[allow(clippy::too_many_arguments)]
fn row(
    ui: &mut egui::Ui,
    _id: NodeId,
    name: &str,
    size: String,
    percent_text: Option<String>,
    swatch: Color32,
    selected: bool,
    text_color: Color32,
    dim_color: Color32,
    palette: crate::ui::theme::Palette,
) -> egui::Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 21.0), Sense::click());
    if response.hovered() {
        ui.painter().rect_filled(rect, 3.0, palette.panel_alt);
    } else if selected {
        ui.painter().rect_filled(rect, 3.0, palette.accent_soft);
    }
    if selected {
        ui.painter().rect_stroke(
            rect,
            3.0,
            Stroke::new(1.0, palette.accent),
            StrokeKind::Inside,
        );
    }

    let swatch_rect =
        egui::Rect::from_min_size(rect.min + egui::vec2(4.0, 6.0), egui::vec2(8.0, 9.0));
    ui.painter().rect_filled(swatch_rect, 2.0, swatch);

    let right_width = 92.0;
    let name_width = (width - right_width - 22.0).max(20.0);
    ui.painter().text(
        rect.min + egui::vec2(16.0, 5.0),
        Align2::LEFT_TOP,
        fit(name, name_width, 11.0),
        FontId::proportional(11.0),
        text_color,
    );

    let mut right = size;
    if let Some(extra) = percent_text {
        right.push_str("  ");
        right.push_str(&extra);
    }
    ui.painter().text(
        rect.right_center() - egui::vec2(6.0, 0.0),
        Align2::RIGHT_CENTER,
        right,
        FontId::proportional(10.0),
        dim_color,
    );

    response.on_hover_text(id_hint(name))
}

fn id_hint(name: &str) -> String {
    format!("{}\nDouble-click to open", name)
}
