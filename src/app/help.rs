use super::*;

#[cfg(feature = "screenshot")]
use std::path::Path;

use eframe::egui::{self, RichText};

impl App {
    pub(crate) fn draw_help(&mut self, ctx: &egui::Context) {
        if !self.help_open {
            return;
        }
        let palette = self.palette;
        let mut open = true;
        egui::Window::new(format!("About {}", spacehound::APP_NAME))
            .open(&mut open)
            .resizable(false)
            .collapsible(false)
            .default_width(520.0)
            .show(ctx, |ui| {
                ui.label(
                    RichText::new(spacehound::APP_TAGLINE)
                        .size(15.0)
                        .strong()
                        .color(palette.accent),
                );
                ui.label(
                    RichText::new(
                        "A cross-platform disk space treemap: every rectangle is a file or folder, \
                         its area proportional to the bytes it holds.",
                    )
                    .size(12.0)
                    .color(palette.dim),
                );
                ui.add_space(10.0);
                ui.label(RichText::new("Mouse").strong());
                ui.label("Single click selects · double-click a folder to zoom in · hover for details");
                ui.label(RichText::new("Keyboard").strong());
                ui.label(
                    "Backspace / Esc: up one level · F5: rescan · Ctrl+O: choose a folder · \
                     Ctrl+1 / Ctrl+2 / Ctrl+4: one, two or four views",
                );
                ui.add_space(10.0);
                ui.label(RichText::new("Filters").strong());
                ui.label(
                    RichText::new(
                        ">10mb   ≥ 10 MB\n<1kb    ≤ 1 KB\n*.mp4   only MP4 files\ntype:video,audio\nname:cache",
                    )
                    .monospace()
                    .size(11.5),
                );
                ui.add_space(10.0);
                ui.label(RichText::new("Color tags").strong());
                ui.label(
                    "Add a tag with a filter rule: matching files take its color, folders get a \
                     colored strip when tagged content lives inside. Saved to the platform \
                     config folder.",
                );
                ui.add_space(10.0);
                ui.label(
                    RichText::new(
                        "Symlinks are never followed; unreadable entries are counted, not fatal. \
                         Reports are written locally, nothing leaves this machine.",
                    )
                    .size(11.0)
                    .color(palette.dim),
                );
            });
        self.help_open = open;
    }

    #[cfg(feature = "screenshot")]
    pub(crate) fn handle_shot(&mut self, ctx: &egui::Context) {
        let Some(shot) = &mut self.shot else { return };
        if shot.done.load(std::sync::atomic::Ordering::SeqCst) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        if !shot.requested && self.frames > 12 && self.tree.is_some() {
            shot.requested = true;
            let path = shot.path.clone();
            let done = shot.done.clone();
            ctx.request_screenshot(move |image| {
                match save_png(&image, &path) {
                    Ok(()) => eprintln!("screenshot written to {}", path.display()),
                    Err(err) => eprintln!("screenshot failed: {err}"),
                }
                done.store(true, std::sync::atomic::Ordering::SeqCst);
            });
        }
        ctx.request_repaint_after(Duration::from_millis(50));
    }

    #[cfg(not(feature = "screenshot"))]
    pub(crate) fn handle_shot(&mut self, _ctx: &egui::Context) {}
}

#[cfg(feature = "screenshot")]
fn save_png(image: &egui::ColorImage, path: &Path) -> std::io::Result<()> {
    let [width, height] = image.size;
    let mut bytes = Vec::with_capacity(width * height * 4);
    for pixel in &image.pixels {
        let [r, g, b, a] = pixel.to_array();
        bytes.extend_from_slice(&[r, g, b, a]);
    }
    let buffer = image::RgbaImage::from_raw(width as u32, height as u32, bytes)
        .ok_or_else(|| std::io::Error::other("screenshot buffer size mismatch"))?;
    buffer
        .save(path)
        .map_err(|err| std::io::Error::other(err.to_string()))
}
