use std::path::{Component, Path};

use super::Tree;
use crate::model::NodeId;

impl Tree {
    /// Resolve an absolute path to a node, walking down from the root by name.
    /// Returns `None` when the path lies outside this tree or no longer exists.
    pub fn find_path(&self, path: &Path) -> Option<NodeId> {
        let mut cur = self.root;
        let relative = path.strip_prefix(&self.root_path).ok()?;
        for component in relative.components() {
            let Component::Normal(name) = component else {
                continue;
            };
            let name = name.to_str()?;
            cur = self
                .node(cur)
                .children
                .iter()
                .copied()
                .find(|&child| self.node(child).name == name)?;
        }
        Some(cur)
    }
}
