//! Treemap painting. Responsibilities stop at pixels: layout comes from
//! `spacehound::treemap`, interaction is handled by the app.
//!
//! Layout and painting are separate so the window can keep the previous frame's
//! rectangles while only hover/selection changes: repositioning thousands of
//! tiles is what used to happen on every pointer move.

use eframe::egui::{self, Align2, Color32, FontId, Rect, Stroke, StrokeKind};
use spacehound::model::{NodeId, Tree};
use spacehound::tags::TagSet;
use spacehound::treemap::squarify;

use super::text::fit;
use super::theme::Palette;

/// Maximum rectangles painted per frame. Keeps giant folders fluid; anything
/// beyond this still exists in the tree and the details panel.
const MAX_RECTS: usize = 6000;
/// Maximum children laid out per folder; the rest collapse into the last tiles.
const MAX_CHILDREN: usize = 120;

#[derive(Clone, Copy, Debug)]
pub struct DrawnTile {
    pub id: NodeId,
    pub rect: Rect,
    /// True when this folder has no painted children (depth limit, empty or
    /// everything filtered out), so its body stays flat.
    pub exhausted: bool,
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
pub fn layout(area: Rect, input: &Input<'_>, tiles: &mut Vec<DrawnTile>) {
    tiles.clear();
    let mut ctx = LayoutCtx {
        tree: input.tree,
        filtered: input.filtered,
        filter_active: input.filter_active,
        depth_limit: input.depth_limit,
        tiles,
        budget: MAX_RECTS,
    };
    ctx.draw_children(input.focus, area, 0);
}

struct LayoutCtx<'a> {
    tree: &'a Tree,
    filtered: &'a [u64],
    filter_active: bool,
    depth_limit: u8,
    tiles: &'a mut Vec<DrawnTile>,
    budget: usize,
}

impl LayoutCtx<'_> {
    fn weight(&self, id: NodeId) -> u64 {
        if self.filter_active {
            self.filtered[id as usize]
        } else {
            self.tree.node(id).size
        }
    }

    fn draw_children(&mut self, parent: NodeId, area: Rect, depth: u8) {
        if self.budget == 0 || area.width() < 2.0 || area.height() < 2.0 {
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
        items.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        if items.len() > MAX_CHILDREN {
            items.truncate(MAX_CHILDREN);
        }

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
                break;
            }
            let rect = Rect::from_min_size(egui::pos2(tile.x, tile.y), egui::vec2(tile.w, tile.h));
            if rect.width() < 2.0 || rect.height() < 2.0 {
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

fn dir_content(rect: Rect) -> Rect {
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

/// Paints cached tiles. Colours come from the current palette and tag hits, so
/// theme or tag edits do not require re-layout.
pub fn paint(painter: &egui::Painter, palette: &Palette, input: &Input<'_>, tiles: &[DrawnTile]) {
    for tile in tiles {
        if input.tree.node(tile.id).is_dir() {
            paint_dir(painter, palette, input, tile);
        } else {
            paint_file(painter, palette, input, tile);
        }
    }
    // Folder decorations go last, children first, so they sit on top of the
    // area their content occupies.
    for tile in tiles.iter().rev() {
        if !input.tree.node(tile.id).is_dir() {
            continue;
        }
        let mask = tag_mask(input, tile.id);
        if mask != 0 {
            tag_strip(painter, palette, input, tile.rect, mask);
        }
        let errors = input.tree.node(tile.id).errors;
        if errors > 0 {
            let dot = tile.rect.right_top() + egui::vec2(-5.0, 2.0);
            painter.circle_filled(dot, 2.2, palette.error);
        }
    }
}

fn paint_dir(painter: &egui::Painter, palette: &Palette, input: &Input<'_>, tile: &DrawnTile) {
    let node = input.tree.node(tile.id);
    let rect = tile.rect;
    painter.rect_filled(rect, 1.0, palette.dir_fill);

    if rect.height() >= 24.0 && rect.width() >= 34.0 {
        let header = Rect::from_min_size(rect.min, egui::vec2(rect.width(), 15.0));
        painter.rect_filled(header, 1.0, palette.dir_header);
        let padding = 3.0;
        let size_text = if rect.width() >= 96.0 {
            Some(spacehound::format::compact_size(node.size))
        } else {
            None
        };
        let size_width = size_text
            .as_ref()
            .map(|text| text.chars().count() as f32 * 5.4 + 4.0)
            .unwrap_or(0.0);
        let name_max = (rect.width() - padding * 2.0 - size_width).max(4.0);
        painter.text(
            header.min + egui::vec2(padding, 1.0),
            Align2::LEFT_TOP,
            fit(&node.name, name_max, 11.0),
            FontId::proportional(11.0),
            palette.text,
        );
        if let Some(size_text) = size_text {
            painter.text(
                header.max - egui::vec2(padding, -1.0),
                Align2::RIGHT_TOP,
                size_text,
                FontId::proportional(10.0),
                palette.dim,
            );
        }
    }

    if tile.exhausted {
        let content = dir_content(rect);
        if content.width() >= 1.0 && content.height() >= 1.0 {
            painter.rect_filled(content, 0.0, palette.dir_empty);
        }
    }
}

fn paint_file(painter: &egui::Painter, palette: &Palette, input: &Input<'_>, tile: &DrawnTile) {
    let node = input.tree.node(tile.id);
    let rect = tile.rect;
    let mask = tag_mask(input, tile.id);
    let color = if mask != 0 {
        tag_color(palette, input.tags, mask.trailing_zeros() as usize)
    } else {
        palette.category(node.category)
    };
    painter.rect_filled(rect, 1.0, color);

    if rect.width() >= 38.0 && rect.height() >= 15.0 {
        let text_color = palette.on_color(color);
        painter.text(
            rect.min + egui::vec2(3.0, 2.0),
            Align2::LEFT_TOP,
            fit(&node.name, rect.width() - 6.0, 11.0),
            FontId::proportional(11.0),
            text_color,
        );
        if rect.height() >= 30.0 && rect.width() >= 54.0 {
            let size = spacehound::format::compact_size(node.size);
            painter.text(
                rect.left_bottom() + egui::vec2(3.0, -3.0),
                Align2::LEFT_BOTTOM,
                size,
                FontId::proportional(9.5),
                dim(text_color, 210),
            );
        }
    }
}

fn tag_mask(input: &Input<'_>, id: NodeId) -> u16 {
    input.tag_hits.get(id as usize).copied().unwrap_or(0)
}

fn tag_color(palette: &Palette, tags: &TagSet, index: usize) -> Color32 {
    match tags.tags.get(index) {
        Some(tag) => packed(tag.color),
        None => palette.dim,
    }
}

/// Bottom strip split into one segment per tag present in the subtree.
fn tag_strip(painter: &egui::Painter, palette: &Palette, input: &Input<'_>, rect: Rect, mask: u16) {
    let count = mask.count_ones() as usize;
    if count == 0 {
        return;
    }
    let inner = Rect::from_min_max(
        egui::pos2(rect.left() + 1.0, rect.bottom() - 4.0),
        egui::pos2(rect.right() - 1.0, rect.bottom() - 1.0),
    );
    if inner.width() < 2.0 || inner.height() < 1.0 {
        return;
    }
    let segment = inner.width() / count as f32;
    let mut drawn = 0usize;
    for bit in 0..16 {
        if mask & (1 << bit) == 0 {
            continue;
        }
        let left = inner.left() + segment * drawn as f32;
        let right = if drawn + 1 == count {
            inner.right()
        } else {
            left + segment
        };
        let seg = Rect::from_min_max(
            egui::pos2(left, inner.top()),
            egui::pos2(right, inner.bottom()),
        );
        painter.rect_filled(seg, 0.0, tag_color(palette, input.tags, bit));
        drawn += 1;
    }
}

fn dim(color: Color32, alpha: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha)
}

/// Unpack a `0xRRGGBB` tag color.
pub fn packed(color: u32) -> Color32 {
    Color32::from_rgb(
        ((color >> 16) & 0xff) as u8,
        ((color >> 8) & 0xff) as u8,
        (color & 0xff) as u8,
    )
}

/// Thin border used by the app to outline hovered/selected tiles.
pub fn outline(painter: &egui::Painter, rect: Rect, color: Color32, width: f32) {
    painter.rect_stroke(rect, 1.0, Stroke::new(width, color), StrokeKind::Inside);
}

#[cfg(test)]
mod tests {
    use super::*;
    use spacehound::model::{Category, Node, Tree};
    use std::path::PathBuf;
    use std::time::Instant;

    /// 50k nodes spread over 500 folders: layout must respect the tile budget
    /// and stay fast enough for interactive repainting.
    #[test]
    fn layout_scales_to_large_trees() {
        let folders = 500usize;
        let files_per_folder = 100usize;
        let mut nodes = vec![Node::dir("root", None, 0)];
        for folder in 0..folders {
            let dir_id = nodes.len() as NodeId;
            nodes.push(Node::dir(format!("dir{folder}"), Some(0), 1));
            let mut children = Vec::new();
            for file in 0..files_per_folder {
                let size = ((folder * 37 + file * 11) % 5000) as u64 + 1;
                let id = nodes.len() as NodeId;
                nodes.push(Node::file(
                    format!("file{file}.bin"),
                    Some(dir_id),
                    2,
                    size,
                    Category::Other,
                ));
                children.push(id);
            }
            nodes[dir_id as usize].children = children;
            nodes[0].children.push(dir_id);
        }
        let mut tree = Tree {
            nodes,
            root: 0,
            root_path: PathBuf::from("bench"),
            scanned_at: 0,
            elapsed_ms: 0,
            cancelled: false,
            permission_errors: 0,
            skipped_links: 0,
        };
        tree.finalize();

        let tags = TagSet::default();
        let input = Input {
            tree: &tree,
            filtered: &[],
            filter_active: false,
            focus: 0,
            depth_limit: 4,
            tags: &tags,
            tag_hits: &[],
        };
        let mut tiles = Vec::new();
        let area = Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1200.0, 700.0));
        let start = Instant::now();
        layout(area, &input, &mut tiles);
        let elapsed = start.elapsed();
        eprintln!("layout of {} nodes: {:?}", tree.nodes.len(), elapsed);
        assert!(
            tiles.len() > 3000,
            "expected thousands of tiles, got {}",
            tiles.len()
        );
        assert!(
            elapsed < std::time::Duration::from_secs(2),
            "layout took {elapsed:?}"
        );
    }
}
