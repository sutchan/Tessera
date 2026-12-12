use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::Instant;

use crate::format::unix_now;
use crate::model::{Node, Tree};

use super::{lock, ScanOptions, ScanResult};

/// How many recent permission/IO errors the UI keeps for display; the full
/// count is still tracked separately so totals stay accurate.
const MAX_RECORDED_ERRORS: usize = 12;

pub(super) struct Shared {
    pub(super) nodes: Mutex<Vec<Node>>,
    pub(super) bytes: AtomicU64,
    pub(super) files: AtomicU64,
    pub(super) dirs: AtomicU64,
    pub(super) errors: AtomicU64,
    pub(super) skipped_links: AtomicU64,
    pub(super) cancel: AtomicBool,
    pub(super) finished: AtomicBool,
    pub(super) current: Mutex<String>,
    pub(super) first_errors: Mutex<Vec<String>>,
    pub(super) result: Mutex<Option<ScanResult>>,
    pub(super) started: Instant,
}

impl Shared {
    pub(super) fn cancelled(&self) -> bool {
        self.cancel.load(Ordering::Relaxed)
    }

    pub(super) fn record_error(&self, path: &Path, err: &io::Error) {
        self.errors.fetch_add(1, Ordering::Relaxed);
        let mut list = lock(&self.first_errors);
        if list.len() < MAX_RECORDED_ERRORS {
            list.push(format!("{}: {}", path.display(), err));
        }
    }
}

pub(super) fn failure_result(shared: &Shared, message: String) -> ScanResult {
    let elapsed = shared.started.elapsed();
    ScanResult {
        tree: Tree {
            nodes: vec![Node::dir("scan error", None, 0)],
            root: 0,
            root_path: PathBuf::from("."),
            scanned_at: unix_now(),
            elapsed_ms: elapsed.as_millis() as u64,
            cancelled: false,
            permission_errors: 0,
            skipped_links: 0,
        },
        elapsed,
        errors: vec![message],
    }
}

pub(super) struct Context {
    pub(super) opts: ScanOptions,
    /// Device id of the scan root (Unix only).
    pub(super) root_dev: u64,
}
