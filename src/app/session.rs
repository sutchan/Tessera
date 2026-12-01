use super::*;

use std::time::Instant;

use spacehound::format::human_size;

use crate::ui::text::shorten;

impl App {
    pub(crate) fn save_snapshot(&mut self) {
        if self.tree_is_preview {
            return;
        }
        let path = spacehound::cache::default_path();
        let Some(tree) = &self.tree else { return };
        if tree.cancelled {
            return;
        }
        if spacehound::cache::save(tree, &path).is_ok() {
            self.snapshot_available = true;
        }
    }

    fn stop_current_scan(&mut self) {
        if let Some(scanner) = self.scanner.take() {
            scanner.cancel();
        }
        self.tree_is_preview = false;
    }

    /// Opens a tree kept in memory from an earlier scan in this session.
    pub fn open_cached(&mut self, index: usize) {
        if index >= self.cache.len() {
            return;
        }
        self.stop_current_scan();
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
        let message = match self.lang {
            spacehound::i18n::Lang::En => format!(
                "Opened cached scan of {} ({})",
                shorten(&path.display().to_string(), 58),
                human_size(size)
            ),
            spacehound::i18n::Lang::ZhCn => format!(
                "已打开缓存的扫描：{}（{}）",
                shorten(&path.display().to_string(), 58),
                human_size(size)
            ),
        };
        self.status = Some((message, Instant::now()));
    }

    /// Loads the snapshot written by the last successful scan. It can be stale,
    /// so the status line says so and Rescan is always available.
    pub fn restore_snapshot(&mut self) {
        self.stop_current_scan();
        let path = spacehound::cache::default_path();
        match spacehound::cache::load(&path) {
            Ok(tree) => {
                let root = tree.root_path.clone();
                self.remember_current();
                self.install_tree(tree);
                self.path_input = root.display().to_string();
                let message = match self.lang {
                    spacehound::i18n::Lang::En => format!(
                        "Restored snapshot of {} — rescan for fresh figures",
                        shorten(&root.display().to_string(), 52)
                    ),
                    spacehound::i18n::Lang::ZhCn => format!(
                        "已恢复 {} 的快照 — 重新扫描可获取最新数据",
                        shorten(&root.display().to_string(), 52)
                    ),
                };
                self.status = Some((message, Instant::now()));
            }
            Err(err) => {
                self.snapshot_available = false;
                let message = match self.lang {
                    spacehound::i18n::Lang::En => {
                        format!("Could not read the saved scan: {err}")
                    }
                    spacehound::i18n::Lang::ZhCn => {
                        format!("无法读取已保存的扫描：{err}")
                    }
                };
                self.status = Some((message, Instant::now()));
            }
        }
    }
}
