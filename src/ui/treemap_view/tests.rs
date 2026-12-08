use super::*;
use eframe::egui;
use std::path::PathBuf;
use std::time::Instant;
use tessera::model::{Category, Node, Tree};

mod file_root;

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
    let stats = layout(area, &input, &mut tiles);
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
    assert!(stats.drawn <= tiles.len());
    assert!(
        stats.omitted_nodes > 0 && stats.omitted_bytes > 0,
        "budget exhaustion should be reported"
    );
}
#[test]
fn single_huge_directory_respects_the_tile_budget() {
    let count = MAX_RECTS + 2000;
    let mut nodes = vec![Node::dir("root", None, 0)];
    let mut children = Vec::new();
    for index in 0..count {
        let id = nodes.len() as NodeId;
        nodes.push(Node::file(
            format!("file{index}.bin"),
            Some(0),
            1,
            (count - index) as u64,
            Category::Other,
        ));
        children.push(id);
    }
    nodes[0].children = children;
    let mut tree = Tree {
        nodes,
        root: 0,
        root_path: PathBuf::from("huge"),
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
        depth_limit: 1,
        tags: &tags,
        tag_hits: &[],
    };
    let mut tiles = Vec::new();
    let area = Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1200.0, 700.0));
    let stats = layout(area, &input, &mut tiles);
    assert!(
        tiles.len() <= MAX_RECTS,
        "layout allocated {} tiles for {} children",
        tiles.len(),
        count
    );
    assert_eq!(stats.omitted_nodes, (count - MAX_RECTS) as u64);
}

#[test]
fn all_children_participate_beyond_120() {
    let count = 200usize;
    let mut nodes = vec![Node::dir("root", None, 0)];
    let mut children = Vec::new();
    for index in 0..count {
        let id = nodes.len() as NodeId;
        nodes.push(Node::file(
            format!("file{index}.bin"),
            Some(0),
            1,
            index as u64 + 1,
            Category::Other,
        ));
        children.push(id);
    }
    nodes[0].children = children;
    let mut tree = Tree {
        nodes,
        root: 0,
        root_path: PathBuf::from("many"),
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
        depth_limit: 1,
        tags: &tags,
        tag_hits: &[],
    };
    let mut tiles = Vec::new();
    let area = Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1200.0, 700.0));
    let stats = layout(area, &input, &mut tiles);
    assert_eq!(stats.omitted_nodes, 0);
    assert_eq!(tiles.len(), count);
}
