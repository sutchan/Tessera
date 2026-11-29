use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

#[cfg(unix)]
pub(super) fn device_id(meta: &fs::Metadata) -> u64 {
    use std::os::unix::fs::MetadataExt;
    meta.dev()
}

#[cfg(not(unix))]
pub(super) fn device_id(_meta: &fs::Metadata) -> u64 {
    0
}

#[cfg(unix)]
pub(super) fn same_device(entry: &fs::DirEntry, root_dev: u64) -> bool {
    use std::os::unix::fs::MetadataExt;
    match entry.metadata() {
        Ok(meta) => meta.dev() == root_dev,
        Err(_) => true,
    }
}

#[cfg(not(unix))]
pub(super) fn same_device(_entry: &fs::DirEntry, _root_dev: u64) -> bool {
    true
}

/// Parallel pre-count of files, used to decide whether to show a determinate
/// progress bar. Optional: the UI works fine without it.
pub fn count_entries(root: &Path) -> u64 {
    fn walk(path: &Path, counter: &AtomicU64) {
        let read = match fs::read_dir(path) {
            Ok(read) => read,
            Err(_) => return,
        };
        let entries: Vec<_> = read.filter_map(|e| e.ok()).collect();
        counter.fetch_add(entries.len() as u64, Ordering::Relaxed);
        for entry in entries {
            if let Ok(ft) = entry.file_type() {
                if ft.is_dir() && !ft.is_symlink() {
                    walk(&entry.path(), counter);
                }
            }
        }
    }
    let counter = AtomicU64::new(0);
    walk(root, &counter);
    counter.load(Ordering::Relaxed)
}
