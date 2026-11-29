//! Background disk scanner.
//!
//! Walks a directory tree, building the arena-based [`Tree`] in a worker thread
//! so the UI stays responsive, and reports live progress through atomics.
//!
//! Parallelism comes from recursive `rayon` splits over directory lists: sibling
//! folders are scanned concurrently, which keeps large trees fast without
//! spawning one task per directory.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crate::format::unix_now;
use crate::model::{extension_of, Category, Node, NodeId, Tree};

/// How many sibling directories are scanned sequentially before we split the
/// list in half and let rayon work on both halves.
const JOIN_SPLIT_MIN: usize = 4;
/// Deepest tree level at which we still split work. Deeper levels are usually
/// small, and keeping them sequential avoids task overhead.
const JOIN_MAX_DEPTH: u16 = 8;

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

struct Shared {
    nodes: Mutex<Vec<Node>>,
    bytes: AtomicU64,
    files: AtomicU64,
    dirs: AtomicU64,
    errors: AtomicU64,
    skipped_links: AtomicU64,
    cancel: AtomicBool,
    finished: AtomicBool,
    current: Mutex<String>,
    first_errors: Mutex<Vec<String>>,
    result: Mutex<Option<ScanResult>>,
    started: Instant,
}

impl Shared {
    fn cancelled(&self) -> bool {
        self.cancel.load(Ordering::Relaxed)
    }

    fn record_error(&self, path: &Path, err: &io::Error) {
        self.errors.fetch_add(1, Ordering::Relaxed);
        let mut list = self.first_errors.lock().unwrap();
        if list.len() < 12 {
            list.push(format!("{}: {}", path.display(), err));
        }
    }
}

struct Context {
    opts: ScanOptions,
    /// Device id of the scan root (Unix only).
    root_dev: u64,
}

/// A running scan. Dropping it does not stop the worker; call [`Scanner::cancel`].
pub struct Scanner {
    shared: Arc<Shared>,
    handle: Option<JoinHandle<()>>,
    pub root: PathBuf,
}

impl Scanner {
    pub fn start(opts: ScanOptions) -> io::Result<Self> {
        let meta = fs::metadata(&opts.root)?;
        if !meta.is_dir() && !meta.is_file() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "path is neither a directory nor a regular file",
            ));
        }
        let root_dev = device_id(&meta);
        let root = opts.root.clone();
        let threads = opts
            .threads
            .filter(|n| *n > 0)
            .unwrap_or_else(|| {
                std::thread::available_parallelism()
                    .map(|n| n.get())
                    .unwrap_or(4)
            })
            .min(64);
        let shared = Arc::new(Shared {
            nodes: Mutex::new(Vec::with_capacity(1024)),
            bytes: AtomicU64::new(0),
            files: AtomicU64::new(0),
            dirs: AtomicU64::new(0),
            errors: AtomicU64::new(0),
            skipped_links: AtomicU64::new(0),
            cancel: AtomicBool::new(false),
            finished: AtomicBool::new(false),
            current: Mutex::new(String::new()),
            first_errors: Mutex::new(Vec::new()),
            result: Mutex::new(None),
            started: Instant::now(),
        });

        let worker = shared.clone();
        let handle = std::thread::Builder::new()
            .name("spacehound-scan".into())
            .spawn(move || {
                let pool = rayon::ThreadPoolBuilder::new()
                    .num_threads(threads)
                    .thread_name(|i| format!("spacehound-{i}"))
                    .build();
                let result = match pool {
                    Ok(pool) => pool.install(|| run_scan(&worker, opts, root_dev)),
                    Err(err) => {
                        let elapsed = worker.started.elapsed();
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
                            errors: vec![format!("could not start thread pool: {err}")],
                        }
                    }
                };
                *worker.result.lock().unwrap() = Some(result);
                worker.finished.store(true, Ordering::SeqCst);
            })?;

        Ok(Self {
            shared,
            handle: Some(handle),
            root,
        })
    }

    pub fn snapshot(&self) -> Progress {
        Progress {
            bytes: self.shared.bytes.load(Ordering::Relaxed),
            files: self.shared.files.load(Ordering::Relaxed),
            dirs: self.shared.dirs.load(Ordering::Relaxed),
            errors: self.shared.errors.load(Ordering::Relaxed),
            skipped_links: self.shared.skipped_links.load(Ordering::Relaxed),
            current_dir: self.shared.current.lock().unwrap().clone(),
            elapsed: self.shared.started.elapsed(),
            finished: self.shared.finished.load(Ordering::Relaxed),
        }
    }

    pub fn cancel(&self) {
        self.shared.cancel.store(true, Ordering::Relaxed);
    }

    pub fn is_finished(&self) -> bool {
        self.shared.finished.load(Ordering::SeqCst)
    }

    /// Takes the finished result exactly once.
    pub fn take_result(&self) -> Option<ScanResult> {
        if !self.is_finished() {
            return None;
        }
        self.shared.result.lock().unwrap().take()
    }

    /// Waits for the worker thread, then returns the result.
    pub fn join(mut self) -> Option<ScanResult> {
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
        self.take_result()
    }
}

impl Drop for Scanner {
    fn drop(&mut self) {
        // Detach the worker; the UI may abandon a scan at any time.
        self.handle.take();
    }
}

/// Convenience wrapper used by the CLI.
pub fn scan_blocking(opts: ScanOptions, on_progress: impl Fn(&Progress)) -> io::Result<ScanResult> {
    let scanner = Scanner::start(opts)?;
    let mut last = Instant::now();
    loop {
        if scanner.is_finished() {
            break;
        }
        if last.elapsed() >= Duration::from_millis(150) {
            on_progress(&scanner.snapshot());
            last = Instant::now();
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    on_progress(&scanner.snapshot());
    scanner
        .join()
        .ok_or_else(|| io::Error::other("scan worker produced no result"))
}

fn run_scan(shared: &Shared, opts: ScanOptions, root_dev: u64) -> ScanResult {
    let started = shared.started;
    let root_path = opts.root.clone();
    let meta = fs::metadata(&root_path).ok();
    let is_dir = meta.as_ref().map(|m| m.is_dir()).unwrap_or(true);

    let root_id: NodeId;
    if is_dir {
        root_id = push_node(shared, Node::dir(root_path.display().to_string(), None, 0));
        shared.dirs.fetch_add(1, Ordering::Relaxed);
        let ctx = Context {
            opts: opts.clone(),
            root_dev,
        };
        scan_dir(shared, &root_path, root_id, 0, &ctx);
    } else {
        let size = meta.as_ref().map(|m| m.len()).unwrap_or(0);
        let name = root_path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| root_path.display().to_string());
        let category = Category::from_ext(&extension_of(&name));
        let mut node = Node::file(name, None, 0, size, category);
        if opts.streams {
            if let Ok((streams, stream_bytes)) = crate::ads::streams(&root_path) {
                node.streams = streams;
                node.stream_bytes = stream_bytes;
            }
        }
        root_id = push_node(shared, node);
        shared.bytes.fetch_add(size, Ordering::Relaxed);
        shared.files.fetch_add(1, Ordering::Relaxed);
    }

    let elapsed = started.elapsed();
    let cancelled = shared.cancelled();
    let mut nodes = std::mem::take(&mut *shared.nodes.lock().unwrap());
    if nodes.is_empty() {
        nodes.push(Node::dir(root_path.display().to_string(), None, 0));
    }
    let mut tree = Tree {
        nodes,
        root: root_id,
        root_path,
        scanned_at: unix_now(),
        elapsed_ms: elapsed.as_millis() as u64,
        cancelled,
        permission_errors: shared.errors.load(Ordering::Relaxed),
        skipped_links: shared.skipped_links.load(Ordering::Relaxed),
    };
    tree.finalize();
    ScanResult {
        tree,
        elapsed,
        errors: shared.first_errors.lock().unwrap().clone(),
    }
}

fn push_node(shared: &Shared, node: Node) -> NodeId {
    let mut nodes = shared.nodes.lock().unwrap();
    let id = nodes.len() as NodeId;
    nodes.push(node);
    id
}

fn scan_dir(shared: &Shared, path: &Path, dir_id: NodeId, depth: u16, ctx: &Context) {
    if shared.cancelled() {
        return;
    }

    let read = match fs::read_dir(path) {
        Ok(read) => read,
        Err(err) => {
            shared.record_error(path, &err);
            return;
        }
    };

    let mut subdirs: Vec<(String, PathBuf)> = Vec::new();
    let mut files: Vec<(String, u64, Category, u32, u64)> = Vec::new();
    let mut local_errors = 0u32;

    for entry in read {
        if shared.cancelled() {
            return;
        }
        let entry = match entry {
            Ok(entry) => entry,
            Err(_) => {
                local_errors += 1;
                continue;
            }
        };
        let name = entry.file_name().to_string_lossy().into_owned();
        if ctx.opts.skip_hidden && name.starts_with('.') {
            continue;
        }
        let file_type = match entry.file_type() {
            Ok(ft) => ft,
            Err(_) => {
                local_errors += 1;
                continue;
            }
        };
        if file_type.is_symlink() {
            // Never follow links: avoids cycles and double counting.
            shared.skipped_links.fetch_add(1, Ordering::Relaxed);
            continue;
        }
        if file_type.is_dir() {
            if let Some(max) = ctx.opts.max_depth {
                if depth.saturating_add(1) > max {
                    continue;
                }
            }
            if ctx.opts.one_file_system && depth > 0 && !same_device(&entry, ctx.root_dev) {
                continue;
            }
            subdirs.push((name, entry.path()));
        } else if file_type.is_file() {
            match entry.metadata() {
                Ok(meta) => {
                    let size = meta.len();
                    let category = Category::from_ext(&extension_of(&name));
                    let (streams, stream_bytes) = if ctx.opts.streams {
                        crate::ads::streams(&entry.path()).unwrap_or((0, 0))
                    } else {
                        (0, 0)
                    };
                    files.push((name, size, category, streams, stream_bytes));
                }
                Err(_) => local_errors += 1,
            }
        }
    }

    let mut children: Vec<(NodeId, PathBuf)> = Vec::with_capacity(subdirs.len());
    let child_ids: Vec<NodeId> = {
        let mut nodes = shared.nodes.lock().unwrap();
        let mut ids = Vec::with_capacity(subdirs.len() + files.len());
        for (name, path) in subdirs {
            let id = nodes.len() as NodeId;
            nodes.push(Node::dir(name, Some(dir_id), depth + 1));
            children.push((id, path));
            ids.push(id);
        }
        for (name, size, category, streams, stream_bytes) in files {
            let id = nodes.len() as NodeId;
            let mut node = Node::file(name, Some(dir_id), depth + 1, size, category);
            node.streams = streams;
            node.stream_bytes = stream_bytes;
            nodes.push(node);
            ids.push(id);
            shared.bytes.fetch_add(size, Ordering::Relaxed);
            shared.files.fetch_add(1, Ordering::Relaxed);
        }
        nodes[dir_id as usize].children = ids.clone();
        nodes[dir_id as usize].errors += local_errors;
        ids
    };
    drop(child_ids);

    shared.dirs.fetch_add(1, Ordering::Relaxed);
    if depth <= 3 {
        if let Ok(mut current) = shared.current.lock() {
            *current = path.display().to_string();
        }
    }

    scan_children(shared, &children, depth + 1, ctx);
}

fn scan_children(shared: &Shared, children: &[(NodeId, PathBuf)], depth: u16, ctx: &Context) {
    if shared.cancelled() || children.is_empty() {
        return;
    }
    if children.len() < JOIN_SPLIT_MIN || depth > JOIN_MAX_DEPTH {
        for (id, path) in children {
            scan_dir(shared, path, *id, depth, ctx);
        }
        return;
    }
    let mid = children.len() / 2;
    rayon::join(
        || scan_children(shared, &children[..mid], depth, ctx),
        || scan_children(shared, &children[mid..], depth, ctx),
    );
}

#[cfg(unix)]
fn device_id(meta: &fs::Metadata) -> u64 {
    use std::os::unix::fs::MetadataExt;
    meta.dev()
}

#[cfg(not(unix))]
fn device_id(_meta: &fs::Metadata) -> u64 {
    0
}

#[cfg(unix)]
fn same_device(entry: &fs::DirEntry, root_dev: u64) -> bool {
    use std::os::unix::fs::MetadataExt;
    match entry.metadata() {
        Ok(meta) => meta.dev() == root_dev,
        Err(_) => true,
    }
}

#[cfg(not(unix))]
fn same_device(_entry: &fs::DirEntry, _root_dev: u64) -> bool {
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn unique_temp_dir(tag: &str) -> PathBuf {
        let mut path = std::env::temp_dir();
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        path.push(format!("spacehound-{tag}-{nanos}"));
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
}
