//! Treemap painting. Responsibilities stop at pixels: layout comes from
//! `tessera::treemap`, interaction is handled by the app.
//!
//! Layout and painting are separate so the window keeps the previous frame's
//! rectangles while only hover/selection changes instead of repainting all tiles.

use eframe::egui::{self, Rect};
use tessera::model::{NodeId, Tree};
use tessera::tags::TagSet;
use tessera::treemap::squarify;

/// Maximum rectangles painted per frame. Keeps giant folders fluid; anything
/// beyond this still exists in the tree and the details panel.
const MAX_RECTS: usize = 6000;

#[derive(Clone, Copy, Debug)]
pub struct DrawnTile {
    pub id: NodeId,
    pub rect: Rect,
    /// True when this folder has no painted children (depth limit, empty or
    /// everything filtered out), so its body stays flat.
    pub exhausted: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LayoutStats {
    /// Tiles that made it into the output.
    pub drawn: usize,
    /// Nodes with weight that were not drawn because the budget or area ran out.
    pub omitted_nodes: u64,
    /// Bytes represented by those omitted nodes.
    pub omitted_bytes: u64,
}

pub struct Input<'a> {
    pub tree: &'a Tree,
    pub filtered: &'a [u64],
    pub filter_active: bool,
    pub focus: NodeId,
    pub depth_limit: u8,
    pub tags: &'a TagSet,
    pub tag_hits: &'a [u16],
}

/// Recomputes tile rectangles for `area`. Call only when the focus, filter,
/// depth limit, generation or area actually changed.
pub fn layout(area: Rect, input: &Input<'_>, tiles: &mut Vec<DrawnTile>) -> LayoutStats {
    tiles.clear();
    if !input.tree.contains(input.focus) {
        return LayoutStats::default();
    }
    let mut ctx = LayoutCtx {
        tree: input.tree,
        filtered: input.filtered,
        filter_active: input.filter_active,
        depth_limit: input.depth_limit,
        tiles,
        budget: MAX_RECTS,
        omitted_nodes: 0,
        omitted_bytes: 0,
    };
    ctx.draw_children(input.focus, area, 0);
    LayoutStats {
        drawn: ctx.tiles.len(),
        omitted_nodes: ctx.omitted_nodes,
        omitted_bytes: ctx.omitted_bytes,
    }
}

struct LayoutCtx<'a> {
    tree: &'a Tree,
    filtered: &'a [u64],
    filter_active: bool,
    depth_limit: u8,
    tiles: &'a mut Vec<DrawnTile>,
    budget: usize,
    omitted_nodes: u64,
    omitted_bytes: u64,
}

impl LayoutCtx<'_> {
    fn count_omitted(&mut self, parent: NodeId) {
        for id in self.tree.children(parent) {
            let weight = self.weight(*id);
            if weight > 0 {
                self.omitted_nodes += 1;
                self.omitted_bytes = self.omitted_bytes.saturating_add(weight);
            }
        }
    }

    fn weight(&self, id: NodeId) -> u64 {
        let size = self.tree.nodes.get(id as usize).map_or(0, |node| node.size);
        if self.filter_active && self.filtered.get(id as usize).copied().unwrap_or(0) == 0 {
            return 0;
        }
        size
    }

    fn draw_children(&mut self, parent: NodeId, area: Rect, depth: u8) {
        if self.budget == 0 || area.width() < 2.0 || area.height() < 2.0 {
            self.count_omitted(parent);
            return;
        }
        let mut items: Vec<(NodeId, u64)> = self
            .tree
            .children(parent)
            .iter()
            .filter_map(|id| {
                let weight = self.weight(*id);
                if weight == 0 {
                    None
                } else {
                    Some((*id, weight))
                }
            })
            .collect();
        if items.is_empty() {
            return;
        }
        // Only the largest remaining slots can be painted. Partitioning first
        // avoids building a rectangle for every child of a million-file folder;
        // the rest are already reported as omitted below.
        if items.len() > self.budget {
            let keep = self.budget.max(1);
            items.select_nth_unstable_by(keep, |a, b| b.1.cmp(&a.1));
            let rest = items.split_off(keep);
            self.omitted_nodes = self.omitted_nodes.saturating_add(rest.len() as u64);
            for (_, weight) in rest {
                self.omitted_bytes = self.omitted_bytes.saturating_add(weight);
            }
        }
        // squarify 内部已按权重降序排序，这里不再重复排一次（大目录切换时每层都省下 O(k log k)）。

        let mut layout_tiles = Vec::new();
        squarify(
            &items,
            area.min.x,
            area.min.y,
            area.width(),
            area.height(),
            &mut layout_tiles,
        );

        for tile in layout_tiles {
            if self.budget == 0 {
                self.omitted_nodes += 1;
                self.omitted_bytes = self.omitted_bytes.saturating_add(self.weight(tile.id));
                continue;
            }
            let rect = Rect::from_min_size(egui::pos2(tile.x, tile.y), egui::vec2(tile.w, tile.h));
            if rect.width() < 2.0 || rect.height() < 2.0 {
                self.omitted_nodes += 1;
                self.omitted_bytes = self.omitted_bytes.saturating_add(self.weight(tile.id));
                continue;
            }
            let id = tile.id;
            let is_dir = self.tree.node(id).is_dir();
            self.budget -= 1;
            let index = self.tiles.len();
            self.tiles.push(DrawnTile {
                id,
                rect,
                exhausted: false,
            });

            if !is_dir {
                continue;
            }
            let content = dir_content(rect);
            let can_descend = depth + 1 < self.depth_limit
                && !self.tree.node(id).children.is_empty()
                && content.width() >= 4.0
                && content.height() >= 4.0;
            if can_descend {
                self.draw_children(id, content, depth + 1);
            } else {
                self.tiles[index].exhausted = true;
            }
        }
    }
}

pub(super) fn dir_content(rect: Rect) -> Rect {
    let header_height = if rect.height() >= 24.0 && rect.width() >= 34.0 {
        15.0
    } else {
        0.0
    };
    Rect::from_min_max(
        rect.min + egui::vec2(1.0, header_height + 1.0),
        rect.max - egui::vec2(1.0, 1.0),
    )
}

mod paint;

pub use paint::{outline, packed, paint};

#[cfg(test)]
mod tests;
