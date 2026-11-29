//! User-defined color tags: a label, a color and a filter expression.
//!
//! Tags are matched per node with the same syntax as the filter box, then
//! propagated to ancestors so a folder lights up when it contains tagged
//! content. The set is small on purpose (8 slots, one bit each) and persisted
//! as a plain text file — no serde, no config database.

use std::io;
use std::path::PathBuf;

use crate::filter::Filter;
use crate::model::{Node, Tree};

pub const MAX_TAGS: usize = 8;

/// Tag colors offered in the picker; chosen to stay distinct from the file
/// category palette.
pub const COLORS: [u32; 8] = [
    0x8b6cf0, // violet
    0xd9646d, // red
    0xf2b84b, // amber
    0x2fb3a6, // teal
    0x4f8cff, // blue
    0x7fb46b, // green
    0xd98adf, // pink
    0xcf8a4f, // orange
];

#[derive(Clone, Debug)]
pub struct Tag {
    pub label: String,
    /// Packed `0xRRGGBB`.
    pub color: u32,
    pub filter: Filter,
}

impl Tag {
    pub fn new(label: impl Into<String>, color: u32, rule: &str) -> Self {
        Self {
            label: label.into(),
            color: color & 0x00ff_ffff,
            filter: Filter::parse(rule),
        }
    }

    pub fn rule(&self) -> &str {
        self.filter.raw.trim()
    }

    pub fn matches(&self, node: &Node) -> bool {
        !self.filter.is_empty() && self.filter.matches(node)
    }
}

#[derive(Clone, Debug, Default)]
pub struct TagSet {
    pub tags: Vec<Tag>,
}

impl TagSet {
    pub fn is_empty(&self) -> bool {
        self.tags.is_empty()
    }

    pub fn full(&self) -> bool {
        self.tags.len() >= MAX_TAGS
    }

    pub fn add(&mut self, tag: Tag) -> bool {
        if self.full() || tag.label.trim().is_empty() || tag.rule().is_empty() {
            return false;
        }
        self.tags.push(tag);
        true
    }

    pub fn remove(&mut self, index: usize) {
        if index < self.tags.len() {
            self.tags.remove(index);
        }
    }

    /// Bitmask per node: bit `i` means tag `i` matches this node or one of its
    /// descendants. Folders therefore inherit the tags of their contents.
    pub fn hits(&self, tree: &Tree) -> Vec<u16> {
        let mut masks = vec![0u16; tree.nodes.len()];
        if self.tags.is_empty() {
            return masks;
        }
        let mut stack: Vec<(u32, bool)> = vec![(tree.root, false)];
        while let Some((id, visited)) = stack.pop() {
            if visited {
                let mut mask = 0u16;
                for child in tree.children(id) {
                    mask |= masks[*child as usize];
                }
                masks[id as usize] |= mask;
            } else {
                stack.push((id, true));
                for child in tree.children(id) {
                    stack.push((*child, false));
                }
                let node = tree.node(id);
                let mut mask = 0u16;
                for (index, tag) in self.tags.iter().enumerate() {
                    if tag.matches(node) {
                        mask |= 1 << index;
                    }
                }
                masks[id as usize] |= mask;
            }
        }
        masks
    }

    pub fn parse(text: &str) -> Self {
        let mut tags = Vec::new();
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let mut parts = line.splitn(3, '|');
            let label = parts.next().unwrap_or("").trim();
            let color = parts.next().unwrap_or("").trim();
            let rule = parts.next().unwrap_or("").trim();
            if label.is_empty() || rule.is_empty() {
                continue;
            }
            let color = parse_color(color).unwrap_or(COLORS[tags.len() % COLORS.len()]);
            tags.push(Tag::new(label, color, rule));
            if tags.len() == MAX_TAGS {
                break;
            }
        }
        Self { tags }
    }

    pub fn to_text(&self) -> String {
        let mut out = String::from(
            "# SpaceHound color tags: label | RRGGBB | filter rule\n\
             # Rules use the filter syntax: >10mb, *.mp4, type:video, name:cache, dir\n",
        );
        for tag in &self.tags {
            out.push_str(&format!(
                "{} | {:06x} | {}\n",
                tag.label.trim(),
                tag.color,
                tag.rule()
            ));
        }
        out
    }

    pub fn load(path: &std::path::Path) -> Self {
        match std::fs::read_to_string(path) {
            Ok(text) => Self::parse(&text),
            Err(_) => Self::default(),
        }
    }

    pub fn load_or_default(path: &std::path::Path) -> Self {
        if path.exists() {
            Self::load(path)
        } else {
            Self::defaults()
        }
    }

    pub fn save(&self, path: &std::path::Path) -> io::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, self.to_text())
    }

    pub fn defaults() -> Self {
        Self {
            tags: vec![
                Tag::new("Videos", COLORS[0], "type:video"),
                Tag::new("Caches", COLORS[1], "name:cache"),
                Tag::new("Big files", COLORS[2], ">500mb"),
            ],
        }
    }
}

/// Per-user configuration directory for SpaceHound.
pub fn config_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        if let Ok(appdata) = std::env::var("APPDATA") {
            if !appdata.is_empty() {
                return PathBuf::from(appdata).join("SpaceHound");
            }
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home).join("Library/Application Support/SpaceHound");
        }
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        if let Ok(config) = std::env::var("XDG_CONFIG_HOME") {
            if !config.is_empty() {
                return PathBuf::from(config).join("spacehound");
            }
        }
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home).join(".config/spacehound");
        }
    }
    PathBuf::from(".")
}

/// Where the tag file lives, following each platform's convention.
pub fn config_path() -> PathBuf {
    config_dir().join("tags.txt")
}

fn parse_color(text: &str) -> Option<u32> {
    let hex = text.trim().trim_start_matches('#');
    if hex.len() != 6 {
        return None;
    }
    u32::from_str_radix(hex, 16).ok().map(|c| c & 0x00ff_ffff)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Category, Node};

    fn tree() -> Tree {
        let mut nodes = vec![
            Node::dir("root", None, 0),
            Node::dir("movies", Some(0), 1),
            Node::file("holiday.mp4", Some(1), 2, 900, Category::Video),
            Node::file("notes.txt", Some(0), 1, 100, Category::Document),
        ];
        nodes[1].children = vec![2];
        nodes[0].children = vec![1, 3];
        let mut tree = Tree {
            nodes,
            root: 0,
            root_path: PathBuf::from("/tmp/root"),
            scanned_at: 0,
            elapsed_ms: 0,
            cancelled: false,
            permission_errors: 0,
            skipped_links: 0,
        };
        tree.finalize();
        tree
    }

    #[test]
    fn text_roundtrip_keeps_rules_and_colors() {
        let text = "Videos | 8b6cf0 | type:video\n# comment\nCaches | #d9646d | name:cache\n";
        let set = TagSet::parse(text);
        assert_eq!(set.tags.len(), 2);
        assert_eq!(set.tags[0].label, "Videos");
        assert_eq!(set.tags[0].color, 0x8b6cf0);
        assert_eq!(set.tags[0].rule(), "type:video");
        let again = TagSet::parse(&set.to_text());
        assert_eq!(again.tags.len(), 2);
        assert_eq!(again.tags[1].color, 0xd9646d);
    }

    #[test]
    fn hits_include_descendants() {
        let set = TagSet::parse("Videos | 8b6cf0 | type:video\n");
        let tree = tree();
        let hits = set.hits(&tree);
        assert_eq!(hits[2], 0b1); // holiday.mp4
        assert_eq!(hits[1], 0b1); // movies folder inherits
        assert_eq!(hits[0], 0b1); // root inherits
        assert_eq!(hits[3], 0); // notes.txt
    }

    #[test]
    fn empty_rules_are_rejected() {
        let mut set = TagSet::default();
        assert!(!set.add(Tag::new("", 0xffffff, "type:video")));
        assert!(!set.add(Tag::new("Nothing", 0xffffff, "  ")));
        assert!(set.add(Tag::new("Video", 0xffffff, "type:video")));
        assert!(set.tags[0].matches(&Node::file("a.mp4", None, 1, 10, Category::Video)));
    }
}
