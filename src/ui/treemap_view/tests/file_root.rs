//! Regression: a file used as the scan root must still produce one tile.

use super::super::{layout, Input, TagSet};
use eframe::egui;
use eframe::egui::Rect;
use std::path::PathBuf;
use tessera::model::{Category, Node, Tree};

#[test]
fn file_root_gets_one_full_canvas_tile() {
    let nodes = vec![Node::file("solo.bin", None, 0, 42, Category::Other)];
    let mut tree = Tree {
        nodes,
        root: 0,
        root_path: PathBuf::from("solo.bin"),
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
    let area = Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(400.0, 200.0));
    let mut tiles = Vec::new();
    let stats = layout(area, &input, &mut tiles);
    assert_eq!(stats.drawn, 1);
    assert_eq!(tiles.len(), 1);
    assert_eq!(tiles[0].id, 0);
    assert_eq!(tiles[0].rect, area);
    assert!(!tiles[0].exhausted);
}
