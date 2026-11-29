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
        let mut row: Vec<f64> = vec![sorted[index].1 as f64 * scale];
        index += 1;

        while index < sorted.len() {
            let candidate = sorted[index].1 as f64 * scale;
            let mut extended = row.clone();
            extended.push(candidate);
            if worst(&extended, side) <= worst(&row, side) {
                row.push(candidate);
                index += 1;
            } else {
                break;
            }
        }

        let row_sum: f64 = row.iter().sum();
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

fn push_tile(out: &mut Vec<Tile>, id: NodeId, x: f64, y: f64, w: f64, h: f64) {
    if w <= 0.0 || h <= 0.0 {
        return;
    }
    out.push(Tile {
        id,
        x: x as f32,
        y: y as f32,
        w: w as f32,
        h: h as f32,
    });
}

/// Worst aspect ratio of a row, given the length of the side it is laid along.
fn worst(row: &[f64], side: f64) -> f64 {
    let sum: f64 = row.iter().sum();
    if sum <= 0.0 || side <= 0.0 {
        return f64::INFINITY;
    }
    let max = row.iter().cloned().fold(0.0f64, f64::max);
    let min = row.iter().cloned().fold(f64::INFINITY, f64::min);
    if min <= 0.0 {
        return f64::INFINITY;
    }
    (side * side * max / (sum * sum)).max((sum * sum) / (side * side * min))
}

/// Convenience wrapper returning the tiles for a full box.
pub fn layout(items: &[(NodeId, u64)], x: f32, y: f32, w: f32, h: f32) -> Vec<Tile> {
    let mut tiles = Vec::new();
    squarify(items, x, y, w, h, &mut tiles);
    tiles
}

#[cfg(test)]
mod tests {
    use super::*;

    const X: f32 = 10.0;
    const Y: f32 = 20.0;
    const W: f32 = 1000.0;
    const H: f32 = 600.0;

    fn full_layout(items: &[(NodeId, u64)]) -> Vec<Tile> {
        layout(items, X, Y, W, H)
    }

    #[test]
    fn single_item_fills_box() {
        let tiles = full_layout(&[(1, 42)]);
        assert_eq!(tiles.len(), 1);
        assert!((tiles[0].w - W).abs() < 0.5);
        assert!((tiles[0].h - H).abs() < 0.5);
    }

    #[test]
    fn areas_are_proportional() {
        let items = [(1, 50u64), (2, 30), (3, 20)];
        let tiles = full_layout(&items);
        let total_area = W as f64 * H as f64;
        for tile in &tiles {
            let weight = items.iter().find(|(id, _)| *id == tile.id).unwrap().1 as f64;
            let expected = total_area * weight / 100.0;
            let actual = tile.area() as f64;
            assert!(
                (actual - expected).abs() / expected < 0.02,
                "tile {tile:?} area {actual} vs {expected}"
            );
        }
    }

    #[test]
    fn tiles_stay_inside_the_box() {
        let items: Vec<(NodeId, u64)> = (0..40).map(|i| (i, 1 + (i as u64 % 7) * 30)).collect();
        let tiles = full_layout(&items);
        for tile in &tiles {
            assert!(tile.x >= X - 0.5);
            assert!(tile.y >= Y - 0.5);
            assert!(tile.right() <= X + W + 0.5);
            assert!(tile.bottom() <= Y + H + 0.5);
        }
    }

    #[test]
    fn no_overlap_between_tiles() {
        let items: Vec<(NodeId, u64)> = (0..25).map(|i| (i, 1 + i as u64 * 3)).collect();
        let tiles = full_layout(&items);
        for i in 0..tiles.len() {
            for j in (i + 1)..tiles.len() {
                let a = tiles[i];
                let b = tiles[j];
                let overlap_w = (a.right().min(b.right()) - a.x.max(b.x)).max(0.0);
                let overlap_h = (a.bottom().min(b.bottom()) - a.y.max(b.y)).max(0.0);
                assert!(overlap_w * overlap_h < 0.5, "tiles overlap: {a:?} {b:?}");
            }
        }
    }

    #[test]
    fn uniform_items_get_squarish_tiles() {
        let items: Vec<(NodeId, u64)> = (0..80).map(|i| (i, 100)).collect();
        let tiles = full_layout(&items);
        for tile in &tiles {
            assert!(tile.aspect() < 3.0, "bad aspect ratio for {tile:?}");
        }
    }

    #[test]
    fn zero_weights_are_skipped() {
        let tiles = full_layout(&[(1, 0), (2, 10)]);
        assert_eq!(tiles.len(), 1);
        assert_eq!(tiles[0].id, 2);
    }

    #[test]
    fn hit_testing_uses_rect_bounds() {
        let tiles = full_layout(&[(1, 1)]);
        assert!(tiles[0].contains(500.0, 300.0));
        assert!(!tiles[0].contains(-1.0, 300.0));
    }
}
