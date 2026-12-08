//! Squarified treemap layout (Bruls, Huizing & van Wijk, 2000).
//!
//! Produces rectangles whose areas are proportional to the sizes of the items,
//! trying to keep aspect ratios close to 1 so labels stay readable. Pure math:
//! no GUI types, so the layout can be unit-tested and reused headlessly.

use crate::model::NodeId;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tile {
    pub id: NodeId,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Tile {
    pub fn right(&self) -> f32 {
        self.x + self.w
    }

    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }

    pub fn area(&self) -> f32 {
        self.w * self.h
    }

    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x && y >= self.y && x <= self.right() && y <= self.bottom()
    }

    pub fn aspect(&self) -> f32 {
        if self.w <= 0.0 || self.h <= 0.0 {
            return f32::INFINITY;
        }
        (self.w / self.h).max(self.h / self.w)
    }
}

/// Lay out `items` (id, weight) inside the box `(x, y, w, h)`.
/// Weights are typically bytes.
pub fn squarify(items: &[(NodeId, u64)], x: f32, y: f32, w: f32, h: f32, out: &mut Vec<Tile>) {
    out.clear();
    let width = w as f64;
    let height = h as f64;
    if width <= 0.0 || height <= 0.0 || items.is_empty() {
        return;
    }

    let mut sorted: Vec<(NodeId, u64)> = items
        .iter()
        .copied()
        .filter(|(_, weight)| *weight > 0)
        .collect();
    if sorted.is_empty() {
        return;
    }
    sorted.sort_by_key(|item| std::cmp::Reverse(item.1));

    let total: f64 = sorted.iter().map(|(_, weight)| *weight as f64).sum();
    let scale = (width * height) / total;

    let mut left = x as f64;
    let mut top = y as f64;
    let mut box_w = width;
    let mut box_h = height;

    let mut index = 0usize;
    while index < sorted.len() && box_w > 0.0 && box_h > 0.0 {
        let side = box_w.min(box_h);
        let first = sorted[index].1 as f64 * scale;
        let mut row: Vec<f64> = vec![first];
        let mut row_sum = first;
        let mut row_max = first;
        let mut row_min = first;
        index += 1;

        while index < sorted.len() {
            let candidate = sorted[index].1 as f64 * scale;
            let extended_sum = row_sum + candidate;
            let extended_max = row_max.max(candidate);
            let extended_min = row_min.min(candidate);
            if worst_stats(extended_sum, extended_max, extended_min, side)
                <= worst_stats(row_sum, row_max, row_min, side)
            {
                row.push(candidate);
                row_sum = extended_sum;
                row_max = extended_max;
                row_min = extended_min;
                index += 1;
            } else {
                break;
            }
        }

        let row_len = row.len();
        let first_id_index = index - row_len;

        if box_w >= box_h {
            let row_width = (row_sum / box_h).min(box_w);
            let mut cursor = top;
            for (i, cell) in row.iter().enumerate() {
                let cell_height = if i + 1 == row_len {
                    (top + box_h - cursor).max(0.0)
                } else {
                    (cell / row_width).max(0.0)
                };
                push_tile(
                    out,
                    sorted[first_id_index + i].0,
                    left,
                    cursor,
                    row_width,
                    cell_height,
                );
                cursor += cell_height;
            }
            left += row_width;
            box_w = (box_w - row_width).max(0.0);
        } else {
            let row_height = (row_sum / box_w).min(box_h);
            let mut cursor = left;
            for (i, cell) in row.iter().enumerate() {
                let cell_width = if i + 1 == row_len {
                    (left + box_w - cursor).max(0.0)
                } else {
                    (cell / row_height).max(0.0)
                };
                push_tile(
                    out,
                    sorted[first_id_index + i].0,
                    cursor,
                    top,
                    cell_width,
                    row_height,
                );
                cursor += cell_width;
            }
            top += row_height;
            box_h = (box_h - row_height).max(0.0);
        }
    }
    out.retain(|tile| tile.w > 0.0 && tile.h > 0.0);
}

pub fn layout(items: &[(NodeId, u64)], x: f32, y: f32, w: f32, h: f32) -> Vec<Tile> {
    let mut tiles = Vec::new();
    squarify(items, x, y, w, h, &mut tiles);
    tiles
}

mod geometry;
use geometry::{push_tile, worst_stats};

#[cfg(test)]
mod tests;
