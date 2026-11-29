//! In-memory model of a scanned directory tree.
//!
//! The tree is stored as a flat arena of [`Node`]s. Children reference their
//! parent by [`NodeId`], which keeps the whole structure compact (millions of
//! files stay manageable) and makes aggregation a single linear pass.

use std::collections::BinaryHeap;
use std::path::{Path, PathBuf};

pub type NodeId = u32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeKind {
    Dir,
    File,
}

impl NodeKind {
    pub fn is_dir(self) -> bool {
        matches!(self, NodeKind::Dir)
    }

    pub fn label(self) -> &'static str {
        match self {
            NodeKind::Dir => "folder",
            NodeKind::File => "file",
        }
    }
}

/// Coarse file families, used for coloring and for `type:` filters.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Category {
    Image,
    Video,
    Audio,
    Archive,
    Code,
    Document,
    Data,
    Executable,
    #[default]
    Other,
}

impl Category {
    pub const ALL: [Category; 9] = [
        Category::Image,
        Category::Video,
        Category::Audio,
        Category::Archive,
        Category::Code,
        Category::Document,
        Category::Data,
        Category::Executable,
        Category::Other,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Category::Image => "Images",
            Category::Video => "Video",
            Category::Audio => "Audio",
            Category::Archive => "Archives",
            Category::Code => "Code",
            Category::Document => "Documents",
            Category::Data => "Data",
            Category::Executable => "Programs",
            Category::Other => "Other",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Category::Image => "image",
            Category::Video => "video",
            Category::Audio => "audio",
            Category::Archive => "archive",
            Category::Code => "code",
            Category::Document => "document",
            Category::Data => "data",
            Category::Executable => "exe",
            Category::Other => "other",
        }
    }

    pub fn from_key(key: &str) -> Option<Category> {
        let key = key.trim().to_ascii_lowercase();
        Category::ALL.into_iter().find(|c| c.key() == key)
    }

    pub fn from_ext(ext: &str) -> Category {
        match ext {
            "jpg" | "jpeg" | "png" | "gif" | "bmp" | "webp" | "tif" | "tiff" | "heic" | "heif"
            | "avif" | "svg" | "ico" | "raw" | "cr2" | "nef" | "arw" | "dng" | "psd" => {
                Category::Image
            }
            "mp4" | "mkv" | "avi" | "mov" | "wmv" | "flv" | "webm" | "m4v" | "mpg" | "mpeg"
            | "ts" | "m2ts" | "3gp" | "vob" | "rmvb" | "mts" => Category::Video,
            "mp3" | "wav" | "flac" | "aac" | "ogg" | "m4a" | "wma" | "opus" | "ape" | "mid" => {
                Category::Audio
            }
            "zip" | "rar" | "7z" | "tar" | "gz" | "bz2" | "xz" | "zst" | "iso" | "dmg" | "cab"
            | "lz" | "lz4" | "tgz" | "txz" => Category::Archive,
            "rs" | "go" | "py" | "js" | "mjs" | "cjs" | "tsx" | "jsx" | "c" | "h" | "cc"
            | "cpp" | "cxx" | "hpp" | "java" | "kt" | "kts" | "swift" | "rb" | "php" | "cs"
            | "sh" | "bash" | "zsh" | "ps1" | "lua" | "scala" | "html" | "css" | "scss"
            | "less" | "sql" | "vue" | "svelte" | "dart" | "ex" | "exs" | "erl" | "hs" | "ml"
            | "clj" | "vim" | "toml" | "yaml" | "yml" | "ini" | "cfg" | "conf" | "gradle"
            | "cmake" | "makefile" | "dockerfile" => Category::Code,
            "pdf" | "doc" | "docx" | "rtf" | "odt" | "txt" | "md" | "markdown" | "epub"
            | "mobi" | "xls" | "xlsx" | "ods" | "ppt" | "pptx" | "odp" | "pages" | "key"
            | "numbers" | "tex" => Category::Document,
            "csv" | "tsv" | "db" | "sqlite" | "sqlite3" | "parquet" | "avro" | "orc" | "dat"
            | "bin" | "log" | "bak" | "dump" | "mdb" | "accdb" | "json" | "jsonl" | "xml" => {
                Category::Data
            }
            "exe" | "dll" | "so" | "dylib" | "app" | "msi" | "deb" | "rpm" | "apk" | "aab"
            | "jar" | "wasm" | "bat" | "cmd" | "com" | "scr" | "elf" | "ko" | "sys" => {
                Category::Executable
            }
            _ => Category::Other,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Node {
    pub name: String,
    pub parent: Option<NodeId>,
    pub children: Vec<NodeId>,
    pub kind: NodeKind,
    pub category: Category,
    /// Aggregated size of the subtree in bytes.
    pub size: u64,
    /// Bytes contributed by this node itself (a file's length, 0 for folders
    /// until finalization fills in the direct file total).
    pub own_size: u64,
    /// Number of files in this subtree (1 for a file).
    pub files: u64,
    /// Number of folders in this subtree (1 for a folder, 0 for a file).
    pub dirs: u64,
    /// Unreadable entries encountered in this subtree.
    pub errors: u32,
    /// NTFS alternate data streams found on this file / subtree.
    pub streams: u32,
    /// Bytes stored in those named streams (not part of `size`).
    pub stream_bytes: u64,
    pub depth: u16,
}

impl Node {
    pub fn dir(name: impl Into<String>, parent: Option<NodeId>, depth: u16) -> Self {
        Self {
            name: name.into(),
            parent,
            children: Vec::new(),
            kind: NodeKind::Dir,
            category: Category::Other,
            size: 0,
            own_size: 0,
            files: 0,
            dirs: 1,
            errors: 0,
            streams: 0,
            stream_bytes: 0,
            depth,
        }
    }

    pub fn file(
        name: impl Into<String>,
        parent: Option<NodeId>,
        depth: u16,
        size: u64,
        category: Category,
    ) -> Self {
        Self {
            name: name.into(),
            parent,
            children: Vec::new(),
            kind: NodeKind::File,
            category,
            size,
            own_size: size,
            files: 1,
            dirs: 0,
            errors: 0,
            streams: 0,
            stream_bytes: 0,
            depth,
        }
    }

    pub fn is_dir(&self) -> bool {
        self.kind.is_dir()
    }
}

#[derive(Clone, Debug)]
pub struct Tree {
    pub nodes: Vec<Node>,
    pub root: NodeId,
    pub root_path: PathBuf,
    /// Unix seconds when the scan finished.
    pub scanned_at: u64,
    pub elapsed_ms: u64,
    pub cancelled: bool,
    pub permission_errors: u64,
    pub skipped_links: u64,
}

impl Tree {
    pub fn node(&self, id: NodeId) -> &Node {
        &self.nodes[id as usize]
    }

    pub fn children(&self, id: NodeId) -> &[NodeId] {
        &self.nodes[id as usize].children
    }

    pub fn total_size(&self) -> u64 {
        self.node(self.root).size
    }

    pub fn total_files(&self) -> u64 {
        self.node(self.root).files
    }

    pub fn total_dirs(&self) -> u64 {
        self.node(self.root).dirs
    }

    pub fn total_streams(&self) -> u32 {
        self.node(self.root).streams
    }

    pub fn total_stream_bytes(&self) -> u64 {
        self.node(self.root).stream_bytes
    }

    /// Absolute path of any node, reconstructed by walking up to the root.
    pub fn path_of(&self, id: NodeId) -> PathBuf {
        if id == self.root {
            return self.root_path.clone();
        }
        let mut names: Vec<&str> = Vec::new();
        let mut cur = id;
        loop {
            let node = self.node(cur);
            names.push(node.name.as_str());
            match node.parent {
                Some(parent) if parent != self.root => cur = parent,
                Some(_) | None => break,
            }
        }
        let mut path = self.root_path.clone();
        for name in names.iter().rev() {
            path.push(name);
        }
        path
    }

    pub fn path_string(&self, id: NodeId) -> String {
        self.path_of(id).to_string_lossy().into_owned()
    }

    /// Depth-first list of ancestors, root first, excluding `id` itself.
    pub fn ancestors(&self, id: NodeId) -> Vec<NodeId> {
        let mut out = Vec::new();
        let mut cur = id;
        while let Some(parent) = self.node(cur).parent {
            out.push(parent);
            cur = parent;
        }
        out.reverse();
        out
    }

    /// Aggregate child sizes into their parents, bottom-up, without recursion.
    pub fn finalize(&mut self) {
        let mut stack: Vec<(NodeId, bool)> = vec![(self.root, false)];
        while let Some((id, visited)) = stack.pop() {
            if visited {
                let children = self.node(id).children.clone();
                let mut size = self.node(id).own_size;
                let mut files = if self.node(id).is_dir() { 0 } else { 1 };
                let mut dirs = if self.node(id).is_dir() { 1 } else { 0 };
                let mut errors = self.node(id).errors;
                let mut streams = self.node(id).streams;
                let mut stream_bytes = self.node(id).stream_bytes;
                for child in children {
                    let c = self.node(child);
                    size += c.size;
                    files += c.files;
                    dirs += c.dirs;
                    errors += c.errors;
                    streams += c.streams;
                    stream_bytes += c.stream_bytes;
                }
                let node = &mut self.nodes[id as usize];
                node.size = size;
                node.files = files;
                node.dirs = dirs;
                node.errors = errors;
                node.streams = streams;
                node.stream_bytes = stream_bytes;
            } else {
                stack.push((id, true));
                let children = self.node(id).children.clone();
                for child in children {
                    stack.push((child, false));
                }
                if self.node(id).is_dir() {
                    // own_size for folders = sum of directly attached files,
                    // which is already included in children sizes.
                    self.nodes[id as usize].own_size = 0;
                }
            }
        }
        self.sort();
    }

    /// Sort every child list by size (descending), name as tie-breaker.
    pub fn sort(&mut self) {
        let nodes = &mut self.nodes;
        for i in 0..nodes.len() {
            let mut kids = std::mem::take(&mut nodes[i].children);
            kids.sort_by(|a, b| {
                let na = &nodes[*a as usize];
                let nb = &nodes[*b as usize];
                nb.size.cmp(&na.size).then_with(|| na.name.cmp(&nb.name))
            });
            nodes[i].children = kids;
        }
    }

    /// Largest files in the tree, at most `limit` entries.
    pub fn largest_files(&self, limit: usize) -> Vec<NodeId> {
        if limit == 0 {
            return Vec::new();
        }
        let mut heap: BinaryHeap<std::cmp::Reverse<(u64, NodeId)>> = BinaryHeap::new();
        for (idx, node) in self.nodes.iter().enumerate() {
            if node.kind.is_dir() || node.size == 0 {
                continue;
            }
            let item = std::cmp::Reverse((node.size, idx as NodeId));
            if heap.len() < limit {
                heap.push(item);
            } else if let Some(&std::cmp::Reverse((smallest, _))) = heap.peek() {
                if node.size > smallest {
                    heap.pop();
                    heap.push(item);
                }
            }
        }
        let mut out: Vec<(u64, NodeId)> = heap
            .into_iter()
            .map(|std::cmp::Reverse((size, id))| (size, id))
            .collect();
        out.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
        out.into_iter().map(|(_, id)| id).collect()
    }

    /// Total bytes per file category across the tree.
    pub fn category_totals(&self) -> [u64; 9] {
        let mut totals = [0u64; 9];
        for node in &self.nodes {
            if !node.kind.is_dir() {
                totals[category_index(node.category)] += node.size;
            }
        }
        totals
    }
}

pub fn category_index(category: Category) -> usize {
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

pub fn category_from_index(index: usize) -> Category {
    Category::ALL[index.min(Category::ALL.len() - 1)]
}

/// True when the file extension should be treated as "code-ish" for coloring.
pub fn extension_of(name: &str) -> String {
    Path::new(name)
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Tree {
        let mut nodes = vec![
            Node::dir("root", None, 0),
            Node::dir("docs", Some(0), 1),
            Node::file("a.txt", Some(1), 2, 100, Category::Document),
            Node::file("b.png", Some(1), 2, 300, Category::Image),
            Node::file("c.bin", Some(0), 1, 50, Category::Other),
        ];
        nodes[1].children = vec![2, 3];
        nodes[0].children = vec![1, 4];
        nodes[1].own_size = 0;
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
    fn aggregation_sums_subtree() {
        let tree = sample();
        assert_eq!(tree.total_size(), 450);
        assert_eq!(tree.total_files(), 3);
        assert_eq!(tree.node(1).size, 400);
        assert_eq!(tree.total_dirs(), 2);
    }

    #[test]
    fn children_are_sorted_by_size() {
        let tree = sample();
        assert_eq!(tree.children(0), &[1, 4]);
        assert_eq!(tree.children(1), &[3, 2]);
    }

    #[test]
    fn path_is_reconstructed() {
        let tree = sample();
        assert_eq!(tree.path_of(3), PathBuf::from("/tmp/root/docs/b.png"));
    }

    #[test]
    fn largest_files_are_ranked() {
        let tree = sample();
        let top = tree.largest_files(2);
        assert_eq!(top.len(), 2);
        assert_eq!(tree.node(top[0]).name, "b.png");
        assert_eq!(tree.node(top[1]).name, "a.txt");
    }

    #[test]
    fn categories_are_summed() {
        let tree = sample();
        let totals = tree.category_totals();
        assert_eq!(totals[category_index(Category::Document)], 100);
        assert_eq!(totals[category_index(Category::Image)], 300);
        assert_eq!(totals[category_index(Category::Other)], 50);
    }
}
