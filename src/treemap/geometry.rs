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

/// Worst aspect ratio of a row, given its precomputed sum/max/min and the
/// length of the side it is laid along. Keeping the aggregates incremental
/// avoids cloning and rescanning the row for every candidate.
pub(super) fn worst_stats(sum: f64, max: f64, min: f64, side: f64) -> f64 {
    if sum <= 0.0 || side <= 0.0 || min <= 0.0 {
        return f64::INFINITY;
    }
    (side * side * max / (sum * sum)).max((sum * sum) / (side * side * min))
}
