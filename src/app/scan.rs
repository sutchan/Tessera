use super::*;

use std::path::PathBuf;
use std::time::{Duration, Instant};

use eframe::egui;

use spacehound::format::{human_count, human_duration, human_size};
use spacehound::model::Tree;
use spacehound::scanner::{Progress, ScanOptions, ScanResult, Scanner};

use crate::ui::text::shorten;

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
            self.status = Some((format!("No such path: {}", path.display()), Instant::now()));
            return;
        }
        self.path_input = path.display().to_string();
        if let Some(scanner) = self.scanner.take() {
            scanner.cancel();
        }

        let mut options = ScanOptions::new(path.clone());
        options.streams = self.scan_streams;
        match Scanner::start(options) {
            Ok(scanner) => {
                self.scanner = Some(scanner);
                self.progress = Progress::default();
                self.status = Some((format!("Scanning {}", path.display()), Instant::now()));
                ctx.request_repaint();
            }
            Err(err) => {
                self.status = Some((
                    format!("Cannot scan {}: {err}", path.display()),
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
            self.status = Some(("Stopping scan…".to_string(), Instant::now()));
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

    pub(crate) fn poll_scanner(&mut self, ctx: &egui::Context) {
        let Some(scanner) = &self.scanner else {
            return;
        };
        if !scanner.is_finished() {
            self.progress = scanner.snapshot();
            ctx.request_repaint_after(Duration::from_millis(120));
            return;
        }
        let scanner = self.scanner.take().expect("checked above");
        if let Some(result) = scanner.take_result() {
            self.apply_result(result);
        }
        ctx.request_repaint();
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
            let message = result
                .errors
                .first()
                .cloned()
                .unwrap_or_else(|| "Nothing could be read at that path.".to_string());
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

        let mut message = format!(
            "Scanned {} — {} in {} files ({})",
            shorten(&self.path_input, 60),
            human_size(size),
            human_count(files),
            human_duration(elapsed)
        );
        if cancelled {
            message.push_str(" · stopped early, figures are partial");
        }
        self.status = Some((message, Instant::now()));
    }

    /// Keeps the current tree for instant switching, newest first, at most four.
    pub(crate) fn remember_current(&mut self) {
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
        self.views = (0..self.layout.count()).map(|_| View::new(root)).collect();
        self.active = 0;
        self.top_files = tree.largest_files(18);
        self.tree = Some(tree);
        self.recompute_tags();
    }
}
