use eframe::egui::{self, RichText};

use tessera::format::{human_size, percent};
use tessera::model::NodeId;

use super::rows::row;
use super::DetailsData;

/// Returns `Some((id, zoom))` after a child row is activated.
pub(super) fn show(ui: &mut egui::Ui, data: &DetailsData) -> Option<(NodeId, bool)> {
    let palette = data.palette;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(data.lang.t("Contents", "内容"))
                .strong()
                .size(12.5),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(if data.child_total > data.children.len() {
                    format!("{} of {}", data.children.len(), data.child_total)
                } else {
                    data.child_total.to_string()
                })
                .size(10.5)
                .color(palette.dim),
            );
        });
    });
    ui.add_space(2.0);
    if data.child_total > 200 {
        let message = match data.lang {
            tessera::i18n::Lang::En => {
                format!("Showing the largest 200 of {} entries.", data.child_total)
            }
            tessera::i18n::Lang::ZhCn => {
                format!("共 {} 项，显示其中最大的 200 项。", data.child_total)
            }
        };
        ui.label(RichText::new(message).size(10.0).color(palette.dim));
    }

    let mut action = None;
    for (id, name, size, color, _is_dir) in &data.children {
        let response = ui
            .push_id(("details-child", *id), |ui| {
                row(
                    ui,
                    name,
                    human_size(*size),
                    Some(percent(*size, data.focus_size)),
                    *color,
                    data.selected == Some(*id),
                    palette,
                    data.lang,
                )
            })
            .inner;
        if response.double_clicked() {
            action = Some((*id, true));
        } else if response.clicked() {
            action = Some((*id, false));
        }
    }
    if data.children.is_empty() {
        let message = if data.focus_is_dir {
            data.lang.t(
                "Empty, or everything is filtered out.",
                "这里为空，或所有内容都被过滤了。",
            )
        } else {
            data.lang.t(
                "This is a file, not a folder. Its size and location are shown above.",
                "这是一个文件，不是文件夹；大小与位置见上方。",
            )
        };
        ui.label(RichText::new(message).size(11.0).color(palette.dim));
    }
    action
}
