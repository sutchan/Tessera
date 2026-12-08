//! Interface tab: panel visibility, default depth and volume-switch tips.

use eframe::egui::{self, RichText};

use tessera::i18n::Lang;

use crate::app::Settings;
use crate::ui::theme::Palette;

use super::title;

pub(crate) fn interface(ui: &mut egui::Ui, draft: &mut Settings, lang: Lang, palette: Palette) {
    title(ui, lang.t("Panels", "面板"));
    ui.push_id("settings-show-sidebar", |ui| {
        ui.checkbox(
            &mut draft.show_sidebar,
            lang.t("Show the disk-volume sidebar", "显示左侧磁盘卷栏"),
        )
        .on_hover_text(lang.t(
            "The top-left volume chip stays available when the sidebar is hidden.",
            "隐藏侧栏后，左上角的磁盘卷按钮仍然可用。",
        ));
    });
    ui.push_id("settings-show-details", |ui| {
        ui.checkbox(
            &mut draft.show_details,
            lang.t("Show the details panel", "显示右侧详情面板"),
        );
    });

    ui.add_space(10.0);
    ui.separator();
    ui.add_space(6.0);
    title(ui, lang.t("Default zoom depth", "默认缩放深度"));
    ui.horizontal(|ui| {
        ui.push_id("settings-default-depth", |ui| {
            ui.add(
                egui::DragValue::new(&mut draft.default_depth)
                    .range(1..=9)
                    .speed(1.0),
            );
        });
        ui.label(lang.t("levels", "层"));
    });
    ui.label(
        RichText::new(lang.t(
            "Applies to the current views and every new scan. The filter bar can still adjust depth per view.",
            "立即应用到当前视图和之后的新扫描；每个视图仍可在过滤栏单独调整。",
        ))
        .size(10.5)
        .color(palette.dim),
    );

    ui.add_space(10.0);
    ui.separator();
    ui.add_space(6.0);
    title(ui, lang.t("Volume switching", "磁盘卷切换"));
    ui.label(lang.t(
        "Click the chip at the top-left to pick a volume. Double-click it (or the Tessera name) to scan the next volume directly.",
        "单击左上角磁盘卷按钮可选择卷；双击该按钮或 Tessera 名称，直接扫描下一个磁盘卷。",
    ));
    ui.label(
        RichText::new(lang.t(
            "The setting button at the top-right opens this window.",
            "右上角放大的设置按钮用于打开本窗口。",
        ))
        .size(10.5)
        .color(palette.dim),
    );
}
