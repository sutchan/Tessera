use super::*;

use std::path::PathBuf;
use std::time::Instant;

use eframe::egui;

use spacehound::format::{human_count, human_duration, human_size};
use spacehound::i18n::Lang;
use spacehound::model::Tree;
use spacehound::scanner::{Progress, ScanOptions, ScanResult, Scanner};

use crate::ui::text::shorten;

mod live;

impl App {
    // ----- scanning -----------------------------------------------------

    pub fn start_scan(&mut self, ctx: &egui::Context, path: PathBuf) {
        let path = if path.is_absolute() {
            path
        } else {
            std::env::current_dir()
                .map(|cwd| cwd.join(&path))
                .unwrap_or(path)
        };
        if !path.exists() {
            let message = self.lang.t("That path does not exist.", "该路径不存在。");
            self.status = Some((format!("{message} {}", path.display()), Instant::now()));
            return;
        }
        self.path_input = path.display().to_string();
        if let Some(scanner) = self.scanner.take() {
            scanner.cancel();
        }

        self.remember_current();
        self.tree = None;
        self.tree_is_preview = true;
        self.top_files.clear();
        self.tag_hits.clear();
        self.last_preview = Instant::now();

        let mut options = ScanOptions::new(path.clone());
        options.streams = self.settings.streams;
        options.skip_hidden = self.settings.skip_hidden;
        options.threads = (self.settings.threads > 0).then_some(self.settings.threads);
        match Scanner::start(options) {
            Ok(scanner) => {
                self.scanner = Some(scanner);
                self.progress = Progress::default();
                let message = self.lang.t("Scanning", "正在扫描");
                self.status = Some((format!("{message} {}", path.display()), Instant::now()));
                ctx.request_repaint();
            }
            Err(err) => {
                self.tree_is_preview = false;
                let message = self.lang.t("Cannot scan", "无法扫描");
                self.status = Some((
                    format!("{message} {}: {err}", path.display()),
                    Instant::now(),
                ));
            }
        }
    }

    pub fn request_scan(&mut self, path: PathBuf) {
        self.pending_scan = Some(path);
    }

    pub fn stop_scan(&mut self) {
        if let Some(scanner) = &self.scanner {
            scanner.cancel();
            self.status = Some((
                self.lang.t("Stopping scan…", "正在停止扫描…").to_string(),
                Instant::now(),
            ));
        }
    }

    pub fn rescan(&mut self) {
        let path = self
            .tree
            .as_ref()
            .map(|tree| tree.root_path.clone())
            .unwrap_or_else(|| PathBuf::from(self.path_input.trim()));
        self.request_scan(path);
    }

    pub(crate) fn apply_result(&mut self, result: ScanResult) {
        let tree = result.tree;
        let empty_but_valid = tree.node(tree.root).is_dir()
            && tree.nodes.len() == 1
            && tree.total_size() == 0
            && result.errors.is_empty()
            && !tree.cancelled;
        let usable = tree.nodes.len() > 1
            || !tree.node(tree.root).is_dir()
            || tree.total_size() > 0
            || empty_but_valid;
        if !usable {
            let message = result.errors.first().cloned().unwrap_or_else(|| {
                self.lang
                    .t(
                        "Nothing could be read at that path.",
                        "该路径下没有可读取的内容。",
                    )
                    .to_string()
            });
            self.tree_is_preview = false;
            self.status = Some((message, Instant::now()));
            return;
        }

        self.remember_current();
        self.install_tree(tree);
        let scanned = self.tree.as_ref().expect("just installed");
        let elapsed = scanned.elapsed_ms;
        let size = scanned.total_size();
        let files = scanned.total_files();
        let cancelled = scanned.cancelled;
        if !cancelled {
            self.save_snapshot();
        }

        let mut message = match self.lang {
            Lang::En => format!(
                "Scanned {} — {} in {} files ({})",
                shorten(&self.path_input, 60),
                human_size(size),
                human_count(files),
                human_duration(elapsed)
            ),
            Lang::ZhCn => format!(
                "扫描完成 {} — {}，{} 个文件（{}）",
                shorten(&self.path_input, 60),
                human_size(size),
                human_count(files),
                human_duration(elapsed)
            ),
        };
        if cancelled {
            message.push_str(self.lang.t(
                " · stopped early, figures are partial",
                " · 已提前停止，数据不完整",
            ));
        }
        self.status = Some((message, Instant::now()));
    }

    /// Keeps the current tree for instant switching, newest first, at most four.
    pub(crate) fn remember_current(&mut self) {
        if self.tree_is_preview {
            self.tree = None;
            return;
        }
        let Some(tree) = self.tree.take() else { return };
        if tree.cancelled {
            return;
        }
        self.cache.retain(|(path, _)| path != &tree.root_path);
        self.cache.push((tree.root_path.clone(), tree));
        if self.cache.len() > 4 {
            self.cache.remove(0);
        }
    }

    pub(crate) fn install_tree(&mut self, tree: Tree) {
        self.generation += 1;
        let root = tree.root;
        let previous = self.tree.take();
        let same_root = previous
            .as_ref()
            .map(|old| old.root_path == tree.root_path)
            .unwrap_or(false);
        if same_root {
            let old = previous.as_ref().expect("checked above");
            let active = self.active.min(self.views.len().saturating_sub(1));
            let mut views = Vec::with_capacity(self.views.len());
            for view in &self.views {
                let focus = tree.find_path(&old.path_of(view.focus)).unwrap_or(root);
                let mut next = View::new(focus);
                next.filter_text = view.filter_text.clone();
                next.filter = view.filter.clone();
                next.depth_limit = view.depth_limit;
                views.push(next);
            }
            self.views = views;
            self.active = active;
        } else {
            self.views = (0..self.layout.count()).map(|_| View::new(root)).collect();
            self.active = 0;
        }
        self.top_files = tree.largest_files(18);
        self.tree = Some(tree);
        self.tree_is_preview = false;
        self.recompute_tags();
    }
}
