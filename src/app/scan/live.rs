//! Live scan polling and fresh shallow trees for the UI.

use std::time::{Duration, Instant};

use eframe::egui;

use spacehound::model::Tree;

use crate::app::View;

use super::App;

impl App {
    pub(crate) fn poll_scanner(&mut self, ctx: &egui::Context) {
        let Some(scanner) = &self.scanner else {
            return;
        };
        if !scanner.is_finished() {
            self.progress = scanner.snapshot();
            // Show the first shallow tree as soon as the root exists, then
            // refresh it on a steady cadence while the worker keeps walking.
            if self.tree.is_none() || self.last_preview.elapsed() >= Duration::from_millis(260) {
                if let Some(tree) = scanner.preview() {
                    self.install_preview(tree);
                }
                self.last_preview = Instant::now();
            }
            let delay = if self.tree.is_none() { 16 } else { 120 };
            ctx.request_repaint_after(Duration::from_millis(delay));
            return;
        }
        let scanner = self.scanner.take().expect("checked above");
        if let Some(result) = scanner.take_result() {
            self.apply_result(result);
        }
        ctx.request_repaint();
    }

    pub(crate) fn install_preview(&mut self, tree: Tree) {
        let root = tree.root;
        let same_root = self
            .tree
            .as_ref()
            .map(|current| current.root_path == tree.root_path)
            .unwrap_or(false);
        if !same_root {
            self.views = (0..self.layout.count()).map(|_| View::new(root)).collect();
            self.active = 0;
        } else {
            for view in &mut self.views {
                if view.focus as usize >= tree.nodes.len() {
                    view.focus = root;
                    view.history.clear();
                    view.selected = None;
                    view.hovered = None;
                }
            }
        }
        self.generation += 1;
        self.top_files = tree.largest_files(18);
        self.tree = Some(tree);
        self.tree_is_preview = true;
        self.recompute_tags();
    }
}
