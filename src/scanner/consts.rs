//! Scanner policy constants shared by the worker setup and the directory walk.

/// How many sibling directories are scanned sequentially before we split work.
pub(super) const JOIN_SPLIT_MIN: usize = 4;

/// Deepest tree level at which we still split work. Deeper levels are usually
/// small, and keeping them sequential avoids task overhead.
pub(super) const JOIN_MAX_DEPTH: u16 = 8;

/// Hard cap on worker threads regardless of reported parallelism.
pub(super) const MAX_THREADS: usize = 64;

/// Used only when the OS reports no usable parallelism.
pub(super) const FALLBACK_PARALLELISM: usize = 4;
