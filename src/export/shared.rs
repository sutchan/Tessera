// Re-export the model's canonical category order instead of keeping a second
// copy here; the two mappings used to be easy to let drift apart.
pub(super) use crate::model::category_index;
use crate::model::{Category, NodeId, Tree};

pub(super) fn category_hex(category: Category) -> &'static str {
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

pub(super) fn html_escape(value: &str) -> String {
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

pub(super) fn relative_name(tree: &Tree, id: NodeId) -> String {
    let path = tree.path_string(id);
    let root = tree.root_path.to_string_lossy();
    path.strip_prefix(root.as_ref())
        .unwrap_or(&path)
        .trim_start_matches(['/', '\\'])
        .to_string()
}
