use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::Path;

use crate::format::{human_size, percent};
use crate::model::{extension_of, NodeId, NodeKind, Tree};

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
        "path,type,bytes,size,extension,category,percent_of_root,ads_streams,ads_bytes"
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
            "{},file,{},{},{},{},{},{},{}",
            csv_field(&tree.path_string(id)),
            node.size,
            csv_field(&human_size(node.size)),
            csv_field(&ext),
            csv_field(node.category.label()),
            percent(node.size, total),
            node.streams,
            node.stream_bytes
        )?;
        rows += 1;
    }
    out.flush()?;
    Ok(rows)
}

/// Writes a self-contained HTML report with an inline SVG treemap. When
/// `filtered` is given, tile areas and figures follow the filtered sizes so the
/// report matches what the window currently shows. Returns bytes written.
pub(super) fn csv_field(value: &str) -> String {
    let guarded = match value.chars().next() {
        Some('=' | '+' | '-' | '@' | '\t' | '\r') => format!("'{value}"),
        _ => value.to_string(),
    };
    if guarded.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", guarded.replace('"', "\"\""))
    } else {
        guarded
    }
}
