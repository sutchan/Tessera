//! Multi-view treemap panes: layout, per-pane header, interaction and tooltip.

use eframe::egui::{self, Align2, Color32, FontId, Rect, Sense, Stroke, StrokeKind};

use spacehound::format::{human_count, human_size, percent};
use spacehound::model::{NodeId, Tree};
use spacehound::tags::TagSet;

use crate::app::{App, LayoutKey, View, ViewLayout};
use crate::ui::text::{fit, shorten};
use crate::ui::theme::Palette;
use crate::ui::treemap_view::{self, Input};

const HEADER: f32 = 21.0;
const GAP: f32 = 7.0;

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    let area = ui.available_rect_before_wrap();
    let rects = split(area, app.layout);
    for (index, rect) in rects.into_iter().enumerate() {
        if index >= app.views.len() {
            break;
        }
        pane(app, ui, rect, index);
    }
}

fn split(area: Rect, layout: ViewLayout) -> Vec<Rect> {
    let gap = GAP;
    match layout {
        ViewLayout::One => vec![area],
        ViewLayout::Two => {
            let width = ((area.width() - gap) / 2.0).max(40.0);
            vec![
                Rect::from_min_size(area.min, egui::vec2(width, area.height())),
                Rect::from_min_max(egui::pos2(area.min.x + width + gap, area.min.y), area.max),
            ]
        }
        ViewLayout::Quad => {
            let width = ((area.width() - gap) / 2.0).max(40.0);
            let height = ((area.height() - gap) / 2.0).max(40.0);
            let xs = [area.min.x, area.min.x + width + gap];
            let ys = [area.min.y, area.min.y + height + gap];
            let mut out = Vec::with_capacity(4);
            for y in ys {
                for x in xs {
                    out.push(Rect::from_min_size(
                        egui::pos2(x, y),
                        egui::vec2(width, height),
                    ));
                }
            }
            out
        }
    }
}

fn pane(app: &mut App, ui: &mut egui::Ui, rect: Rect, index: usize) {
    if rect.width() < 40.0 || rect.height() < 40.0 {
        return;
    }
    let palette = app.palette;
    let response = ui.allocate_rect(rect, Sense::click());
    if response.clicked() {
        app.set_view(index);
    }
    let active = app.active == index;

    let painter = ui.painter().clone();
    painter.rect_filled(rect, 3.0, palette.canvas);

    let header = Rect::from_min_size(rect.min, egui::vec2(rect.width(), HEADER));
    let content = Rect::from_min_max(
        egui::pos2(rect.left() + 1.0, header.bottom() + 1.0),
        egui::pos2(rect.right() - 1.0, rect.bottom() - 1.0),
    );

    let tree = app.tree.as_ref().expect("panes are only drawn with a tree");
    let tags = &app.tags;
    let tag_hits = &app.tag_hits;
    let generation = app.generation;
    let view = &mut app.views[index];

    // Header: view number, path, depth and filter state.
    painter.rect_filled(
        header,
        3.0,
        if active {
            palette.panel_alt
        } else {
            palette.panel
        },
    );
    let number = format!("{}", index + 1);
    let number_width = 16.0;
    painter.text(
        header.min + egui::vec2(7.0, 3.0),
        Align2::LEFT_TOP,
        &number,
        FontId::proportional(10.5),
        if active { palette.accent } else { palette.dim },
    );
    let path = relative_path(tree, view.focus);
    let right_text = format!(
        "D{}  ·  {}",
        view.depth_limit,
        if view.filter_active() {
            view.filter.describe()
        } else {
            "no filter".to_string()
        }
    );
    let right_width = 150.0f32.min(header.width() * 0.4);
    let name_width = (header.width() - number_width - right_width - 10.0).max(20.0);
    painter.text(
        header.min + egui::vec2(7.0 + number_width, 2.0),
        Align2::LEFT_TOP,
        fit(&path, name_width, 10.5),
        FontId::proportional(10.5),
        palette.text,
    );
    painter.text(
        header.right_top() + egui::vec2(-7.0, 4.0),
        Align2::RIGHT_TOP,
        fit(&right_text, right_width, 9.5),
        FontId::proportional(9.5),
        palette.dim,
    );
    painter.line_segment(
        [
            egui::pos2(header.left(), header.bottom()),
            egui::pos2(header.right(), header.bottom()),
        ],
        Stroke::new(1.0, palette.border),
    );

    if tree.children(view.focus).is_empty() {
        painter.text(
            content.center(),
            Align2::CENTER_CENTER,
            "Nothing here",
            FontId::proportional(11.0),
            palette.dim,
        );
    } else {
        let input = Input {
            tree,
            filtered: &view.filtered,
            filter_active: view.filter_active(),
            focus: view.focus,
            depth_limit: view.depth_limit,
            tags,
            tag_hits,
        };
        let layout_key = LayoutKey {
            generation,
            focus: view.focus,
            depth_limit: view.depth_limit,
            area: (
                content.min.x as i32,
                content.min.y as i32,
                content.width() as i32,
                content.height() as i32,
            ),
            filter: view.filter_text.clone(),
        };
        if view.layout_key.as_ref() != Some(&layout_key) {
            treemap_view::layout(content, &input, &mut view.tiles);
            view.layout_key = Some(layout_key);
        }
        treemap_view::paint(&painter, &palette, &input, &view.tiles);
    }

    let pointer = ui
        .input(|input| input.pointer.hover_pos())
        .filter(|pos| content.contains(*pos));
    view.hovered = pointer.and_then(|pos| {
        view.tiles
            .iter()
            .rev()
            .find(|tile| tile.rect.contains(pos))
            .map(|tile| tile.id)
    });

    let mut new_focus: Option<NodeId> = None;
    let mut new_selection: Option<Option<NodeId>> = None;

    if let Some(id) = view.hovered {
        if let Some(tile) = view.tiles.iter().rev().find(|tile| tile.id == id).copied() {
            painter.rect_filled(tile.rect, 1.0, palette.hover_fill);
            treemap_view::outline(&painter, tile.rect, palette.hover_stroke, 1.5);
        }
        if tree.node(id).is_dir() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
    }
    if let Some(id) = view.selected {
        if let Some(tile) = view.tiles.iter().rev().find(|tile| tile.id == id).copied() {
            treemap_view::outline(&painter, tile.rect, palette.selected, 2.0);
        }
    }

    let enter = response.double_clicked()
        && view
            .hovered
            .map(|id| tree.node(id).is_dir() && id != view.focus)
            .unwrap_or(false);
    if enter {
        new_focus = view.hovered;
    } else if response.clicked() {
        new_selection = Some(view.hovered);
    }

    if let (Some(id), Some(pos), Some(focus_size)) =
        (view.hovered, pointer, Some(tree.node(view.focus).size))
    {
        tooltip(
            &painter, content, &palette, tree, tags, tag_hits, view, id, pos, focus_size,
        );
    }

    treemap_view::outline(
        &painter,
        rect,
        if active {
            palette.accent
        } else {
            palette.border
        },
        if active { 1.5 } else { 1.0 },
    );

    if let Some(id) = new_focus {
        app.focus_node(id);
    } else if let Some(selection) = new_selection {
        app.views[index].selected = selection;
    }
}

fn relative_path(tree: &Tree, focus: NodeId) -> String {
    if focus == tree.root {
        return shorten(&tree.root_path.display().to_string(), 48);
    }
    let mut names: Vec<&str> = Vec::new();
    let mut cur = focus;
    loop {
        if cur == tree.root {
            break;
        }
        let node = tree.node(cur);
        names.push(node.name.as_str());
        match node.parent {
            Some(parent) => cur = parent,
            None => break,
        }
    }
    let tail: Vec<&str> = names.iter().rev().take(4).copied().collect();
    format!("… › {}", tail.join(" › "))
}

#[allow(clippy::too_many_arguments)]
fn tooltip(
    painter: &egui::Painter,
    area: Rect,
    palette: &Palette,
    tree: &Tree,
    tags: &TagSet,
    tag_hits: &[u16],
    view: &View,
    id: NodeId,
    pointer: egui::Pos2,
    focus_size: u64,
) {
    let node = tree.node(id);
    let path = tree.path_string(id);
    let mut lines = vec![fit(&path, 440.0, 11.0)];
    if node.is_dir() {
        lines.push(format!(
            "{}  ·  {} of view  ·  {} files in {} folders",
            human_size(node.size),
            percent(node.size, focus_size),
            human_count(node.files),
            human_count(node.dirs)
        ));
        lines.push("Double-click to zoom in".to_string());
    } else {
        lines.push(format!(
            "{}  ·  {} of view  ·  {}",
            human_size(node.size),
            percent(node.size, focus_size),
            node.category.label()
        ));
    }
    let mask = tag_hits.get(id as usize).copied().unwrap_or(0);
    for (index, tag) in tags.tags.iter().enumerate() {
        if mask & (1 << index) != 0 {
            lines.push(format!("Tag: {}", tag.label));
        }
    }
    if view.filter_active() {
        let kept = view.filtered.get(id as usize).copied().unwrap_or(0);
        if kept != node.size {
            lines.push(format!("Filter keeps {}", human_size(kept)));
        }
    }

    let galley = painter.layout(
        lines.join("\n"),
        FontId::proportional(11.0),
        palette.text,
        440.0,
    );
    let size = galley.size() + egui::vec2(16.0, 12.0);
    let mut position = pointer + egui::vec2(14.0, 16.0);
    if position.x + size.x > area.right() {
        position.x = (pointer.x - size.x - 14.0).max(area.left() + 4.0);
    }
    if position.y + size.y > area.bottom() {
        position.y = (area.bottom() - size.y - 6.0).max(area.top() + 4.0);
    }
    let rect = Rect::from_min_size(position, size);
    painter.rect_filled(
        rect.translate(egui::vec2(2.0, 3.0)),
        6.0,
        Color32::from_black_alpha(0x90),
    );
    painter.rect_filled(rect, 6.0, palette.panel);
    painter.rect_stroke(
        rect,
        6.0,
        Stroke::new(1.0, palette.border),
        StrokeKind::Inside,
    );
    painter.galley(rect.min + egui::vec2(8.0, 6.0), galley, palette.text);
}
