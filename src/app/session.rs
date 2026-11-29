use super::*;

use std::time::Instant;

use spacehound::format::human_size;

use crate::ui::text::shorten;

impl App {
    pub(crate) fn save_snapshot(&mut self) {
        let path = spacehound::cache::default_path();
        let Some(tree) = &self.tree else { return };
        if tree.cancelled {
            return;
        }
        if spacehound::cache::save(tree, &path).is_ok() {
            self.snapshot_available = true;
        }
    }

    /// Opens a tree kept in memory from an earlier scan in this session.
    pub fn open_cached(&mut self, index: usize) {
        if index >= self.cache.len() {
            return;
        }
        let (path, tree) = self.cache.remove(index);
        let same_path = self
            .tree
            .as_ref()
            .map(|current| current.root_path == path)
            .unwrap_or(false);
        if same_path {
            self.tree = None;
        }
        self.remember_current();
        let size = tree.total_size();
        self.install_tree(tree);
        self.path_input = path.display().to_string();
        self.status = Some((
            format!(
                "Opened cached scan of {} ({})",
                shorten(&path.display().to_string(), 58),
                human_size(size)
            ),
            Instant::now(),
        ));
    }

    /// Loads the snapshot written by the last successful scan. It can be stale,
    /// so the status line says so and Rescan is always available.
    pub fn restore_snapshot(&mut self) {
        let path = spacehound::cache::default_path();
        match spacehound::cache::load(&path) {
            Ok(tree) => {
                let root = tree.root_path.clone();
                self.remember_current();
                self.install_tree(tree);
                self.path_input = root.display().to_string();
                self.status = Some((
                    format!(
                        "Restored snapshot of {} — rescan for fresh figures",
                        shorten(&root.display().to_string(), 52)
                    ),
                    Instant::now(),
                ));
            }
            Err(err) => {
                self.snapshot_available = false;
                self.status = Some((
                    format!("Could not read the saved scan: {err}"),
                    Instant::now(),
                ));
            }
        }
    }
}
