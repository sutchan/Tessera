use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::Path;

use crate::format::{human_size, percent};
use crate::model::{Category, NodeId, NodeKind, Tree};
use crate::treemap::squarify;

use super::shared::{category_hex, category_index, html_escape, relative_name};
use super::style::HTML_STYLE;
use super::svg::{svg_tile, weight_of, BoxRect};
use super::ExportOptions;

mod summary;
use summary::write_summary;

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
    writeln!(out, "<title>Tessera — {root_path}</title>")?;
    writeln!(out, "<style>{HTML_STYLE}</style>")?;
    writeln!(out, "</head>")?;
    writeln!(out, "<body>")?;
    writeln!(out, "<header id=\"report-header\">")?;
    writeln!(out, "<div class=\"brand\">TESSERA</div>")?;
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
    write_summary(&mut out, tree, total, filtered)?;

    writeln!(out, "<section id=\"treemap-section\">")?;
    writeln!(out, "<h2>磁盘占用树图</h2>")?;
    writeln!(
        out,
        "<div class=\"chart\" id=\"treemap-chart\"><svg viewBox=\"0 0 1200 700\" role=\"img\" aria-label=\"disk usage treemap\">"
    )?;
    writeln!(
        out,
        "<rect x=\"0\" y=\"0\" width=\"1200\" height=\"700\" fill=\"#11161d\"/>"
    )?;
    let mut budget = 3500usize;
    let items: Vec<(NodeId, u64)> = tree
        .children(tree.root)
        .iter()
        .take(budget)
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

    writeln!(out, "<section class=\"legend\" id=\"category-legend\">")?;
    let mut category_bytes = [0u64; 9];
    for (index, node) in tree.nodes.iter().enumerate() {
        if node.kind == NodeKind::File {
            let weight = filtered
                .map(|sizes| sizes.get(index).copied().unwrap_or(0))
                .unwrap_or(node.size);
            let category = category_index(node.category);
            category_bytes[category] = category_bytes[category].saturating_add(weight);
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

    writeln!(out, "<section id=\"largest-files-section\">")?;
    writeln!(out, "<h2>最大的文件</h2>")?;
    writeln!(out, "<table id=\"largest-files-table\"><thead><tr><th>路径</th><th>大小</th><th>占比</th><th>类型</th></tr></thead><tbody>")?;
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
        "<footer id=\"report-footer\">由 Tessera 生成 · 单文件报告，无外部依赖</footer>"
    )?;
    writeln!(out, "</body></html>")?;
    out.flush()?;
    let bytes = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    Ok(bytes)
}
