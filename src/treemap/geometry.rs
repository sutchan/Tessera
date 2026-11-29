use super::Tile;
use crate::model::NodeId;

pub(super) fn push_tile(out: &mut Vec<Tile>, id: NodeId, x: f64, y: f64, w: f64, h: f64) {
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
pub(super) fn worst(row: &[f64], side: f64) -> f64 {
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
