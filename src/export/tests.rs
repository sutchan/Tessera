use super::csv::csv_field;
use super::*;
use crate::model::{Category, Node, Tree};
use std::path::PathBuf;

mod json;

fn sample_tree() -> Tree {
    let mut nodes = vec![
        Node::dir("C:\\demo", None, 0),
        Node::dir("media", Some(0), 1),
        Node::file("clip.mp4", Some(1), 2, 900, Category::Video),
        Node::file("notes.txt", Some(0), 1, 100, Category::Document),
    ];
    nodes[1].children = vec![2];
    nodes[0].children = vec![1, 3];
    let mut tree = Tree {
        nodes,
        root: 0,
        root_path: PathBuf::from("C:\\demo"),
        scanned_at: 42,
        elapsed_ms: 10,
        cancelled: false,
        permission_errors: 0,
        skipped_links: 0,
    };
    tree.finalize();
    tree
}

fn temp_file(name: &str) -> PathBuf {
    let mut path = std::env::temp_dir();
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    path.push(format!("tessera-export-{nanos}-{name}"));
    path
}

#[test]
fn csv_escapes_spreadsheet_formulas() {
    assert_eq!(csv_field("=1+1"), "'=1+1");
    assert_eq!(csv_field("-cmd"), "'-cmd");
    assert_eq!(csv_field("  =cmd"), "'  =cmd");
    assert_eq!(csv_field("\t@cmd"), "'\t@cmd");
    assert_eq!(csv_field("plain"), "plain");
    assert_eq!(csv_field("a,b"), "\"a,b\"");
}

#[test]
fn csv_lists_largest_first() {
    let tree = sample_tree();
    let path = temp_file("report.csv");
    let rows = write_csv(&tree, &path, None, 0).unwrap();
    assert_eq!(rows, 2);
    let text = std::fs::read_to_string(&path).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert!(lines[0].starts_with("path,type,bytes"));
    assert!(lines[1].contains("clip.mp4"));
    assert!(lines[2].contains("notes.txt"));
    std::fs::remove_file(&path).ok();
}

#[test]
fn text_report_mentions_top_items() {
    let tree = sample_tree();
    let report = text_report(&tree, 3);
    assert!(report.contains("Total size"));
    assert!(report.contains("clip.mp4"));
    assert!(report.contains("media/"));
}

#[test]
fn html_report_is_self_contained() {
    let tree = sample_tree();
    let path = temp_file("report.html");
    let bytes = write_html(&tree, &path, ExportOptions::default(), None).unwrap();
    assert!(bytes > 2000);
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.starts_with("<!DOCTYPE html>"));
    assert!(text.contains("<svg"));
    assert!(text.contains("clip.mp4"));
    assert!(text.contains("Tessera"));
    assert!(!text.contains("<script"));
    assert!(!text.contains("http://"));
    assert!(!text.contains("https://"));
    std::fs::remove_file(&path).ok();
}

#[test]
fn html_report_follows_filtered_sizes() {
    let tree = sample_tree();
    let path = temp_file("report-filtered.html");
    write_html(
        &tree,
        &path,
        ExportOptions::default(),
        Some(&[1000, 1000, 900, 0]),
    )
    .unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("过滤视图"));
    assert!(text.contains("1 / 2"));
    assert!(text.contains("clip.mp4"));
    assert!(!text.contains("notes.txt"));
    std::fs::remove_file(&path).ok();
}
