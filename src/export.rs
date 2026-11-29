//! Report writers. Deliberately dependency-free: JSON and CSV are produced by
//! small streaming writers so a multi-million file tree does not have to be
//! copied into memory just to export it.

use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::Path;

use crate::format::{human_size, percent};
use crate::model::{extension_of, Category, NodeId, NodeKind, Tree};
use crate::treemap::squarify;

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
    writeln!(out, "  \"ads_streams\": {},", tree.total_streams())?;
    writeln!(out, "  \"ads_bytes\": {},", tree.total_stream_bytes())?;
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
    if node.streams > 0 {
        write!(
            out,
            "\"ads_streams\": {}, \"ads_bytes\": {},",
            node.streams, node.stream_bytes
        )?;
    }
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
pub fn write_html(
    tree: &Tree,
    path: &Path,
    opts: ExportOptions,
    filtered: Option<&[u64]>,
) -> io::Result<u64> {
    let file = File::create(path)?;
    let mut out = BufWriter::new(file);
    let total = weight_of(tree, tree.root, filtered);
    let root_path = html_escape(&tree.root_path.to_string_lossy());

    writeln!(out, "<!DOCTYPE html>")?;
    writeln!(out, "<html lang=\"zh-CN\">")?;
    writeln!(out, "<head>")?;
    writeln!(out, "<meta charset=\"utf-8\">")?;
    writeln!(
        out,
        "<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">"
    )?;
    writeln!(out, "<title>SpaceHound — {root_path}</title>")?;
    writeln!(out, "<style>{HTML_STYLE}</style>")?;
    writeln!(out, "</head>")?;
    writeln!(out, "<body>")?;
    writeln!(out, "<header>")?;
    writeln!(out, "<div class=\"brand\">SPACEHOUND</div>")?;
    writeln!(out, "<h1>{root_path}</h1>")?;
    writeln!(
        out,
        "<p class=\"sub\">扫描于 {} · 耗时 {} · {} v{}</p>",
        crate::format::utc_timestamp(tree.scanned_at),
        crate::format::human_duration(tree.elapsed_ms),
        crate::APP_NAME,
        env!("CARGO_PKG_VERSION")
    )?;
    if filtered.is_some() {
        writeln!(
            out,
            "<p class=\"note\">当前为过滤视图：面积与合计仅统计过滤器保留的文件。</p>"
        )?;
    }
    writeln!(out, "</header>")?;

    writeln!(out, "<section class=\"stats\">")?;
    for (label, value) in [
        ("总计", human_size(total)),
        (
            "文件 / 目录",
            format!(
                "{} / {}",
                crate::format::human_count(tree.total_files()),
                crate::format::human_count(tree.total_dirs())
            ),
        ),
        ("权限错误", tree.permission_errors.to_string()),
        ("跳过符号链接", tree.skipped_links.to_string()),
    ] {
        writeln!(
            out,
            "<div class=\"stat\"><span>{label}</span><strong>{value}</strong></div>"
        )?;
    }
    writeln!(out, "</section>")?;

    if tree.total_streams() > 0 {
        writeln!(
            out,
            "<p class=\"note\">NTFS 备用数据流：{} 条，额外占用 {}</p>",
            tree.total_streams(),
            human_size(tree.total_stream_bytes())
        )?;
    }

    writeln!(out, "<section>")?;
    writeln!(out, "<h2>磁盘占用树图</h2>")?;
    writeln!(
        out,
        "<div class=\"chart\"><svg viewBox=\"0 0 1200 700\" role=\"img\" aria-label=\"desk usage treemap\">"
    )?;
    writeln!(
        out,
        "<rect x=\"0\" y=\"0\" width=\"1200\" height=\"700\" fill=\"#11161d\"/>"
    )?;
    let mut budget = 3500usize;
    let items: Vec<(NodeId, u64)> = tree
        .children(tree.root)
        .iter()
        .map(|id| (*id, weight_of(tree, *id, filtered)))
        .filter(|(_, weight)| *weight >= opts.min_size && *weight > 0)
        .collect();
    let mut tiles = Vec::new();
    squarify(&items, 8.0, 8.0, 1184.0, 684.0, &mut tiles);
    for tile in &tiles {
        svg_tile(
            &mut out,
            tree,
            tile.id,
            BoxRect {
                x: tile.x,
                y: tile.y,
                w: tile.w,
                h: tile.h,
            },
            0,
            opts,
            filtered,
            &mut budget,
        )?;
    }
    writeln!(out, "</svg></div>")?;
    writeln!(out, "</section>")?;

    writeln!(out, "<section class=\"legend\">")?;
    let mut category_bytes = [0u64; 9];
    for (index, node) in tree.nodes.iter().enumerate() {
        if node.kind == NodeKind::File {
            let weight = filtered
                .map(|sizes| sizes.get(index).copied().unwrap_or(0))
                .unwrap_or(node.size);
            category_bytes[category_index(node.category)] += weight;
        }
    }
    writeln!(out, "<div class=\"legend-row\">")?;
    for category in Category::ALL {
        let bytes = category_bytes[category_index(category)];
        if bytes == 0 {
            continue;
        }
        writeln!(
            out,
            "<span><i style=\"background:{}\"></i>{} {}</span>",
            category_hex(category),
            category.label(),
            human_size(bytes)
        )?;
    }
    writeln!(out, "</div>")?;
    writeln!(out, "</section>")?;

    writeln!(out, "<section>")?;
    writeln!(out, "<h2>最大的文件</h2>")?;
    writeln!(out, "<table><thead><tr><th>路径</th><th>大小</th><th>占比</th><th>类型</th></tr></thead><tbody>")?;
    for id in tree.largest_files(60) {
        let weight = weight_of(tree, id, filtered);
        if weight < opts.min_size || weight == 0 {
            continue;
        }
        let node = tree.node(id);
        writeln!(
            out,
            "<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
            html_escape(&relative_name(tree, id)),
            human_size(weight),
            percent(weight, total),
            node.category.label()
        )?;
    }
    writeln!(out, "</tbody></table>")?;
    writeln!(out, "</section>")?;

    writeln!(
        out,
        "<footer>由 SpaceHound 生成 · 单文件报告，无外部依赖</footer>"
    )?;
    writeln!(out, "</body></html>")?;
    out.flush()?;
    let bytes = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    Ok(bytes)
}

#[derive(Clone, Copy)]
struct BoxRect {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl BoxRect {
    fn inset(self, amount: f32) -> Self {
        Self {
            x: self.x + amount,
            y: self.y + amount,
            w: (self.w - amount * 2.0).max(0.0),
            h: (self.h - amount * 2.0).max(0.0),
        }
    }
}

fn weight_of(tree: &Tree, id: NodeId, filtered: Option<&[u64]>) -> u64 {
    match filtered {
        Some(sizes) => sizes.get(id as usize).copied().unwrap_or(0),
        None => tree.node(id).size,
    }
}

#[allow(clippy::too_many_arguments)]
fn svg_tile<W: Write>(
    out: &mut W,
    tree: &Tree,
    id: NodeId,
    area: BoxRect,
    depth: u16,
    opts: ExportOptions,
    filtered: Option<&[u64]>,
    budget: &mut usize,
) -> io::Result<()> {
    if *budget == 0 || area.w < 1.5 || area.h < 1.5 {
        return Ok(());
    }
    *budget -= 1;

    let node = tree.node(id);
    let weight = weight_of(tree, id, filtered);
    let fill = if node.is_dir() {
        "#232c37"
    } else {
        category_hex(node.category)
    };
    writeln!(
        out,
        "<g><title>{}</title>",
        html_escape(&format!(
            "{} — {}",
            tree.path_string(id),
            human_size(weight)
        ))
    )?;
    writeln!(
        out,
        "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" fill=\"{}\" stroke=\"#2c3643\" stroke-width=\"1\"/>",
        area.x,
        area.y,
        area.w.max(0.0),
        area.h.max(0.0),
        fill
    )?;

    let max_depth = opts.max_depth.unwrap_or(3).max(1);
    if node.is_dir() && depth < max_depth && area.w > 40.0 && area.h > 30.0 {
        let inner = area.inset(2.0);
        let items: Vec<(NodeId, u64)> = tree
            .children(id)
            .iter()
            .map(|child| (*child, weight_of(tree, *child, filtered)))
            .filter(|(_, child_weight)| *child_weight >= opts.min_size && *child_weight > 0)
            .collect();
        if !items.is_empty() {
            let mut tiles = Vec::new();
            squarify(&items, inner.x, inner.y, inner.w, inner.h, &mut tiles);
            for tile in &tiles {
                svg_tile(
                    out,
                    tree,
                    tile.id,
                    BoxRect {
                        x: tile.x,
                        y: tile.y,
                        w: tile.w,
                        h: tile.h,
                    },
                    depth + 1,
                    opts,
                    filtered,
                    budget,
                )?;
            }
        }
    }

    if depth <= 1 && area.w >= 68.0 && area.h >= 18.0 {
        let chars = ((area.w - 10.0) / 6.2) as usize;
        let label = truncate(&node.name, chars.max(3));
        writeln!(
            out,
            "<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"11\" fill=\"#f2f6fb\" style=\"paint-order:stroke;stroke:#0b0e13;stroke-width:2px\">{}</text>",
            area.x + 5.0,
            area.y + 13.0,
            html_escape(&label)
        )?;
        if area.h >= 34.0 {
            writeln!(
                out,
                "<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"10\" fill=\"#b9c4d1\" style=\"paint-order:stroke;stroke:#0b0e13;stroke-width:2px\">{}</text>",
                area.x + 5.0,
                area.y + 27.0,
                html_escape(&human_size(weight))
            )?;
        }
    }
    writeln!(out, "</g>")?;
    Ok(())
}

fn truncate(text: &str, chars: usize) -> String {
    let mut out: String = text.chars().take(chars).collect();
    if text.chars().count() > chars {
        out.push('…');
    }
    out
}

fn category_index(category: Category) -> usize {
    match category {
        Category::Image => 0,
        Category::Video => 1,
        Category::Audio => 2,
        Category::Archive => 3,
        Category::Code => 4,
        Category::Document => 5,
        Category::Data => 6,
        Category::Executable => 7,
        Category::Other => 8,
    }
}

fn category_hex(category: Category) -> &'static str {
    match category {
        Category::Image => "#c98a2e",
        Category::Video => "#6b5bd6",
        Category::Audio => "#189a8f",
        Category::Archive => "#c04b58",
        Category::Code => "#2f7fc4",
        Category::Document => "#5f9147",
        Category::Data => "#2393a8",
        Category::Executable => "#b4713a",
        Category::Other => "#7c8899",
    }
}

fn html_escape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c => out.push(c),
        }
    }
    out
}

const HTML_STYLE: &str = r#"
:root { color-scheme: dark; }
* { box-sizing: border-box; }
body { margin: 0; padding: 32px 28px 48px; background: #0f1319; color: #e8edf4;
  font-family: "Segoe UI", -apple-system, "PingFang SC", "Microsoft YaHei", sans-serif; }
header { margin-bottom: 22px; }
.brand { letter-spacing: .22em; font-size: 11px; color: #8fa1b6; font-weight: 600; }
h1 { margin: 8px 0 6px; font-size: 26px; font-weight: 600; word-break: break-all; }
.sub, .note { margin: 0; color: #93a3b7; font-size: 13px; }
.note { margin-top: 6px; color: #d3a85f; }
.stats { display: grid; grid-template-columns: repeat(auto-fit, minmax(180px, 1fr)); gap: 10px; margin: 18px 0 26px; }
.stat { background: #171e27; border: 1px solid #26303c; border-radius: 8px; padding: 12px 14px; }
.stat span { display: block; color: #8fa1b6; font-size: 11px; letter-spacing: .08em; text-transform: uppercase; }
.stat strong { display: block; margin-top: 4px; font-size: 18px; font-weight: 600; }
h2 { font-size: 15px; font-weight: 600; color: #c9d5e3; margin: 26px 0 10px; }
.chart { border: 1px solid #26303c; border-radius: 8px; overflow: hidden; background: #11161d; }
.chart svg { display: block; width: 100%; height: auto; }
.chart rect { transition: filter .12s ease; }
.chart g:hover > rect { filter: brightness(1.18); }
.legend-row { display: flex; flex-wrap: wrap; gap: 14px; font-size: 12px; color: #a9b7c8; margin-top: 10px; }
.legend-row span { display: inline-flex; align-items: center; gap: 6px; }
.legend-row i { width: 10px; height: 10px; border-radius: 2px; display: inline-block; }
table { width: 100%; border-collapse: collapse; font-size: 12.5px; background: #151c25; border: 1px solid #26303c; border-radius: 8px; overflow: hidden; }
th, td { text-align: left; padding: 8px 12px; border-bottom: 1px solid #222c38; }
th { color: #8fa1b6; font-weight: 600; font-size: 11px; letter-spacing: .08em; text-transform: uppercase; }
tr:last-child td { border-bottom: 0; }
td:first-child { word-break: break-all; }
td:nth-child(2), td:nth-child(3) { white-space: nowrap; color: #b9c4d1; }
footer { margin-top: 34px; color: #74849a; font-size: 12px; }
"#;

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
    if tree.total_streams() > 0 {
        out.push_str(&format!(
            "ADS             {} streams, {} extra\n",
            tree.total_streams(),
            human_size(tree.total_stream_bytes())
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

    #[test]
    fn html_report_is_self_contained() {
        let tree = sample_tree();
        let path = temp_file("report.html");
        let bytes = write_html(&tree, &path, ExportOptions::default(), None).unwrap();
        assert!(bytes > 2000);
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.starts_with("<!DOCTYPE html>"));
        assert!(text.contains("<svg"));
        assert!(text.contains("clip.mp4"));
        assert!(text.contains("SpaceHound"));
        assert!(!text.contains("<script"));
        assert!(!text.contains("http://"));
        assert!(!text.contains("https://"));
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn html_report_follows_filtered_sizes() {
        let tree = sample_tree();
        let path = temp_file("report-filtered.html");
        write_html(
            &tree,
            &path,
            ExportOptions::default(),
            Some(&[1000, 1000, 900, 0]),
        )
        .unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("过滤视图"));
        assert!(text.contains("clip.mp4"));
        assert!(!text.contains("notes.txt"));
        std::fs::remove_file(&path).ok();
    }
}
