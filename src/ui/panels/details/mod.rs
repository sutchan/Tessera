//! Right-hand details panel: focused node, its children and global top files.

use eframe::egui::{self, Color32};

use crate::app::App;
use crate::ui::theme::Palette;
use crate::ui::treemap_view::packed;
use spacehound::model::NodeId;

mod children;
mod files;
mod header;
mod rows;

pub(super) struct DetailsData {
    pub lang: spacehound::i18n::Lang,
    pub palette: Palette,
    pub selected: Option<NodeId>,
    pub focus_name: String,
    pub focus_path: String,
    pub focus_size: u64,
    pub focus_files: u64,
    pub focus_dirs: u64,
    pub focus_streams: u32,
    pub focus_stream_bytes: u64,
    pub focus_tags: u16,
    pub tag_list: Vec<(String, u32)>,
    pub children: Vec<(NodeId, String, u64, Color32, bool)>,
    pub child_total: usize,
    pub top_files: Vec<(NodeId, String, u64, Color32)>,
}

pub fn details(app: &mut App, ui: &mut egui::Ui) {
    if app.tree.is_none() {
        return;
    }
    let palette = app.palette;
    let active = app.active;
    let focus = app.views[active].focus;
    let selected = app.views[active].selected;
    let filter_active = app.views[active].filter_active();
    let focus_tags = app.tag_hits.get(focus as usize).copied().unwrap_or(0);
    let tag_list: Vec<(String, u32)> = app
        .tags
        .tags
        .iter()
        .map(|tag| (tag.label.clone(), tag.color))
        .collect();

    let (
        focus_name,
        focus_path,
        focus_size,
        focus_files,
        focus_dirs,
        focus_streams,
        focus_stream_bytes,
        children,
        child_total,
    ) = {
        let tree = app.tree.as_ref().expect("checked above");
        let node = tree.node(focus);
        let filtered = &app.views[active].filtered;
        let focus_size = if filter_active {
            filtered.get(focus as usize).copied().unwrap_or(0)
        } else {
            node.size
        };
        let mut children: Vec<(NodeId, String, u64, Color32, bool)> = tree
            .children(focus)
            .iter()
            .filter_map(|id| {
                let child = tree.node(*id);
                let weight = if filter_active {
                    filtered.get(*id as usize).copied().unwrap_or(0)
                } else {
                    child.size
                };
                if weight == 0 {
                    return None;
                }
                let mask = app.tag_hits.get(*id as usize).copied().unwrap_or(0);
                let color = if mask != 0 {
                    let index = mask.trailing_zeros() as usize;
                    packed(tag_list.get(index).map(|t| t.1).unwrap_or(0))
                } else if child.is_dir() {
                    palette.dir_header
                } else {
                    palette.category(child.category)
                };
                Some((*id, child.name.clone(), weight, color, child.is_dir()))
            })
            .collect();
        children.sort_by(|a, b| b.2.cmp(&a.2).then_with(|| a.1.cmp(&b.1)));
        let child_total = children.len();
        children.truncate(200);
        (
            node.name.clone(),
            tree.path_string(focus),
            focus_size,
            node.files,
            node.dirs,
            node.streams,
            node.stream_bytes,
            children,
            child_total,
        )
    };

    let filtered = &app.views[active].filtered;
    let top_files: Vec<(NodeId, String, u64, Color32)> = app
        .top_files
        .iter()
        .filter_map(|id| {
            let node = app.tree.as_ref()?.node(*id);
            let weight = if filter_active {
                filtered.get(*id as usize).copied().unwrap_or(0)
            } else {
                node.size
            };
            if weight == 0 {
                return None;
            }
            let mask = app.tag_hits.get(*id as usize).copied().unwrap_or(0);
            let color = if mask != 0 {
                packed(tag_list.get(mask.trailing_zeros() as usize)?.1)
            } else {
                palette.category(node.category)
            };
            Some((*id, node.name.clone(), weight, color))
        })
        .collect();

    let data = DetailsData {
        lang: app.lang,
        palette,
        selected,
        focus_name,
        focus_path,
        focus_size,
        focus_files,
        focus_dirs,
        focus_streams,
        focus_stream_bytes,
        focus_tags,
        tag_list,
        children,
        child_total,
        top_files,
    };

    let mut header_action = None;
    let mut child_action = None;
    let mut file_action = None;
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
                    header_action = header::show(ui, &data);
                    ui.add_space(6.0);
                    ui.separator();
                    child_action = children::show(ui, &data);
                    file_action = files::show(ui, &data);
                });
        });

    if let Some(reveal) = header_action {
        app.file_manager(focus, reveal);
    }
    if let Some((id, zoom)) = child_action {
        if zoom {
            app.reveal(id);
        } else {
            app.views[app.active].selected = Some(id);
            if let Some(tree) = &app.tree {
                if tree.node(id).is_dir() {
                    app.focus_node(id);
                }
            }
        }
    }
    if let Some(id) = file_action {
        app.reveal(id);
    }
}
