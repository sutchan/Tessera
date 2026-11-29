//! User-defined color tags: a label, a color and a filter expression.
//!
//! Tags are matched per node with the same syntax as the filter box, then
//! propagated to ancestors so a folder lights up when it contains tagged
//! content. The set is small on purpose (8 slots, one bit each) and persisted
//! as a plain text file — no serde, no config database.

use std::io;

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

mod config;
use config::parse_color;
pub use config::{config_dir, config_path};

#[cfg(test)]
mod tests;
