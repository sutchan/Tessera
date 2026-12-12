use std::io::{self, Write};

use crate::format::human_size;
use crate::model::Tree;

pub(super) fn write_summary(
    out: &mut impl Write,
    tree: &Tree,
    total: u64,
    filtered: Option<&[u64]>,
) -> io::Result<()> {
    let (files_count, dirs_count, ads_streams, ads_bytes) = if let Some(filtered) = filtered {
        let mut files = 0u64;
        let mut dirs = 0u64;
        let mut streams = 0u32;
        let mut stream_bytes = 0u64;
        for (index, node) in tree.nodes.iter().enumerate() {
            if filtered.get(index).copied().unwrap_or(0) == 0 {
                continue;
            }
            if node.is_dir() {
                dirs = dirs.saturating_add(1);
            } else {
                files = files.saturating_add(1);
                streams = streams.saturating_add(node.streams);
                stream_bytes = stream_bytes.saturating_add(node.stream_bytes);
            }
        }
        (files, dirs, streams, stream_bytes)
    } else {
        (
            tree.total_files(),
            tree.total_dirs(),
            tree.total_streams(),
            tree.total_stream_bytes(),
        )
    };

    writeln!(out, "<section class=\"stats\" id=\"summary-cards\">")?;
    for (label, value) in [
        ("总计", human_size(total)),
        (
            "文件 / 目录",
            format!(
                "{} / {}",
                crate::format::human_count(files_count),
                crate::format::human_count(dirs_count)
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

    if ads_streams > 0 {
        writeln!(
            out,
            "<p class=\"note\" id=\"ads-summary\">NTFS 备用数据流：{} 条，额外占用 {}</p>",
            ads_streams,
            human_size(ads_bytes)
        )?;
    }
    Ok(())
}
