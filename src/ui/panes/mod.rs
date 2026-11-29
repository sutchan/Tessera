//! Multi-view treemap panes: layout, per-pane header, interaction and tooltip.

use eframe::egui::{self, Rect};

use crate::app::{App, ViewLayout};

const HEADER: f32 = 21.0;
const GAP: f32 = 7.0;

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    let area = ui.available_rect_before_wrap();
    let rects = split(area, app.layout);
    for (index, rect) in rects.into_iter().enumerate() {
        if index >= app.views.len() {
            break;
        }
        pane(app, ui, rect, index);
    }
}

fn split(area: Rect, layout: ViewLayout) -> Vec<Rect> {
    let gap = GAP;
    match layout {
        ViewLayout::One => vec![area],
        ViewLayout::Two => {
            let width = ((area.width() - gap) / 2.0).max(40.0);
            vec![
                Rect::from_min_size(area.min, egui::vec2(width, area.height())),
                Rect::from_min_max(egui::pos2(area.min.x + width + gap, area.min.y), area.max),
            ]
        }
        ViewLayout::Quad => {
            let width = ((area.width() - gap) / 2.0).max(40.0);
            let height = ((area.height() - gap) / 2.0).max(40.0);
            let xs = [area.min.x, area.min.x + width + gap];
            let ys = [area.min.y, area.min.y + height + gap];
            let mut out = Vec::with_capacity(4);
            for y in ys {
                for x in xs {
                    out.push(Rect::from_min_size(
                        egui::pos2(x, y),
                        egui::vec2(width, height),
                    ));
                }
            }
            out
        }
    }
}

mod header;
mod pane;
mod path;

pub(crate) use pane::pane;
