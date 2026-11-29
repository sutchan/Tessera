//! Report writers. Deliberately dependency-free: JSON and CSV are produced by
//! small streaming writers so a multi-million file tree does not have to be
//! copied into memory just to export it.

use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::Path;

use crate::format::{human_size, percent};
use crate::model::{extension_of, NodeId, NodeKind, Tree};

#[derive(Clone, Copy, Debug, Default)]
pub struct ExportOptions {
    pub max_depth: Option<u16>,
    pub min_size: u64,
}

/// Writes a structured JSON report. Returns the number of bytes written.
pub fn write_json(tree: &Tree, path: &Path, opts: ExportOptions) -> io::Result<u64> {
    let file = File::create(path)?;
    let mut out = BufWriter::new(file);
    writeln!(out, "{{")?;
    writeln!(out, "  \"tool\": \"spacehound\",")?;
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
    writeln!(out, "  \"total_bytes\": {},", tree.total_size())?;
    writeln!(out, "  \"total_files\": {},", tree.total_files())?;
    writeln!(out, "  \"total_dirs\": {},", tree.total_dirs())?;
    writeln!(out, "  \"tree\":")?;
    write_node_json(&mut out, tree, tree.root, 0, opts)?;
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
) -> io::Result<()> {
    let node = tree.node(id);
    if node.size < opts.min_size {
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
    write!(out, "\"dirs\": {},", node.dirs)?;
    if node.is_dir() {
        write!(out, "\"children\": [")?;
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
                write_node_json(out, tree, *child, depth + 1, opts)?;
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

/// Writes one row per file, largest first. Returns the number of rows.
pub fn write_csv(
    tree: &Tree,
    path: &Path,
    limit: Option<usize>,
    min_size: u64,
) -> io::Result<usize> {
    let file = File::create(path)?;
    let mut out = BufWriter::new(file);
    writeln!(
        out,
        "path,type,bytes,size,extension,category,percent_of_root"
    )?;

    let mut files: Vec<NodeId> = match limit {
        Some(n) if n > 0 => tree.largest_files(n),
        _ => {
            let mut all: Vec<NodeId> = tree
                .nodes
                .iter()
                .enumerate()
                .filter(|(_, node)| node.kind == NodeKind::File && node.size >= min_size)
                .map(|(idx, _)| idx as NodeId)
                .collect();
            all.sort_by(|a, b| {
                tree.node(*b)
                    .size
                    .cmp(&tree.node(*a).size)
                    .then_with(|| tree.node(*a).name.cmp(&tree.node(*b).name))
            });
            all
        }
    };
    files.retain(|id| tree.node(*id).size >= min_size);

    let total = tree.total_size();
    let mut rows = 0usize;
    for id in files {
        let node = tree.node(id);
        let ext = extension_of(&node.name);
        writeln!(
            out,
            "{},file,{},{},{},{},{}",
            csv_field(&tree.path_string(id)),
            node.size,
            csv_field(&human_size(node.size)),
            csv_field(&ext),
            csv_field(node.category.label()),
            percent(node.size, total)
        )?;
        rows += 1;
    }
    out.flush()?;
    Ok(rows)
}

/// Plain-text report for `spacehound scan`, rendered for terminal widths.
pub fn text_report(tree: &Tree, top: usize) -> String {
    let total = tree.total_size();
    let mut out = String::new();
    out.push_str(&format!("Root            {}\n", tree.root_path.display()));
    out.push_str(&format!("Total size      {}\n", human_size(total)));
    out.push_str(&format!(
        "Files / folders {} files in {} folders\n",
        crate::format::human_count(tree.total_files()),
        crate::format::human_count(tree.total_dirs())
    ));
    out.push_str(&format!(
        "Scan time       {}\n",
        crate::format::human_duration(tree.elapsed_ms)
    ));
    if tree.permission_errors > 0 || tree.skipped_links > 0 {
        out.push_str(&format!(
            "Access issues   {} unreadable, {} symlinks skipped\n",
            tree.permission_errors, tree.skipped_links
        ));
    }

    // Largest files.
    out.push_str("\nLargest files\n");
    let files = tree.largest_files(top.max(1));
    for id in files {
        let node = tree.node(id);
        let rel = relative_name(tree, id);
        out.push_str(&format!(
            "  {:>9}  {:>6}  {}\n",
            human_size(node.size),
            percent(node.size, total),
            rel
        ));
    }

    // First level folders.
    if tree.node(tree.root).is_dir() {
        out.push_str("\nTop-level folders\n");
        let mut children: Vec<NodeId> = tree.children(tree.root).to_vec();
        children.sort_by_key(|id| std::cmp::Reverse(tree.node(*id).size));
        for id in children.iter().take(top.max(1)) {
            let node = tree.node(*id);
            out.push_str(&format!(
                "  {:>9}  {:>6}  {}{}\n",
                human_size(node.size),
                percent(node.size, total),
                node.name,
                if node.is_dir() { "/" } else { "" }
            ));
        }
    }
    out
}

fn relative_name(tree: &Tree, id: NodeId) -> String {
    let path = tree.path_string(id);
    let root = tree.root_path.to_string_lossy();
    path.strip_prefix(root.as_ref())
        .unwrap_or(&path)
        .trim_start_matches(['/', '\\'])
        .to_string()
}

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

fn csv_field(value: &str) -> String {
    if value.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Category, Node};
    use std::path::PathBuf;

    fn sample_tree() -> Tree {
        let mut nodes = vec![
            Node::dir("C:\\demo", None, 0),
            Node::dir("media", Some(0), 1),
            Node::file("clip.mp4", Some(1), 2, 900, Category::Video),
            Node::file("notes.txt", Some(0), 1, 100, Category::Document),
        ];
        nodes[1].children = vec![2];
        nodes[0].children = vec![1, 3];
        let mut tree = Tree {
            nodes,
            root: 0,
            root_path: PathBuf::from("C:\\demo"),
            scanned_at: 42,
            elapsed_ms: 10,
            cancelled: false,
            permission_errors: 0,
            skipped_links: 0,
        };
        tree.finalize();
        tree
    }

    fn temp_file(name: &str) -> PathBuf {
        let mut path = std::env::temp_dir();
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        path.push(format!("spacehound-export-{nanos}-{name}"));
        path
    }

    #[test]
    fn json_contains_summary_and_tree() {
        let tree = sample_tree();
        let path = temp_file("report.json");
        let bytes = write_json(&tree, &path, ExportOptions::default()).unwrap();
        assert!(bytes > 100);
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("\"total_bytes\": 1000"));
        assert!(text.contains("\"tool\": \"spacehound\""));
        assert!(text.contains("clip.mp4"));
        assert!(text.contains("C:\\\\demo") || text.contains("C:\\demo"));
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn json_honours_depth_and_min_size() {
        let tree = sample_tree();
        let path = temp_file("report-depth.json");
        write_json(
            &tree,
            &path,
            ExportOptions {
                max_depth: Some(1),
                min_size: 500,
            },
        )
        .unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("media"));
        assert!(!text.contains("clip.mp4"));
        assert!(!text.contains("notes.txt"));
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn csv_lists_largest_first() {
        let tree = sample_tree();
        let path = temp_file("report.csv");
        let rows = write_csv(&tree, &path, None, 0).unwrap();
        assert_eq!(rows, 2);
        let text = std::fs::read_to_string(&path).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        assert!(lines[0].starts_with("path,type,bytes"));
        assert!(lines[1].contains("clip.mp4"));
        assert!(lines[2].contains("notes.txt"));
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn text_report_mentions_top_items() {
        let tree = sample_tree();
        let report = text_report(&tree, 3);
        assert!(report.contains("Total size"));
        assert!(report.contains("clip.mp4"));
        assert!(report.contains("media/"));
    }
}
