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
