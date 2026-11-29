use std::path::PathBuf;
use std::time::Duration;

use crate::model::Tree;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScanOptions {
    pub root: PathBuf,
    /// Do not cross filesystem boundaries (Unix; no-op elsewhere).
    pub one_file_system: bool,
    /// Stop descending after this depth (root = 0). `None` means unlimited.
    pub max_depth: Option<u16>,
    /// Skip entries whose name starts with a dot.
    pub skip_hidden: bool,
    /// Count NTFS alternate data streams (Windows only; extra syscalls per file).
    pub streams: bool,
    /// Worker threads; defaults to the number of logical CPUs.
    pub threads: Option<usize>,
}

impl ScanOptions {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self {
            root: root.into(),
            one_file_system: false,
            max_depth: None,
            skip_hidden: false,
            streams: false,
            threads: None,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Progress {
    pub bytes: u64,
    pub files: u64,
    pub dirs: u64,
    pub errors: u64,
    pub skipped_links: u64,
    pub current_dir: String,
    pub elapsed: Duration,
    pub finished: bool,
}

#[derive(Debug)]
pub struct ScanResult {
    pub tree: Tree,
    pub elapsed: Duration,
    pub errors: Vec<String>,
}
