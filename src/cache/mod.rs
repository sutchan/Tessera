//! Snapshot cache: persist a finished scan so the next launch can show it
//! without walking the disk again.
//!
//! The format is a small little-endian binary stream rather than JSON: a
//! million-node tree would be several hundred megabytes as text, and loading
//! it back should stay in the tens of milliseconds.
//!
//! Snapshots are a convenience, not a substitute for a scan: file contents can
//! change without touching directory timestamps, so the UI labels a restored
//! tree as a snapshot and keeps "Rescan" one click away.

use std::fs::File;
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};

use crate::model::{Node, NodeKind, Tree};

const MAGIC: &[u8; 4] = b"SHC1";
const VERSION: u32 = 1;
/// Refuse absurd node counts so a corrupted header cannot allocate gigabytes.
const MAX_NODES: u32 = 20_000_000;
/// One node on disk is at least 60 bytes (fixed fields + empty name length).
const MIN_NODE_BYTES: u64 = 60;
/// Names are file-system names, not arbitrary blobs. Root paths can be longer
/// than a single component, so allow up to 64 KiB.
const MAX_NAME_BYTES: usize = 65_536;

/// Where the most recent scan is kept between sessions.
pub fn default_path() -> PathBuf {
    crate::tags::config_dir().join("last-scan.shc")
}

/// Writes through a sibling temp file and renames it into place, so a crash
/// cannot truncate the previous snapshot mid-stream.
pub fn save(tree: &Tree, path: &Path) -> io::Result<u64> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("shc.tmp");
    let bytes = save_to(tree, &tmp)?;
    if let Err(err) = std::fs::rename(&tmp, path) {
        // Windows can refuse to replace an existing file in rare cases; retry
        // once after removing the old snapshot rather than losing the new one.
        if std::fs::remove_file(path).is_ok() {
            std::fs::rename(&tmp, path)?;
        } else {
            let _ = std::fs::remove_file(&tmp);
            return Err(err);
        }
    }
    Ok(bytes)
}

fn save_to(tree: &Tree, path: &Path) -> io::Result<u64> {
    let mut out = BufWriter::new(File::create(path)?);
    out.write_all(MAGIC)?;
    write_u32(&mut out, VERSION)?;
    write_u32(&mut out, tree.root)?;
    write_string(&mut out, &tree.root_path.to_string_lossy())?;
    write_u64(&mut out, tree.scanned_at)?;
    write_u64(&mut out, tree.elapsed_ms)?;
    out.write_all(&[u8::from(tree.cancelled)])?;
    write_u64(&mut out, tree.permission_errors)?;
    write_u64(&mut out, tree.skipped_links)?;
    write_u32(&mut out, tree.nodes.len() as u32)?;

    for node in &tree.nodes {
        let parent = node.parent.map(|id| id as i32).unwrap_or(-1);
        out.write_all(&parent.to_le_bytes())?;
        out.write_all(&[u8::from(node.kind == NodeKind::Dir)])?;
        out.write_all(&[category_index(node.category)])?;
        out.write_all(&node.depth.to_le_bytes())?;
        write_u64(&mut out, node.size)?;
        write_u64(&mut out, node.own_size)?;
        write_u64(&mut out, node.files)?;
        write_u64(&mut out, node.dirs)?;
        write_u32(&mut out, node.errors)?;
        write_u32(&mut out, node.streams)?;
        write_u64(&mut out, node.stream_bytes)?;
        write_string(&mut out, &node.name)?;
    }
    out.flush()?;
    Ok(std::fs::metadata(path).map(|m| m.len()).unwrap_or(0))
}

pub fn load(path: &Path) -> io::Result<Tree> {
    let file_len = std::fs::metadata(path)?.len();
    let mut input = BufReader::new(File::open(path)?);
    let mut magic = [0u8; 4];
    input.read_exact(&mut magic)?;
    if &magic != MAGIC {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "not a SpaceHound snapshot",
        ));
    }
    if read_u32(&mut input)? != VERSION {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "snapshot version is not supported",
        ));
    }
    let root = read_u32(&mut input)?;
    let root_path = PathBuf::from(read_string(&mut input)?);
    let scanned_at = read_u64(&mut input)?;
    let elapsed_ms = read_u64(&mut input)?;
    let mut cancelled = [0u8; 1];
    input.read_exact(&mut cancelled)?;
    let permission_errors = read_u64(&mut input)?;
    let skipped_links = read_u64(&mut input)?;
    let count = read_u32(&mut input)?;
    let max_by_len = file_len.saturating_sub(49) / MIN_NODE_BYTES;
    if count > MAX_NODES || u64::from(count) > max_by_len {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "snapshot claims more nodes than its file can hold",
        ));
    }

    let mut nodes: Vec<Node> = Vec::with_capacity((count as usize).min(1_000_000));
    for index in 0..count {
        let parent = read_i32(&mut input)?;
        let parent = if parent < 0 {
            None
        } else if (parent as u32) < index {
            Some(parent as u32)
        } else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "snapshot parent is out of order",
            ));
        };
        let mut kind = [0u8; 1];
        input.read_exact(&mut kind)?;
        let mut category = [0u8; 1];
        input.read_exact(&mut category)?;
        let depth = read_u16(&mut input)?;
        let size = read_u64(&mut input)?;
        let own_size = read_u64(&mut input)?;
        let files = read_u64(&mut input)?;
        let dirs = read_u64(&mut input)?;
        let errors = read_u32(&mut input)?;
        let streams = read_u32(&mut input)?;
        let stream_bytes = read_u64(&mut input)?;
        let name = read_string(&mut input)?;

        let mut node = Node::dir(name, parent, depth);
        node.kind = if kind[0] != 0 {
            NodeKind::Dir
        } else {
            NodeKind::File
        };
        node.category = category_from_index(category[0]);
        node.size = size;
        node.own_size = own_size;
        node.files = files;
        node.dirs = dirs;
        node.errors = errors;
        node.streams = streams;
        node.stream_bytes = stream_bytes;
        nodes.push(node);
    }
    for index in 0..nodes.len() {
        if let Some(parent) = nodes[index].parent {
            nodes[parent as usize].children.push(index as u32);
        }
    }

    let mut tree = Tree {
        nodes,
        root,
        root_path,
        scanned_at,
        elapsed_ms,
        cancelled: cancelled[0] != 0,
        permission_errors,
        skipped_links,
    };
    if tree.root as usize >= tree.nodes.len() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "snapshot root is missing",
        ));
    }
    tree.sort();
    Ok(tree)
}

mod codec;
use codec::*;

#[cfg(test)]
mod tests;
