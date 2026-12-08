use std::fs;
use std::sync::atomic::Ordering;

use crate::format::unix_now;
use crate::model::{extension_of, Category, Node, NodeId, Tree};

use super::state::Context;
use super::walk::scan_dir;
use super::{lock, ScanOptions, ScanResult, Shared};

pub(super) fn run_scan(shared: &Shared, opts: ScanOptions, root_dev: u64) -> ScanResult {
    let started = shared.started;
    let root_path = opts.root.clone();
    let meta = match fs::symlink_metadata(&root_path) {
        Ok(meta) => meta,
        Err(err) => {
            return super::state::failure_result(
                shared,
                format!("cannot read {}: {err}", root_path.display()),
            );
        }
    };
    if meta.file_type().is_symlink() {
        return super::state::failure_result(
            shared,
            format!(
                "{} is a symbolic link; links are never followed",
                root_path.display()
            ),
        );
    }
    let is_dir = meta.is_dir();

    let root_id: NodeId;
    if is_dir {
        root_id = push_node(shared, Node::dir(root_path.display().to_string(), None, 0));
        // `scan_dir` counts every visited directory, including the root. Adding
        // the root here too made the live folder count permanently one too high.
        let ctx = Context {
            opts: opts.clone(),
            root_dev,
        };
        scan_dir(shared, &root_path, root_id, 0, &ctx);
    } else {
        let size = meta.len();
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
    let mut nodes = std::mem::take(&mut *lock(&shared.nodes));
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
        errors: lock(&shared.first_errors).clone(),
    }
}

pub(super) fn push_node(shared: &Shared, node: Node) -> NodeId {
    let mut nodes = lock(&shared.nodes);
    let id = nodes.len() as NodeId;
    nodes.push(node);
    id
}
