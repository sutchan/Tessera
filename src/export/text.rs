use crate::format::{human_size, percent};
use crate::model::{NodeId, Tree};

use super::shared::relative_name;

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
    let files = tree.largest_files(top);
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

    // First-level entries (files and folders share the same parent).
    if tree.node(tree.root).is_dir() {
        out.push_str("\nTop-level entries\n");
        let mut children: Vec<NodeId> = tree.children(tree.root).to_vec();
        children.sort_by_key(|id| std::cmp::Reverse(tree.node(*id).size));
        for id in children.iter().take(top) {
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
