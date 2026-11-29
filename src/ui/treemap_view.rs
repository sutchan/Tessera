//! Treemap painting. Responsibilities stop at pixels: layout comes from
//! `spacehound::treemap`, interaction is handled by the app.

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

pub fn draw(
    painter: &egui::Painter,
    area: Rect,
    palette: &Palette,
    input: &Input<'_>,
    tiles: &mut Vec<DrawnTile>,
) {
    tiles.clear();
    let mut ctx = Ctx {
        painter,
        tree: input.tree,
        filtered: input.filtered,
        filter_active: input.filter_active,
        palette,
        depth_limit: input.depth_limit,
        tags: input.tags,
        tag_hits: input.tag_hits,
        tiles,
        budget: MAX_RECTS,
    };
    ctx.draw_children(input.focus, area, 0);
}

struct Ctx<'a> {
    painter: &'a egui::Painter,
    tree: &'a Tree,
    filtered: &'a [u64],
    filter_active: bool,
    palette: &'a Palette,
    depth_limit: u8,
    tags: &'a TagSet,
    tag_hits: &'a [u16],
    tiles: &'a mut Vec<DrawnTile>,
    budget: usize,
}

impl Ctx<'_> {
    fn weight(&self, id: NodeId) -> u64 {
        if self.filter_active {
            self.filtered[id as usize]
        } else {
            self.tree.node(id).size
        }
    }

    fn tag_mask(&self, id: NodeId) -> u16 {
        self.tag_hits.get(id as usize).copied().unwrap_or(0)
    }

    fn tag_color(&self, index: usize) -> Color32 {
        match self.tags.tags.get(index) {
            Some(tag) => packed(tag.color),
            None => self.palette.dim,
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
            self.tiles.push(DrawnTile { id, rect });

            if is_dir {
                self.draw_dir(id, rect, depth);
            } else {
                self.draw_file(id, rect);
            }
        }
    }

    fn draw_dir(&mut self, id: NodeId, rect: Rect, depth: u8) {
        let (name, size, errors, has_children) = {
            let node = self.tree.node(id);
            (
                node.name.clone(),
                node.size,
                node.errors,
                !node.children.is_empty(),
            )
        };
        let palette = *self.palette;
        self.painter.rect_filled(rect, 1.0, palette.dir_fill);

        let header_height = if rect.height() >= 24.0 && rect.width() >= 34.0 {
            15.0
        } else {
            0.0
        };

        if header_height > 0.0 {
            let header = Rect::from_min_size(rect.min, egui::vec2(rect.width(), header_height));
            self.painter.rect_filled(header, 1.0, palette.dir_header);
            let font = FontId::proportional(11.0);
            let size_font = FontId::proportional(10.0);
            let padding = 3.0;
            let text_color = palette.text;
            let size_text = if rect.width() >= 96.0 {
                Some(spacehound::format::compact_size(size))
            } else {
                None
            };
            let size_width = size_text
                .as_ref()
                .map(|text| text.chars().count() as f32 * 5.4 + 4.0)
                .unwrap_or(0.0);
            let name_max = (rect.width() - padding * 2.0 - size_width).max(4.0);
            let name = fit(&name, name_max, 11.0);
            self.painter.text(
                header.min + egui::vec2(padding, 1.0),
                Align2::LEFT_TOP,
                name,
                font,
                text_color,
            );
            if let Some(size_text) = size_text {
                self.painter.text(
                    header.max - egui::vec2(padding, -1.0),
                    Align2::RIGHT_TOP,
                    size_text,
                    size_font,
                    palette.dim,
                );
            }
        }

        let content = Rect::from_min_max(
            rect.min + egui::vec2(1.0, header_height + 1.0),
            rect.max - egui::vec2(1.0, 1.0),
        );
        if content.width() < 4.0 || content.height() < 4.0 {
            return;
        }

        if depth + 1 < self.depth_limit && has_children {
            self.draw_children(id, content, depth + 1);
        } else {
            self.painter.rect_filled(content, 0.0, palette.dir_empty);
        }

        if errors > 0 {
            let dot = rect.right_top() + egui::vec2(-5.0, 2.0);
            self.painter.circle_filled(dot, 2.2, palette.error);
        }

        let mask = self.tag_mask(id);
        if mask != 0 {
            self.tag_strip(rect, mask);
        }
    }

    /// Bottom strip split into one segment per tag present in the subtree.
    fn tag_strip(&self, rect: Rect, mask: u16) {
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
            self.painter.rect_filled(seg, 0.0, self.tag_color(bit));
            drawn += 1;
        }
    }

    fn draw_file(&mut self, id: NodeId, rect: Rect) {
        let (name, size, category) = {
            let node = self.tree.node(id);
            (node.name.clone(), node.size, node.category)
        };
        let palette = *self.palette;
        let mask = self.tag_mask(id);
        let color = if mask != 0 {
            self.tag_color(mask.trailing_zeros() as usize)
        } else {
            palette.category(category)
        };
        self.painter.rect_filled(rect, 1.0, color);

        if rect.width() >= 38.0 && rect.height() >= 15.0 {
            let text_color = palette.on_color(color);
            let name = fit(&name, rect.width() - 6.0, 11.0);
            self.painter.text(
                rect.min + egui::vec2(3.0, 2.0),
                Align2::LEFT_TOP,
                name,
                FontId::proportional(11.0),
                text_color,
            );
            if rect.height() >= 30.0 && rect.width() >= 54.0 {
                let size = spacehound::format::compact_size(size);
                let dim = dim(text_color, 210);
                self.painter.text(
                    rect.left_bottom() + egui::vec2(3.0, -3.0),
                    Align2::LEFT_BOTTOM,
                    size,
                    FontId::proportional(9.5),
                    dim,
                );
            }
        }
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
