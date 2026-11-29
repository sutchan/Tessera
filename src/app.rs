//! Application state and the egui update loop.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use eframe::egui::{self, FontId, Pos2, Rect, RichText, Stroke, StrokeKind};

use spacehound::filter::{filtered_sizes, Filter};
use spacehound::format::{human_count, human_duration, human_size, percent};
use spacehound::model::{NodeId, Tree};
use spacehound::scanner::{Progress, ScanOptions, ScanResult, Scanner};

use crate::fonts;
use crate::ui::dialogs::{ExportDialog, ExportKind, Picker};
use crate::ui::panels;
use crate::ui::text::{fit, shorten};
use crate::ui::theme::{self, Palette, ThemeMode};
use crate::ui::treemap_view::{self, DrawnTile, Input};

pub fn run(start_path: Option<PathBuf>, shot_path: Option<PathBuf>) -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 820.0])
            .with_min_inner_size([880.0, 560.0])
            .with_title(format!(
                "{} — {}",
                spacehound::APP_NAME,
                spacehound::APP_TAGLINE
            )),
        ..Default::default()
    };

    let start = start_path.clone();
    eframe::run_native(
        spacehound::APP_NAME,
        options,
        Box::new(
            move |cc| -> Result<Box<dyn eframe::App>, Box<dyn std::error::Error + Send + Sync>> {
                Ok(Box::new(App::new(cc, start.clone(), shot_path.clone())))
            },
        ),
    )
}

#[derive(Clone)]
pub struct DiskInfo {
    pub label: String,
    pub mount: PathBuf,
    pub total: u64,
    pub free: u64,
    pub removable: bool,
    pub kind: String,
}

impl DiskInfo {
    pub fn list() -> Vec<Self> {
        let mut out = Vec::new();
        if let Ok(disks) = sysinfo::Disks::new_with_refreshed_list() {
            for disk in &disks {
                let total = disk.total_space();
                if total == 0 {
                    continue;
                }
                let mount = disk.mount_point().to_path_buf();
                let name = disk.name().to_string_lossy().trim().to_string();
                out.push(Self {
                    label: if name.is_empty() {
                        mount.display().to_string()
                    } else {
                        name
                    },
                    mount,
                    total,
                    free: disk.available_space(),
                    removable: disk.is_removable(),
                    kind: format!("{:?}", disk.kind()),
                });
            }
        }
        out.sort_by(|a, b| a.mount.cmp(&b.mount));
        out.dedup_by(|a, b| a.mount == b.mount);
        out
    }

    pub fn used(&self) -> u64 {
        self.total.saturating_sub(self.free)
    }

    pub fn used_fraction(&self) -> f32 {
        if self.total == 0 {
            0.0
        } else {
            (self.used() as f64 / self.total as f64) as f32
        }
    }
}

#[cfg(feature = "screenshot")]
struct ShotState {
    path: PathBuf,
    requested: bool,
    done: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

pub struct App {
    pub theme: ThemeMode,
    pub palette: Palette,
    applied_theme: Option<ThemeMode>,

    pub path_input: String,
    pub tree: Option<Tree>,
    pub generation: u64,
    pub focus: NodeId,
    pub selected: Option<NodeId>,
    pub history: Vec<NodeId>,

    pub scanner: Option<Scanner>,
    pub progress: Progress,
    pub pending_scan: Option<PathBuf>,

    pub filter_text: String,
    pub filter: Filter,
    pub filtered: Vec<u64>,
    filter_key: Option<(u64, String)>,

    pub tiles: Vec<DrawnTile>,
    pub hovered: Option<NodeId>,
    pub pointer: Option<Pos2>,
    pub depth_limit: u8,
    pub top_files: Vec<NodeId>,

    pub disks: Vec<DiskInfo>,
    pub picker_open: bool,
    pub picker: Picker,
    pub export: Option<ExportDialog>,
    pub help_open: bool,
    pub status: Option<(String, Instant)>,
    pub frames: u64,

    #[cfg(feature = "screenshot")]
    shot: Option<ShotState>,
}

impl App {
    fn new(
        cc: &eframe::CreationContext<'_>,
        start_path: Option<PathBuf>,
        shot_path: Option<PathBuf>,
    ) -> Self {
        fonts::install(&cc.egui_ctx);
        #[cfg(not(feature = "screenshot"))]
        let _ = &shot_path;

        let theme = ThemeMode::Dark;
        let palette = Palette::new(theme);
        let start_dir = start_path
            .clone()
            .filter(|path| path.exists())
            .unwrap_or_else(home_dir);

        let mut app = Self {
            theme,
            palette,
            applied_theme: None,
            path_input: start_dir.display().to_string(),
            tree: None,
            generation: 0,
            focus: 0,
            selected: None,
            history: Vec::new(),
            scanner: None,
            progress: Progress::default(),
            pending_scan: start_path.clone().filter(|path| path.exists()),
            filter_text: String::new(),
            filter: Filter::default(),
            filtered: Vec::new(),
            filter_key: None,
            tiles: Vec::new(),
            hovered: None,
            pointer: None,
            depth_limit: 4,
            top_files: Vec::new(),
            disks: DiskInfo::list(),
            picker_open: false,
            picker: Picker::new(&start_dir),
            export: None,
            help_open: false,
            status: if start_path.is_some()
                && !start_path.as_ref().map(|p| p.exists()).unwrap_or(false)
            {
                Some((
                    "That path does not exist — pick another folder.".to_string(),
                    Instant::now(),
                ))
            } else {
                None
            },
            frames: 0,
            #[cfg(feature = "screenshot")]
            shot: shot_path.map(|path| ShotState {
                path,
                requested: false,
                done: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
            }),
        };

        if let Some(path) = start_path {
            app.path_input = path.display().to_string();
        }
        app
    }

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

        match Scanner::start(ScanOptions::new(path.clone())) {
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

    fn poll_scanner(&mut self, ctx: &egui::Context) {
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

    fn apply_result(&mut self, result: ScanResult) {
        let tree = result.tree;
        let usable =
            tree.nodes.len() > 1 || !tree.node(tree.root).is_dir() || tree.total_size() > 0;
        if !usable {
            let message = result
                .errors
                .first()
                .cloned()
                .unwrap_or_else(|| "Nothing could be read at that path.".to_string());
            self.status = Some((message, Instant::now()));
            return;
        }

        self.generation += 1;
        let elapsed = tree.elapsed_ms;
        let size = tree.total_size();
        let files = tree.total_files();
        let cancelled = tree.cancelled;
        self.focus = tree.root;
        self.selected = None;
        self.history.clear();
        self.hovered = None;
        self.tiles.clear();
        self.filter_key = None;
        self.top_files = tree.largest_files(18);
        self.tree = Some(tree);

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

    // ----- navigation ---------------------------------------------------

    pub fn focus_node(&mut self, id: NodeId) {
        if id == self.focus {
            return;
        }
        if self.tree.is_some() {
            self.history.push(self.focus);
            self.focus = id;
            self.selected = None;
            self.hovered = None;
        }
    }

    pub fn go_up(&mut self) {
        let Some(tree) = &self.tree else { return };
        if let Some(parent) = tree.node(self.focus).parent {
            self.focus_node(parent);
        }
    }

    pub fn go_back(&mut self) {
        if let Some(previous) = self.history.pop() {
            if self.tree.is_some() {
                self.focus = previous;
                self.selected = None;
                self.hovered = None;
            }
        }
    }

    pub fn reveal(&mut self, id: NodeId) {
        let Some(tree) = &self.tree else { return };
        if !tree.node(id).is_dir() {
            if let Some(parent) = tree.node(id).parent {
                self.focus_node(parent);
                self.selected = Some(id);
                return;
            }
        }
        self.focus_node(id);
    }

    // ----- filters ------------------------------------------------------

    pub fn apply_filter(&mut self) {
        self.filter = Filter::parse(&self.filter_text);
        self.filter_key = None;
    }

    pub fn clear_filter(&mut self) {
        self.filter_text.clear();
        self.apply_filter();
    }

    fn ensure_filtered(&mut self) {
        let key = (self.generation, self.filter_text.clone());
        if self.filter_key.as_ref() == Some(&key) {
            return;
        }
        if let Some(tree) = &self.tree {
            self.filtered = filtered_sizes(tree, &self.filter);
        } else {
            self.filtered.clear();
        }
        self.filter_key = Some(key);
    }

    // ----- status -------------------------------------------------------

    pub fn set_status(&mut self, message: impl Into<String>) {
        self.status = Some((message.into(), Instant::now()));
    }

    // ----- egui ---------------------------------------------------------

    fn handle_dropped_files(&mut self, ctx: &egui::Context) {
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

    fn handle_keys(&mut self, ctx: &egui::Context) {
        let typing = ctx.egui_wants_keyboard_input();
        ctx.input_mut(|input| {
            if input.key_pressed(egui::Key::F5) {
                self.rescan();
            }
            if input.modifiers.command && input.key_pressed(egui::Key::O) {
                self.open_picker();
            }
        });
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
        self.picker = Picker::new(Path::new(&self.path_input));
        self.picker_open = true;
    }

    pub fn export_to(&mut self, kind: ExportKind, path: &Path) -> Result<String, String> {
        let Some(tree) = &self.tree else {
            return Err("There is nothing to export yet.".to_string());
        };
        let min_size = self.filter.min_size.unwrap_or(0);
        let options = spacehound::export::ExportOptions {
            max_depth: None,
            min_size,
        };
        let outcome = match kind {
            ExportKind::Json => spacehound::export::write_json(tree, path, options)
                .map(|bytes| {
                    format!(
                        "JSON report written to {} ({})",
                        path.display(),
                        human_size(bytes)
                    )
                })
                .map_err(|err| format!("Could not write {}: {err}", path.display())),
            ExportKind::Csv => spacehound::export::write_csv(tree, path, None, 0)
                .map(|rows| format!("CSV report written to {} ({} rows)", path.display(), rows))
                .map_err(|err| format!("Could not write {}: {err}", path.display())),
        };
        outcome
    }

    fn draw_center(&mut self, ui: &mut egui::Ui) {
        self.ensure_filtered();
        let palette = self.palette;
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(palette.panel).inner_margin(8.0))
            .show(ui, |ui| {
                panels::breadcrumbs(self, ui);
                ui.add_space(3.0);
                panels::filter_bar(self, ui);
                ui.add_space(5.0);

                if self.tree.is_none() {
                    self.empty_state(ui);
                    return;
                }
                let size = ui.available_size();
                let (response, painter) = ui.allocate_painter(size, egui::Sense::click());
                painter.rect_filled(response.rect, 0.0, palette.canvas);
                self.paint_treemap(ui, &painter, response.rect, &response);
            });
    }

    fn paint_treemap(
        &mut self,
        ui: &mut egui::Ui,
        painter: &egui::Painter,
        area: Rect,
        response: &egui::Response,
    ) {
        let Some(tree) = &self.tree else { return };
        let filter_active = !self.filter.is_empty();
        let input = Input {
            tree,
            filtered: &self.filtered,
            filter_active,
            focus: self.focus,
            depth_limit: self.depth_limit,
        };
        let mut tiles = std::mem::take(&mut self.tiles);
        treemap_view::draw(painter, area, &self.palette, &input, &mut tiles);
        self.tiles = tiles;

        let pointer = ui
            .input(|input| input.pointer.hover_pos())
            .filter(|pos| area.contains(*pos));
        self.pointer = pointer;
        let hovered = pointer.and_then(|pos| {
            self.tiles
                .iter()
                .rev()
                .find(|tile| tile.rect.contains(pos))
                .map(|tile| tile.id)
        });
        self.hovered = hovered;

        let focus_size = tree.node(self.focus).size;
        let enter = response.double_clicked()
            && hovered
                .map(|id| tree.node(id).is_dir() && id != self.focus)
                .unwrap_or(false);
        let single_click = response.clicked() && !response.double_clicked();

        if let Some(id) = hovered {
            if let Some(tile) = self.tiles.iter().rev().find(|tile| tile.id == id).copied() {
                painter.rect_filled(tile.rect, 1.0, self.palette.hover_fill);
                treemap_view::outline(painter, tile.rect, self.palette.hover_stroke, 1.5);
            }
            if tree.node(id).is_dir() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
        }
        if let Some(id) = self.selected {
            if let Some(tile) = self.tiles.iter().rev().find(|tile| tile.id == id).copied() {
                treemap_view::outline(painter, tile.rect, self.palette.selected, 2.0);
            }
        }

        if enter {
            if let Some(id) = hovered {
                self.focus_node(id);
            }
        } else if single_click {
            self.selected = hovered;
        }

        if let (Some(id), Some(pos)) = (hovered, pointer) {
            self.paint_tooltip(painter, area, id, pos, focus_size, filter_active);
        }
    }

    fn paint_tooltip(
        &self,
        painter: &egui::Painter,
        area: Rect,
        id: NodeId,
        pointer: Pos2,
        focus_size: u64,
        filter_active: bool,
    ) {
        let Some(tree) = &self.tree else { return };
        let node = tree.node(id);
        let palette = self.palette;
        let path = tree.path_string(id);
        let mut lines = vec![fit(&path, 460.0, 11.5)];
        if node.is_dir() {
            lines.push(format!(
                "{}  ·  {} of view  ·  {} files in {} folders",
                human_size(node.size),
                percent(node.size, focus_size),
                human_count(node.files),
                human_count(node.dirs)
            ));
            lines.push("Double-click to zoom in".to_string());
        } else {
            lines.push(format!(
                "{}  ·  {} of view  ·  {}",
                human_size(node.size),
                percent(node.size, focus_size),
                node.category.label()
            ));
        }
        if filter_active {
            let kept = self.filtered.get(id as usize).copied().unwrap_or(0);
            if kept != node.size {
                lines.push(format!("Filter keeps {}", human_size(kept)));
            }
        }

        let galley = painter.layout(
            lines.join("\n"),
            FontId::proportional(11.5),
            palette.text,
            460.0,
        );
        let size = galley.size() + egui::vec2(16.0, 12.0);
        let mut position = pointer + egui::vec2(16.0, 18.0);
        if position.x + size.x > area.right() {
            position.x = (pointer.x - size.x - 16.0).max(area.left() + 4.0);
        }
        if position.y + size.y > area.bottom() {
            position.y = (area.bottom() - size.y - 6.0).max(area.top() + 4.0);
        }
        let rect = Rect::from_min_size(position, size);
        painter.rect_filled(rect.translate(egui::vec2(2.0, 3.0)), 6.0, palette.shadow);
        painter.rect_filled(rect, 6.0, palette.panel);
        painter.rect_stroke(
            rect,
            6.0,
            Stroke::new(1.0, palette.border),
            StrokeKind::Inside,
        );
        painter.galley(rect.min + egui::vec2(8.0, 6.0), galley, palette.text);
    }

    fn empty_state(&mut self, ui: &mut egui::Ui) {
        let palette = self.palette;
        let height = ui.available_height();
        ui.allocate_ui_with_layout(
            egui::vec2(ui.available_width(), height),
            egui::Layout::top_down(egui::Align::Center),
            |ui| {
                ui.add_space((height * 0.16).max(12.0));
                ui.label(
                    RichText::new("Sniff out what is using your disk")
                        .size(25.0)
                        .strong()
                        .color(palette.accent),
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new("Drop a folder anywhere in this window, or start from a volume.")
                        .size(13.0)
                        .color(palette.dim),
                );
                ui.add_space(18.0);
                ui.horizontal(|ui| {
                    ui.add_space(ui.available_width() / 2.0 - 150.0);
                    if ui.button("Scan home folder").clicked() {
                        self.path_input = home_dir().display().to_string();
                        self.request_scan(home_dir());
                    }
                    if ui.button("Choose folder…").clicked() {
                        self.open_picker();
                    }
                });
                ui.add_space(26.0);
                ui.label(
                    RichText::new(
                        "Everything stays local: one scan, one window, no indexing service.",
                    )
                    .size(11.5)
                    .color(palette.dim),
                );
            },
        );
    }

    fn draw_overlays(&mut self, ctx: &egui::Context) {
        if self.scanner.is_none() {
            return;
        }
        let palette = self.palette;
        let progress = self.progress.clone();
        egui::Area::new(egui::Id::unique("scan-overlay"))
            .anchor(egui::Align2::RIGHT_BOTTOM, egui::vec2(-18.0, -42.0))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                egui::Frame::NONE
                    .fill(palette.panel)
                    .stroke(Stroke::new(1.0, palette.border))
                    .corner_radius(8)
                    .inner_margin(10.0)
                    .show(ui, |ui| {
                        ui.set_width(330.0);
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label(RichText::new("Scanning").strong());
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui.button("Stop").clicked() {
                                        self.stop_scan();
                                    }
                                },
                            );
                        });
                        ui.add_space(4.0);
                        ui.add(
                            egui::ProgressBar::new(0.0)
                                .desired_width(310.0)
                                .animate(true)
                                .show_percentage(),
                        );
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(format!(
                                "{}  ·  {} files  ·  {} folders  ·  {}",
                                human_size(progress.bytes),
                                human_count(progress.files),
                                human_count(progress.dirs),
                                human_duration(progress.elapsed.as_millis() as u64)
                            ))
                            .small()
                            .color(palette.dim),
                        );
                        if !progress.current_dir.is_empty() {
                            ui.label(
                                RichText::new(fit(&progress.current_dir, 310.0, 10.5))
                                    .small()
                                    .color(palette.dim),
                            );
                        }
                    });
            });
    }

    fn draw_status(&mut self, ui: &mut egui::Ui) {
        let palette = self.palette;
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
                                self.tiles.len()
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

    fn draw_help(&mut self, ctx: &egui::Context) {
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
                ui.label("Backspace / Esc: up one level · F5: rescan · Ctrl+O: choose a folder");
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
    fn handle_shot(&mut self, ctx: &egui::Context) {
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
    fn handle_shot(&mut self, _ctx: &egui::Context) {}
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.frames += 1;
        if self.applied_theme != Some(self.theme) {
            theme::apply(&ctx, self.theme);
            self.palette = Palette::new(self.theme);
            self.applied_theme = Some(self.theme);
        }

        self.poll_scanner(&ctx);
        if let Some(path) = self.pending_scan.take() {
            self.start_scan(&ctx, path);
        }
        self.handle_dropped_files(&ctx);
        self.handle_keys(&ctx);

        self.draw_toolbar(ui);
        self.draw_sidebar(ui);
        self.draw_details(ui);
        self.draw_status(ui);
        self.draw_center(ui);

        crate::ui::dialogs::picker(self, &ctx);
        crate::ui::dialogs::export(self, &ctx);
        self.draw_help(&ctx);
        self.draw_overlays(&ctx);
        self.handle_shot(&ctx);

        if self
            .status
            .as_ref()
            .map(|(_, at)| at.elapsed() > Duration::from_secs(10))
            .unwrap_or(false)
        {
            self.status = None;
        }
    }
}

impl App {
    fn draw_toolbar(&mut self, ui: &mut egui::Ui) {
        panels::toolbar(self, ui);
    }

    fn draw_sidebar(&mut self, ui: &mut egui::Ui) {
        panels::sidebar(self, ui);
    }

    fn draw_details(&mut self, ui: &mut egui::Ui) {
        panels::details(self, ui);
    }
}

pub fn home_dir() -> PathBuf {
    if let Ok(value) = std::env::var("HOME") {
        if !value.is_empty() {
            return PathBuf::from(value);
        }
    }
    if let Ok(value) = std::env::var("USERPROFILE") {
        if !value.is_empty() {
            return PathBuf::from(value);
        }
    }
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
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
