use std::io::{self, Write};

use crate::format::human_size;
use crate::model::{NodeId, Tree};
use crate::treemap::squarify;

use super::shared::{category_hex, html_escape};
use super::ExportOptions;

#[derive(Clone, Copy)]
pub(super) struct BoxRect {
    pub(super) x: f32,
    pub(super) y: f32,
    pub(super) w: f32,
    pub(super) h: f32,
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

pub(super) fn weight_of(tree: &Tree, id: NodeId, filtered: Option<&[u64]>) -> u64 {
    match filtered {
        Some(sizes) => sizes.get(id as usize).copied().unwrap_or(0),
        None => tree.node(id).size,
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn svg_tile<W: Write>(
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
            .take(*budget)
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
