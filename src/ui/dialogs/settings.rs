use eframe::egui::{self, RichText};

use tessera::i18n::Lang;

use crate::app::{App, Settings};
use crate::ui::theme::ThemeMode;

pub fn settings(app: &mut App, ctx: &egui::Context) {
    if !app.settings_open {
        return;
    }
    let lang = app.lang;
    let mut open = true;
    let mut close = false;
    let mut draft = app.settings;
    let mut reset = false;

    egui::Window::new(lang.t("Settings", "设置"))
        .id(egui::Id::unique("dialog-settings"))
        .open(&mut open)
        .resizable(false)
        .collapsible(false)
        .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
        .default_width(430.0)
        .show(ctx, |ui| {
            ui.label(RichText::new(lang.t("Appearance", "外观")).strong());
            ui.add_space(3.0);
            ui.horizontal(|ui| {
                ui.label(lang.t("Language", "语言"));
                egui::ComboBox::from_id_salt("settings-language")
                    .selected_text(draft.lang.label())
                    .show_ui(ui, |ui| {
                        for choice in Lang::ALL {
                            ui.selectable_value(&mut draft.lang, choice, choice.label());
                        }
                    });
                ui.add_space(12.0);
                ui.label(lang.t("Theme", "主题"));
                egui::ComboBox::from_id_salt("settings-theme")
                    .selected_text(draft.theme.label(draft.lang))
                    .show_ui(ui, |ui| {
                        for choice in ThemeMode::ALL {
                            ui.selectable_value(
                                &mut draft.theme,
                                choice,
                                choice.label(draft.lang),
                            );
                        }
                    });
            });

            ui.add_space(10.0);
            ui.separator();
            ui.add_space(6.0);
            ui.label(RichText::new(lang.t("Scanning", "扫描")).strong());
            ui.add_space(3.0);
            #[cfg(windows)]
            ui.checkbox(
                &mut draft.streams,
                lang.t("Count NTFS alternate data streams", "统计 NTFS 备用数据流"),
            )
            .on_hover_text(lang.t(
                "Slower: reads every file's named streams as well as its size.",
                "较慢：除文件大小外还会读取每个文件的命名数据流。",
            ));
            ui.checkbox(
                &mut draft.skip_hidden,
                lang.t("Skip dot-prefixed entries", "跳过以点开头的项目"),
            );
            ui.horizontal(|ui| {
                ui.label(lang.t("Scanner threads", "扫描线程"));
                ui.add(
                    egui::DragValue::new(&mut draft.threads)
                        .range(0..=64)
                        .speed(1.0),
                );
                if draft.threads == 0 {
                    ui.label(
                        RichText::new(lang.t("Auto (logical CPUs)", "自动（逻辑 CPU 数）"))
                            .size(10.5)
                            .color(app.palette.dim),
                    );
                }
            });

            ui.add_space(10.0);
            ui.separator();
            ui.add_space(6.0);
            ui.checkbox(
                &mut draft.restore_last,
                lang.t("Restore the last scan on launch", "启动时恢复上次扫描"),
            );

            ui.add_space(8.0);
            ui.label(
                RichText::new(lang.t(
                    "These preferences are saved for the next launch. Scan options apply to the next scan.",
                    "这些偏好会保存到下次启动；扫描选项从下一次扫描开始生效。",
                ))
                .size(10.5)
                .color(app.palette.dim),
            );

            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if ui
                    .push_id("settings-reset-defaults", |ui| {
                        ui.button(lang.t("Reset defaults", "恢复默认"))
                    })
                    .inner
                    .clicked()
                {
                    reset = true;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .push_id("settings-close", |ui| ui.button(lang.t("Close", "关闭")))
                        .inner
                        .clicked()
                    {
                        close = true;
                    }
                });
            });
        });

    if close {
        open = false;
    }
    if reset {
        draft = Settings::default();
    }
    if draft != app.settings {
        app.settings = draft;
        app.lang = draft.lang;
        app.theme = draft.theme;
        app.save_settings();
    }
    app.settings_open = open;
}
