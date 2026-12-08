use std::path::Path;

use super::*;
use std::fs;

fn unique_temp_dir(tag: &str) -> PathBuf {
    let mut path = std::env::temp_dir();
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    path.push(format!("tessera-{tag}-{nanos}"));
    fs::create_dir_all(&path).unwrap();
    path
}

fn write(path: &Path, bytes: &[u8]) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, bytes).unwrap();
}

#[test]
fn scans_nested_directories() {
    let dir = unique_temp_dir("nested");
    write(&dir.join("a.txt"), b"12345");
    write(&dir.join("sub/b.bin"), &[7u8; 300]);
    write(&dir.join("sub/deep/c.dat"), &[3u8; 12]);

    let result = scan_blocking(ScanOptions::new(&dir), |_| {}).unwrap();
    assert_eq!(result.tree.total_size(), 5 + 300 + 12);
    assert_eq!(result.tree.total_files(), 3);
    assert_eq!(result.tree.total_dirs(), 3); // root + sub + deep

    let root = result.tree.root;
    let kids: Vec<&str> = result
        .tree
        .children(root)
        .iter()
        .map(|id| result.tree.node(*id).name.as_str())
        .collect();
    assert_eq!(kids, vec!["sub", "a.txt"]);

    fs::remove_dir_all(&dir).ok();
}

#[test]
fn live_progress_counts_each_directory_once() {
    let dir = unique_temp_dir("progress");
    write(&dir.join("sub/deep/a.txt"), b"x");
    let last_dirs = std::cell::Cell::new(0u64);
    let result = scan_blocking(ScanOptions::new(&dir), |progress| {
        last_dirs.set(progress.dirs);
    })
    .unwrap();
    assert_eq!(result.tree.total_dirs(), 3); // root + sub + deep
    assert_eq!(
        last_dirs.get(),
        result.tree.total_dirs(),
        "the live count must match the final tree"
    );
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn single_file_scan_is_supported() {
    let dir = unique_temp_dir("single");
    let file = dir.join("one.bin");
    write(&file, &[1u8; 64]);
    let result = scan_blocking(ScanOptions::new(&file), |_| {}).unwrap();
    assert_eq!(result.tree.total_size(), 64);
    assert_eq!(result.tree.node(result.tree.root).name, "one.bin");
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn depth_limit_stops_descent() {
    let dir = unique_temp_dir("depth");
    write(&dir.join("a/b/c/d.txt"), b"x");
    let mut opts = ScanOptions::new(&dir);
    opts.max_depth = Some(2);
    let result = scan_blocking(opts, |_| {}).unwrap();
    assert_eq!(result.tree.total_files(), 0);
    assert!(result.tree.total_dirs() >= 2);
    fs::remove_dir_all(&dir).ok();
}
