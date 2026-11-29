//! Query syntax for narrowing the treemap, modelled on SpaceSniffer's filter
//! box but deliberately small.
//!
//! Supported tokens (all ANDed together):
//!
//! | token                  | meaning                                   |
//! |------------------------|-------------------------------------------|
//! | `>10mb` `<500kb`       | size bounds                               |
//! | `*.mp4` `ext:mp4,mkv`  | file extension                            |
//! | `type:video,audio`     | category (see [`Category`])               |
//! | `name:cache`           | case-insensitive substring of the name    |
//! | `dir` `file`           | restrict to folders or files              |
//! | `anything else`        | shorthand for `name:anything else`        |
//!
//! `"quoted text"` keeps spaces inside a single token.

use crate::model::{extension_of, Category, Node, NodeKind, Tree};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Filter {
    pub raw: String,
    pub min_size: Option<u64>,
    pub min_inclusive: bool,
    pub max_size: Option<u64>,
    pub max_inclusive: bool,
    pub categories: Vec<Category>,
    pub exts: Vec<String>,
    pub name: Option<String>,
    pub kind: Option<NodeKind>,
    pub unknown: Vec<String>,
}

impl Filter {
    pub fn parse(raw: &str) -> Self {
        let mut filter = Filter {
            raw: raw.trim().to_string(),
            ..Filter::default()
        };
        for token in tokenize(raw) {
            let lower = token.to_ascii_lowercase();
            if let Some(rest) = lower.strip_prefix("type:") {
                for part in rest.split(',') {
                    match Category::from_key(part) {
                        Some(category) => filter.categories.push(category),
                        None => filter.unknown.push(token.clone()),
                    }
                }
            } else if let Some(rest) = lower.strip_prefix("ext:") {
                for part in rest.split(',') {
                    let ext = part.trim().trim_start_matches('.').trim_start_matches("*.");
                    if !ext.is_empty() {
                        filter.exts.push(ext.to_string());
                    }
                }
            } else if let Some(rest) = token.strip_prefix("name:") {
                if !rest.is_empty() {
                    filter.name = Some(rest.to_string());
                }
            } else if lower == "dir" || lower == "folder" {
                filter.kind = Some(NodeKind::Dir);
            } else if lower == "file" {
                filter.kind = Some(NodeKind::File);
            } else if let Some((op, size_text)) = split_comparison(&token) {
                match crate::format::parse_size(size_text) {
                    Some(size) => match op {
                        ">" | ">=" => {
                            filter.min_size = Some(size);
                            filter.min_inclusive = op == ">=";
                        }
                        "<" | "<=" => {
                            filter.max_size = Some(size);
                            filter.max_inclusive = op == "<=";
                        }
                        _ => filter.unknown.push(token.clone()),
                    },
                    None => filter.unknown.push(token.clone()),
                }
            } else if token.starts_with("*.") || token.starts_with('.') {
                let ext = token
                    .trim_start_matches('*')
                    .trim_start_matches('.')
                    .trim_start_matches("*.");
                if !ext.is_empty() {
                    filter.exts.push(ext.to_ascii_lowercase());
                }
            } else if !token.is_empty() {
                filter.name = Some(token);
            }
        }
        filter
    }

    pub fn is_empty(&self) -> bool {
        self.min_size.is_none()
            && self.max_size.is_none()
            && self.categories.is_empty()
            && self.exts.is_empty()
            && self.name.is_none()
            && self.kind.is_none()
    }

    /// Whether a single node satisfies the filter on its own.
    pub fn matches(&self, node: &Node) -> bool {
        if let Some(kind) = self.kind {
            if node.kind != kind {
                return false;
            }
        }
        if let Some(min) = self.min_size {
            if node.size < min || (!self.min_inclusive && node.size == min) {
                return false;
            }
        }
        if let Some(max) = self.max_size {
            if node.size > max || (!self.max_inclusive && node.size == max) {
                return false;
            }
        }
        if let Some(name) = &self.name {
            if !contains_ignore_ascii_case(&node.name, name) {
                return false;
            }
        }
        if node.kind == NodeKind::File {
            if !self.exts.is_empty() {
                let ext = extension_of(&node.name);
                if !self.exts.iter().any(|e| e == &ext) {
                    return false;
                }
            }
            if !self.categories.is_empty() && !self.categories.contains(&node.category) {
                return false;
            }
        } else if !self.exts.is_empty() || !self.categories.is_empty() {
            // Folders can only match through their contents; the caller uses
            // `filtered_sizes` to decide whether that subtree has any hit.
            return false;
        }
        true
    }

    /// One line describing the active filter for the status bar.
    pub fn describe(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        if let Some(kind) = self.kind {
            parts.push(kind.label().to_string());
        }
        if let Some(min) = self.min_size {
            let op = if self.min_inclusive { "≥" } else { ">" };
            parts.push(format!("{op} {}", crate::format::human_size(min)));
        }
        if let Some(max) = self.max_size {
            let op = if self.max_inclusive { "≤" } else { "<" };
            parts.push(format!("{op} {}", crate::format::human_size(max)));
        }
        if !self.exts.is_empty() {
            parts.push(format!("*.{}", self.exts.join("/*.")));
        }
        if !self.categories.is_empty() {
            let labels: Vec<&str> = self.categories.iter().map(|c| c.label()).collect();
            parts.push(labels.join(" + "));
        }
        if let Some(name) = &self.name {
            parts.push(format!("\"{name}\""));
        }
        if parts.is_empty() {
            "all entries".to_string()
        } else {
            parts.join(" · ")
        }
    }
}

/// Bytes per node that survive the filter. Folders sum only matching files,
/// which keeps treemap areas honest when a filter is active.
pub fn filtered_sizes(tree: &Tree, filter: &Filter) -> Vec<u64> {
    let mut sizes = vec![0u64; tree.nodes.len()];
    let mut stack: Vec<(u32, bool)> = vec![(tree.root, false)];
    while let Some((id, visited)) = stack.pop() {
        if visited {
            if tree.node(id).is_dir() {
                let mut total = 0u64;
                for child in tree.children(id) {
                    total += sizes[*child as usize];
                }
                sizes[id as usize] = total;
            }
        } else if tree.node(id).is_dir() {
            stack.push((id, true));
            for child in tree.children(id) {
                stack.push((*child, false));
            }
        } else {
            sizes[id as usize] = if filter.matches(tree.node(id)) {
                tree.node(id).size
            } else {
                0
            };
        }
    }
    sizes
}

fn split_comparison(token: &str) -> Option<(&'static str, &str)> {
    for op in [">=", "<=", ">", "<"] {
        if let Some(rest) = token.strip_prefix(op) {
            return Some((
                match op {
                    ">=" => ">=",
                    ">" => ">",
                    "<=" => "<=",
                    _ => "<",
                },
                rest.trim(),
            ));
        }
    }
    None
}

fn contains_ignore_ascii_case(haystack: &str, needle: &str) -> bool {
    if needle.is_empty() {
        return true;
    }
    let hay = haystack.to_ascii_lowercase();
    hay.contains(&needle.to_ascii_lowercase())
}

fn tokenize(raw: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut quoted = false;
    for ch in raw.chars() {
        match ch {
            '"' => {
                quoted = !quoted;
            }
            c if c.is_whitespace() && !quoted => {
                if !current.is_empty() {
                    tokens.push(std::mem::take(&mut current));
                }
            }
            c => current.push(c),
        }
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    tokens
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Category;

    fn node(name: &str, size: u64, category: Category) -> Node {
        Node::file(name, None, 1, size, category)
    }

    #[test]
    fn parses_sizes_and_types() {
        let f = Filter::parse(">10mb type:video,audio *.mp4 name:holiday");
        assert_eq!(f.min_size, Some(10 * 1024 * 1024));
        assert_eq!(f.categories.len(), 2);
        assert!(f.categories.contains(&Category::Video));
        assert!(f.categories.contains(&Category::Audio));
        assert_eq!(f.exts, vec!["mp4"]);
        assert_eq!(f.name.as_deref(), Some("holiday"));
        assert!(!f.is_empty());
    }

    #[test]
    fn bare_words_become_name_filters() {
        let f = Filter::parse("node_modules");
        assert_eq!(f.name.as_deref(), Some("node_modules"));
        assert!(f.matches(&node("node_modules", 10, Category::Other)));
    }

    #[test]
    fn quoted_text_keeps_spaces() {
        let f = Filter::parse("\"my documents\"");
        assert_eq!(f.name.as_deref(), Some("my documents"));
    }

    #[test]
    fn size_bounds_apply() {
        let f = Filter::parse(">1kb <5kb");
        assert!(f.matches(&node("a.bin", 2048, Category::Other)));
        assert!(!f.matches(&node("b.bin", 1024, Category::Other)));
        assert!(!f.matches(&node("c.bin", 8192, Category::Other)));
    }

    #[test]
    fn extension_and_kind() {
        let f = Filter::parse("ext:png file");
        assert!(f.matches(&node("pic.png", 10, Category::Image)));
        assert!(!f.matches(&node("pic.jpg", 10, Category::Image)));
        assert!(!f.matches(&Node::dir("folder", None, 1)));
    }

    #[test]
    fn empty_filter_matches_everything() {
        let f = Filter::parse("   ");
        assert!(f.is_empty());
        assert!(f.matches(&node("x", 1, Category::Other)));
        assert!(f.matches(&Node::dir("d", None, 0)));
        assert_eq!(f.describe(), "all entries");
    }
}
