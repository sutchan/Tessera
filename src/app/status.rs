use super::*;

use std::time::Duration;

use eframe::egui::{self, RichText};

use spacehound::format::{human_count, human_duration, human_size};

use crate::ui::text::fit;

impl App {
    pub(crate) fn draw_status(&mut self, ui: &mut egui::Ui) {
        let palette = self.palette;
        let tiles: usize = self
            .layout
            .count()
            .min(self.views.len())
            .checked_sub(1)
            .map(|last| self.views[..=last].iter().map(|v| v.tiles.len()).sum())
            .unwrap_or(0);
        let mut toggle_theme = false;
        egui::Panel::bottom("status")
            .exact_size(28.0)
            .frame(
                egui::Frame::NONE
                    .fill(palette.panel)
                    .inner_margin(egui::Margin {
                        left: 10,
                        right: 10,
                        top: 4,
                        bottom: 4,
                    }),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if let Some((message, at)) = &self.status {
                        let color = if at.elapsed() < Duration::from_secs(8) {
                            palette.text
                        } else {
                            palette.dim
                        };
                        ui.label(
                            RichText::new(fit(message, 720.0, 11.5))
                                .size(11.5)
                                .color(color),
                        );
                    } else if let Some(tree) = &self.tree {
                        ui.label(
                            RichText::new(format!(
                                "{}  ·  {} files  ·  {} folders  ·  scanned in {}",
                                human_size(tree.total_size()),
                                human_count(tree.total_files()),
                                human_count(tree.total_dirs()),
                                human_duration(tree.elapsed_ms)
                            ))
                            .size(11.5)
                            .color(palette.dim),
                        );
                    } else {
                        ui.label(RichText::new("Ready").size(11.5).color(palette.dim));
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!(
                                "{} v{}  ·  {} tiles",
                                spacehound::APP_NAME,
                                env!("CARGO_PKG_VERSION"),
                                tiles
                            ))
                            .size(11.0)
                            .color(palette.dim),
                        );
                        if ui
                            .add(egui::Button::new(
                                RichText::new(self.theme.button_label()).size(11.0),
                            ))
                            .clicked()
                        {
                            toggle_theme = true;
                        }
                        if let Some(tree) = &self.tree {
                            if tree.permission_errors > 0 {
                                ui.label(
                                    RichText::new(format!("{} unreadable", tree.permission_errors))
                                        .size(11.0)
                                        .color(palette.error),
                                );
                            }
                        }
                    });
                });
            });
        if toggle_theme {
            self.theme = self.theme.toggle();
        }
    }
}
