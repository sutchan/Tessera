use crate::model::Category;

use super::*;
use crate::model::Node;

fn sample() -> Tree {
    let mut nodes = vec![
        Node::dir("C:\\demo", None, 0),
        Node::dir("media", Some(0), 1),
        Node::file("clip.mp4", Some(1), 2, 900, Category::Video),
    ];
    nodes[1].children = vec![2];
    nodes[0].children = vec![1];
    nodes[2].streams = 1;
    nodes[2].stream_bytes = 4096;
    let mut tree = Tree {
        nodes,
        root: 0,
        root_path: PathBuf::from("C:\\demo"),
        scanned_at: 42,
        elapsed_ms: 10,
        cancelled: false,
        permission_errors: 1,
        skipped_links: 2,
    };
    tree.finalize();
    tree
}

#[test]
fn snapshot_roundtrip_preserves_the_tree() {
    let dir = std::env::temp_dir();
    let path = dir.join(format!(
        "spacehound-cache-{}.shc",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let tree = sample();
    let bytes = save(&tree, &path).unwrap();
    assert!(bytes > 16);
    let loaded = load(&path).unwrap();
    assert_eq!(loaded.root_path, tree.root_path);
    assert_eq!(loaded.total_size(), tree.total_size());
    assert_eq!(loaded.total_files(), 1);
    assert_eq!(loaded.total_stream_bytes(), 4096);
    assert_eq!(loaded.permission_errors, 1);
    assert_eq!(loaded.node(loaded.root).children, vec![1]);
    assert_eq!(loaded.node(1).children, vec![2]);
    assert!(!path.with_extension("shc.tmp").exists());
    std::fs::remove_file(&path).ok();
}

#[test]
fn oversized_headers_are_rejected_without_allocating() {
    let path = std::env::temp_dir().join(format!(
        "spacehound-cache-count-{}.shc",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let mut bytes = Vec::new();
    bytes.extend_from_slice(MAGIC);
    bytes.extend_from_slice(&VERSION.to_le_bytes());
    bytes.extend_from_slice(&0u32.to_le_bytes()); // root
    bytes.extend_from_slice(&0u32.to_le_bytes()); // root path length
    bytes.extend_from_slice(&0u64.to_le_bytes()); // scanned_at
    bytes.extend_from_slice(&0u64.to_le_bytes()); // elapsed_ms
    bytes.push(0); // cancelled
    bytes.extend_from_slice(&0u64.to_le_bytes()); // permission errors
    bytes.extend_from_slice(&0u64.to_le_bytes()); // skipped links
    bytes.extend_from_slice(&1_000_000u32.to_le_bytes()); // impossible count
    std::fs::write(&path, bytes).unwrap();
    assert!(load(&path).is_err());
    std::fs::remove_file(&path).ok();
}

#[test]
fn foreign_files_are_rejected() {
    let dir = std::env::temp_dir();
    let path = dir.join(format!(
        "spacehound-cache-bad-{}.shc",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::write(&path, b"not a snapshot").unwrap();
    assert!(load(&path).is_err());
    std::fs::remove_file(&path).ok();
}
