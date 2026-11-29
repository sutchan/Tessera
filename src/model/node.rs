use super::kinds::{Category, NodeId, NodeKind};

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
