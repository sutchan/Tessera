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

use crate::model::{Category, Node, NodeKind, Tree};

const MAGIC: &[u8; 4] = b"SHC1";
const VERSION: u32 = 1;
/// Refuse absurd node counts so a corrupted header cannot allocate gigabytes.
const MAX_NODES: u32 = 100_000_000;

/// Where the most recent scan is kept between sessions.
pub fn default_path() -> PathBuf {
    crate::tags::config_dir().join("last-scan.shc")
}

pub fn save(tree: &Tree, path: &Path) -> io::Result<u64> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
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
    if count > MAX_NODES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "snapshot claims too many nodes",
        ));
    }

    let mut nodes: Vec<Node> = Vec::with_capacity(count as usize);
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

fn category_index(category: Category) -> u8 {
    Category::ALL
        .iter()
        .position(|c| *c == category)
        .unwrap_or(Category::ALL.len() - 1) as u8
}

fn category_from_index(index: u8) -> Category {
    Category::ALL
        .get(index as usize)
        .copied()
        .unwrap_or(Category::Other)
}

fn write_u32<W: Write>(out: &mut W, value: u32) -> io::Result<()> {
    out.write_all(&value.to_le_bytes())
}

fn write_u64<W: Write>(out: &mut W, value: u64) -> io::Result<()> {
    out.write_all(&value.to_le_bytes())
}

fn write_string<W: Write>(out: &mut W, value: &str) -> io::Result<()> {
    write_u32(out, value.len() as u32)?;
    out.write_all(value.as_bytes())
}

fn read_u16<R: Read>(input: &mut R) -> io::Result<u16> {
    let mut bytes = [0u8; 2];
    input.read_exact(&mut bytes)?;
    Ok(u16::from_le_bytes(bytes))
}

fn read_u32<R: Read>(input: &mut R) -> io::Result<u32> {
    let mut bytes = [0u8; 4];
    input.read_exact(&mut bytes)?;
    Ok(u32::from_le_bytes(bytes))
}

fn read_i32<R: Read>(input: &mut R) -> io::Result<i32> {
    let mut bytes = [0u8; 4];
    input.read_exact(&mut bytes)?;
    Ok(i32::from_le_bytes(bytes))
}

fn read_u64<R: Read>(input: &mut R) -> io::Result<u64> {
    let mut bytes = [0u8; 8];
    input.read_exact(&mut bytes)?;
    Ok(u64::from_le_bytes(bytes))
}

fn read_string<R: Read>(input: &mut R) -> io::Result<String> {
    let len = read_u32(input)? as usize;
    let mut bytes = vec![0u8; len];
    input.read_exact(&mut bytes)?;
    String::from_utf8(bytes)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "snapshot name is not UTF-8"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Node;

    fn sample() -> Tree {
        let mut nodes = vec![
            Node::dir("C:\\demo", None, 0),
            Node::dir("media", Some(0), 1),
            Node::file("clip.mp4", Some(1), 2, 900, Category::Video),
        ];
        nodes[1].children = vec![2];
        nodes[0].children = vec![1];
        nodes[2].streams = 1;
        nodes[2].stream_bytes = 4096;
        let mut tree = Tree {
            nodes,
            root: 0,
            root_path: PathBuf::from("C:\\demo"),
            scanned_at: 42,
            elapsed_ms: 10,
            cancelled: false,
            permission_errors: 1,
            skipped_links: 2,
        };
        tree.finalize();
        tree
    }

    #[test]
    fn snapshot_roundtrip_preserves_the_tree() {
        let dir = std::env::temp_dir();
        let path = dir.join(format!(
            "spacehound-cache-{}.shc",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let tree = sample();
        let bytes = save(&tree, &path).unwrap();
        assert!(bytes > 16);
        let loaded = load(&path).unwrap();
        assert_eq!(loaded.root_path, tree.root_path);
        assert_eq!(loaded.total_size(), tree.total_size());
        assert_eq!(loaded.total_files(), 1);
        assert_eq!(loaded.total_stream_bytes(), 4096);
        assert_eq!(loaded.permission_errors, 1);
        assert_eq!(loaded.node(loaded.root).children, vec![1]);
        assert_eq!(loaded.node(1).children, vec![2]);
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn foreign_files_are_rejected() {
        let dir = std::env::temp_dir();
        let path = dir.join(format!(
            "spacehound-cache-bad-{}.shc",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::write(&path, b"not a snapshot").unwrap();
        assert!(load(&path).is_err());
        std::fs::remove_file(&path).ok();
    }
}
