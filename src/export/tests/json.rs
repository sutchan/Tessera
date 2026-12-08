//! JSON export tests kept in a child module so `tests.rs` stays under 200 lines.

use super::{sample_tree, temp_file};
use crate::export::{write_json, ExportOptions};
use crate::model::{Node, Tree};
use std::path::PathBuf;

#[test]
fn json_contains_summary_and_tree() {
    let tree = sample_tree();
    let path = temp_file("report.json");
    let bytes = write_json(&tree, &path, ExportOptions::default()).unwrap();
    assert!(bytes > 100);
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("\"total_bytes\": 1000"));
    assert!(text.contains("\"tool\": \"tessera\""));
    assert!(text.contains("clip.mp4"));
    assert!(text.contains("C:\\\\demo") || text.contains("C:\\demo"));
    std::fs::remove_file(&path).ok();
}

#[test]
fn json_is_strictly_parseable() {
    let tree = sample_tree();
    let path = temp_file("strict.json");
    write_json(&tree, &path, ExportOptions::default()).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    let value: serde_json::Value = serde_json::from_str(&text).expect("valid JSON");
    let children = value["tree"]["children"]
        .as_array()
        .expect("directory children array");
    assert_eq!(children.len(), 2);
    assert!(children[1].get("children").is_none());

    // A file used as scan root must not end with a dangling comma either.
    let mut nodes = vec![Node::file(
        "solo.bin",
        None,
        0,
        7,
        crate::model::Category::Other,
    )];
    nodes[0].parent = None;
    let file_tree = Tree {
        nodes,
        root: 0,
        root_path: PathBuf::from("solo.bin"),
        scanned_at: 1,
        elapsed_ms: 1,
        cancelled: false,
        permission_errors: 0,
        skipped_links: 0,
    };
    let file_path = temp_file("strict-file.json");
    write_json(&file_tree, &file_path, ExportOptions::default()).unwrap();
    let text = std::fs::read_to_string(&file_path).unwrap();
    serde_json::from_str::<serde_json::Value>(&text).expect("single-file JSON");
    std::fs::remove_file(&path).ok();
    std::fs::remove_file(&file_path).ok();
}

#[test]
fn json_honours_depth_and_min_size() {
    let tree = sample_tree();
    let path = temp_file("report-depth.json");
    write_json(
        &tree,
        &path,
        ExportOptions {
            max_depth: Some(1),
            min_size: 500,
        },
    )
    .unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("media"));
    assert!(!text.contains("clip.mp4"));
    assert!(!text.contains("notes.txt"));
    std::fs::remove_file(&path).ok();
}

#[test]
fn json_keeps_root_object_when_min_size_excludes_it() {
    let mut tree = Tree {
        nodes: vec![Node::dir("empty", None, 0)],
        root: 0,
        root_path: PathBuf::from("empty"),
        scanned_at: 1,
        elapsed_ms: 1,
        cancelled: false,
        permission_errors: 0,
        skipped_links: 0,
    };
    tree.finalize();
    let path = temp_file("root-min.json");
    write_json(
        &tree,
        &path,
        ExportOptions {
            max_depth: None,
            min_size: 1024,
        },
    )
    .unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    let value: serde_json::Value = serde_json::from_str(&text).expect("valid JSON");
    assert!(
        value["tree"].is_object(),
        "the root must not collapse to null"
    );
    assert_eq!(value["tree"]["bytes"], 0);
    assert_eq!(value["tree"]["children"].as_array().unwrap().len(), 0);
    std::fs::remove_file(&path).ok();
}
