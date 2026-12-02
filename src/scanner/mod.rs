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
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// Locks shared state even if a worker panicked earlier: recovering the
/// poisoned guard is preferable to cascading panics in the UI and CLI.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// How many sibling directories are scanned sequentially before we split work.
const JOIN_SPLIT_MIN: usize = 4;
/// Deepest tree level at which we still split work. Deeper levels are usually
/// small, and keeping them sequential avoids task overhead.
const JOIN_MAX_DEPTH: u16 = 8;
mod options;
mod platform;
mod preview;
mod run;
mod state;
mod walk;

pub use options::{Progress, ScanOptions, ScanResult};
use platform::device_id;
use run::run_scan;
use state::{failure_result, Shared};

/// A running scan. Dropping it does not stop the worker; call [`Scanner::cancel`].
pub struct Scanner {
    shared: Arc<Shared>,
    handle: Option<JoinHandle<()>>,
    pub root: PathBuf,
}

impl Scanner {
    pub fn start(opts: ScanOptions) -> io::Result<Self> {
        let meta = fs::symlink_metadata(&opts.root)?;
        if meta.file_type().is_symlink() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "scan root is a symbolic link; links are never followed",
            ));
        }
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
            .name("tessera-scan".into())
            .spawn(move || {
                let run = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    let pool = rayon::ThreadPoolBuilder::new()
                        .num_threads(threads)
                        .thread_name(|i| format!("tessera-{i}"))
                        .build();
                    match pool {
                        Ok(pool) => pool.install(|| run_scan(&worker, opts, root_dev)),
                        Err(err) => {
                            failure_result(&worker, format!("could not start thread pool: {err}"))
                        }
                    }
                }));
                let result = match run {
                    Ok(result) => result,
                    Err(_) => failure_result(
                        &worker,
                        "scanner thread panicked; no partial result is available".to_string(),
                    ),
                };
                *lock(&worker.result) = Some(result);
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
            current_dir: lock(&self.shared.current).clone(),
            elapsed: self.shared.started.elapsed(),
            finished: self.shared.finished.load(Ordering::Relaxed),
        }
    }

    /// A shallow tree that can be drawn while the worker is still scanning.
    /// Only the first few levels are individual nodes; deeper bytes are folded
    /// into their visible ancestors so the totals still grow live.
    pub fn preview(&self) -> Option<crate::model::Tree> {
        preview::build(&self.shared, &self.root)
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
        lock(&self.shared.result).take()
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

#[cfg(test)]
mod tests;
