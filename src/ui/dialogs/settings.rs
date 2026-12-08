use eframe::egui::{self, RichText};

use tessera::i18n::Lang;

use crate::app::{App, Settings};

mod sections;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SettingsTab {
    General,
    Scan,
    Interface,
    About,
}

impl SettingsTab {
    const ALL: [Self; 4] = [Self::General, Self::Scan, Self::Interface, Self::About];

    fn from_index(index: u8) -> Self {
        Self::ALL
            .get(index as usize)
            .copied()
            .unwrap_or(Self::General)
    }

    fn index(self) -> u8 {
        match self {
            Self::General => 0,
            Self::Scan => 1,
            Self::Interface => 2,
            Self::About => 3,
        }
    }

    fn label(self, lang: Lang) -> &'static str {
        match self {
            Self::General => lang.t("General", "通用"),
            Self::Scan => lang.t("Scanning", "扫描"),
            Self::Interface => lang.t("Interface", "界面"),
            Self::About => lang.t("About", "关于"),
        }
    }
}

pub fn settings(app: &mut App, ctx: &egui::Context) {
    if !app.settings_open {
        return;
    }
    let lang = app.lang;
    let palette = app.palette;
    let mut open = true;
    let mut close = false;
    let mut reset = false;
    let mut draft = app.settings;
    let mut tab = SettingsTab::from_index(app.settings_tab);

    egui::Window::new(lang.t("Settings", "设置"))
        .id(egui::Id::unique("dialog-settings"))
        .open(&mut open)
        .resizable(true)
        .collapsible(false)
        .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
        .default_width(520.0)
        .min_width(460.0)
        .show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                for choice in SettingsTab::ALL {
                    ui.push_id(("settings-tab", choice.index()), |ui| {
                        ui.selectable_value(&mut tab, choice, choice.label(lang));
                    });
                }
            });
            ui.separator();

            egui::ScrollArea::vertical()
                .id_salt("settings-tab-scroll")
                .max_height(390.0)
                .auto_shrink([false, true])
                .show(ui, |ui| match tab {
                    SettingsTab::General => sections::general(ui, &mut draft, lang, palette),
                    SettingsTab::Scan => sections::scan(ui, &mut draft, lang, palette),
                    SettingsTab::Interface => sections::interface(ui, &mut draft, lang, palette),
                    SettingsTab::About => sections::about(ui, lang, palette),
                });

            ui.add_space(6.0);
            ui.separator();
            ui.horizontal(|ui| {
                if ui
                    .push_id("settings-reset-defaults", |ui| {
                        ui.button(lang.t("Reset defaults", "恢复默认"))
                    })
                    .inner
                    .clicked()
                {
                    reset = true;
                    tab = SettingsTab::General;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .push_id("settings-close", |ui| {
                            ui.add_sized(
                                [82.0, 26.0],
                                egui::Button::new(RichText::new(lang.t("Close", "关闭")).strong()),
                            )
                        })
                        .inner
                        .clicked()
                    {
                        close = true;
                    }
                });
            });
        });

    if reset {
        draft = Settings::default();
    }
    if draft != app.settings {
        let old = app.settings;
        app.settings = draft;
        app.lang = draft.lang;
        app.theme = draft.theme;
        if draft.default_depth != old.default_depth {
            for view in &mut app.views {
                view.depth_limit = draft.default_depth;
            }
        }
        app.save_settings();
    }
    app.settings_tab = tab.index();
    if close {
        open = false;
    }
    app.settings_open = open;
}
