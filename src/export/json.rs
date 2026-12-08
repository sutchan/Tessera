use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::Path;

use crate::format::human_size;
use crate::model::{NodeId, NodeKind, Tree};

use super::ExportOptions;

/// Writes a structured JSON report. Returns the number of bytes written.
pub fn write_json(tree: &Tree, path: &Path, opts: ExportOptions) -> io::Result<u64> {
    let file = File::create(path)?;
    let mut out = BufWriter::new(file);
    writeln!(out, "{{")?;
    writeln!(out, "  \"tool\": \"tessera\",")?;
    writeln!(out, "  \"version\": \"{}\",", env!("CARGO_PKG_VERSION"))?;
    writeln!(
        out,
        "  \"root\": {},",
        json_string(&tree.root_path.to_string_lossy())
    )?;
    writeln!(out, "  \"scanned_at\": {},", tree.scanned_at)?;
    writeln!(out, "  \"scanned_at_note\": \"unix seconds\",")?;
    writeln!(out, "  \"elapsed_ms\": {},", tree.elapsed_ms)?;
    writeln!(out, "  \"cancelled\": {},", tree.cancelled)?;
    writeln!(out, "  \"permission_errors\": {},", tree.permission_errors)?;
    writeln!(out, "  \"skipped_symlinks\": {},", tree.skipped_links)?;
    writeln!(out, "  \"ads_streams\": {},", tree.total_streams())?;
    writeln!(out, "  \"ads_bytes\": {},", tree.total_stream_bytes())?;
    writeln!(out, "  \"total_bytes\": {},", tree.total_size())?;
    writeln!(out, "  \"total_files\": {},", tree.total_files())?;
    writeln!(out, "  \"total_dirs\": {},", tree.total_dirs())?;
    writeln!(out, "  \"tree\":")?;
    write_node_json(&mut out, tree, tree.root, 0, opts, true)?;
    writeln!(out)?;
    writeln!(out, "}}")?;
    out.flush()?;
    let bytes = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    Ok(bytes)
}

fn write_node_json<W: Write>(
    out: &mut W,
    tree: &Tree,
    id: NodeId,
    depth: u16,
    opts: ExportOptions,
    is_root: bool,
) -> io::Result<()> {
    let node = tree.node(id);
    // `--min-size` trims the export view below the scan root. The root itself
    // is the document's anchor, so it stays an object even when its own size is
    // under the threshold; otherwise `tree` would become `null`.
    if !is_root && node.size < opts.min_size {
        write!(out, "null")?;
        return Ok(());
    }
    write!(out, "{{")?;
    write!(out, "\"name\": {},", json_string(&node.name))?;
    write!(
        out,
        "\"type\": \"{}\",",
        match node.kind {
            NodeKind::Dir => "dir",
            NodeKind::File => "file",
        }
    )?;
    write!(out, "\"bytes\": {},", node.size)?;
    write!(out, "\"size\": {},", json_string(&human_size(node.size)))?;
    write!(out, "\"files\": {},", node.files)?;
    write!(out, "\"dirs\": {}", node.dirs)?;
    if node.streams > 0 {
        write!(
            out,
            ", \"ads_streams\": {}, \"ads_bytes\": {}",
            node.streams, node.stream_bytes
        )?;
    }
    if node.is_dir() {
        write!(out, ", \"children\": [")?;
        if opts.max_depth.map(|max| depth >= max).unwrap_or(false) {
            write!(out, "]")?;
        } else {
            let mut first = true;
            for child in tree.children(id) {
                if tree.node(*child).size < opts.min_size {
                    continue;
                }
                if !first {
                    write!(out, ",")?;
                }
                first = false;
                writeln!(out)?;
                write!(out, "  ")?;
                write_node_json(out, tree, *child, depth + 1, opts, false)?;
            }
            if !first {
                writeln!(out)?;
            }
            write!(out, "]")?;
        }
    }
    write!(out, "}}")?;
    Ok(())
}

/// Escapes one UTF-8 string for a JSON document.
fn json_string(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}
