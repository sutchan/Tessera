use super::*;

use std::path::Path;

use eframe::egui;

use crate::ui::dialogs::{ExportKind, Picker};
use spacehound::format::human_size;

impl App {
    // ----- egui ---------------------------------------------------------

    pub(crate) fn handle_dropped_files(&mut self, ctx: &egui::Context) {
        let dropped = ctx.input(|input| {
            input
                .raw
                .dropped_files
                .iter()
                .map(|file| file.path().to_path_buf())
                .collect::<Vec<_>>()
        });
        if let Some(path) = dropped.into_iter().next() {
            self.request_scan(path);
        }
    }

    pub(crate) fn handle_keys(&mut self, ctx: &egui::Context) {
        let typing = ctx.egui_wants_keyboard_input();
        let mut layout_request: Option<ViewLayout> = None;
        ctx.input_mut(|input| {
            if input.key_pressed(egui::Key::F5) {
                self.rescan();
            }
            if input.modifiers.command && input.key_pressed(egui::Key::O) {
                self.open_picker();
            }
            if input.modifiers.command {
                if input.key_pressed(egui::Key::Num1) {
                    layout_request = Some(ViewLayout::One);
                } else if input.key_pressed(egui::Key::Num2) {
                    layout_request = Some(ViewLayout::Two);
                } else if input.key_pressed(egui::Key::Num4) {
                    layout_request = Some(ViewLayout::Quad);
                }
            }
        });
        if let Some(layout) = layout_request {
            self.set_layout(layout);
        }
        if typing {
            return;
        }
        if ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
            if self.picker_open || self.help_open {
                self.picker_open = false;
                self.help_open = false;
            } else if self.scanner.is_some() {
                self.stop_scan();
            } else {
                self.go_up();
            }
        }
        if ctx.input(|input| input.key_pressed(egui::Key::Backspace)) {
            self.go_up();
        }
    }

    pub fn open_picker(&mut self) {
        self.picker = Picker::new(Path::new(&self.path_input), self.lang);
        self.picker_open = true;
    }

    pub fn export_to(&mut self, kind: ExportKind, path: &Path) -> Result<String, String> {
        let Some(tree) = &self.tree else {
            return Err(self
                .lang
                .t(
                    "There is nothing to export yet.",
                    "还没有可导出的扫描结果。",
                )
                .to_string());
        };
        let lang = self.lang;
        let min_size = self.view().filter.min_size.unwrap_or(0);
        let options = spacehound::export::ExportOptions {
            max_depth: None,
            min_size,
        };
        let outcome = match kind {
            ExportKind::Json => spacehound::export::write_json(tree, path, options)
                .map(|bytes| match lang {
                    spacehound::i18n::Lang::En => format!(
                        "JSON report written to {} ({})",
                        path.display(),
                        human_size(bytes)
                    ),
                    spacehound::i18n::Lang::ZhCn => format!(
                        "JSON 报告已写入 {}（{}）",
                        path.display(),
                        human_size(bytes)
                    ),
                })
                .map_err(|err| match lang {
                    spacehound::i18n::Lang::En => {
                        format!("Could not write {}: {err}", path.display())
                    }
                    spacehound::i18n::Lang::ZhCn => format!("无法写入 {}：{err}", path.display()),
                }),
            ExportKind::Csv => spacehound::export::write_csv(tree, path, None, 0)
                .map(|rows| match lang {
                    spacehound::i18n::Lang::En => {
                        format!("CSV report written to {} ({} rows)", path.display(), rows)
                    }
                    spacehound::i18n::Lang::ZhCn => {
                        format!("CSV 报告已写入 {}（{} 行）", path.display(), rows)
                    }
                })
                .map_err(|err| match lang {
                    spacehound::i18n::Lang::En => {
                        format!("Could not write {}: {err}", path.display())
                    }
                    spacehound::i18n::Lang::ZhCn => format!("无法写入 {}：{err}", path.display()),
                }),
            ExportKind::Html => {
                let view = self.view();
                let filtered = view.filter_active().then(|| view.filtered.clone());
                spacehound::export::write_html(tree, path, options, filtered.as_deref())
                    .map(|bytes| match lang {
                        spacehound::i18n::Lang::En => format!(
                            "HTML report written to {} ({})",
                            path.display(),
                            human_size(bytes)
                        ),
                        spacehound::i18n::Lang::ZhCn => format!(
                            "HTML 报告已写入 {}（{}）",
                            path.display(),
                            human_size(bytes)
                        ),
                    })
                    .map_err(|err| match lang {
                        spacehound::i18n::Lang::En => {
                            format!("Could not write {}: {err}", path.display())
                        }
                        spacehound::i18n::Lang::ZhCn => {
                            format!("无法写入 {}：{err}", path.display())
                        }
                    })
            }
        };
        outcome
    }
}
