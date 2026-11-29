use std::path::PathBuf;
use std::time::Instant;

use spacehound::model::{NodeId, Tree};
use spacehound::scanner::{Progress, Scanner};
use spacehound::tags::{self, TagSet};

use crate::fonts;
use crate::ui::dialogs::{ExportDialog, Picker, TagDialog};
use crate::ui::theme::{Palette, ThemeMode};

use super::home_dir;
#[cfg(feature = "screenshot")]
use super::state::ShotState;
use super::state::{DiskInfo, View, ViewLayout};

pub struct App {
    pub theme: ThemeMode,
    pub palette: Palette,
    pub(crate) applied_theme: Option<ThemeMode>,

    pub path_input: String,
    pub tree: Option<Tree>,
    pub generation: u64,

    pub views: Vec<View>,
    pub active: usize,
    pub layout: ViewLayout,

    pub scanner: Option<Scanner>,
    pub progress: Progress,
    pub pending_scan: Option<PathBuf>,
    /// Count NTFS alternate data streams on the next scan.
    pub scan_streams: bool,

    pub tags: TagSet,
    pub tag_hits: Vec<u16>,
    pub tag_dialog: Option<TagDialog>,

    pub top_files: Vec<NodeId>,

    /// Finished scans kept in memory so switching back is instant.
    pub cache: Vec<(PathBuf, Tree)>,
    /// Whether the on-disk snapshot from a previous session exists.
    pub snapshot_available: bool,

    pub disks: Vec<DiskInfo>,
    pub picker_open: bool,
    pub picker: Picker,
    pub export: Option<ExportDialog>,
    pub help_open: bool,
    pub status: Option<(String, Instant)>,
    pub frames: u64,

    #[cfg(feature = "screenshot")]
    pub(crate) shot: Option<ShotState>,
}

impl App {
    pub(crate) fn new(
        cc: &eframe::CreationContext<'_>,
        start_path: Option<PathBuf>,
        shot_path: Option<PathBuf>,
        view_count: usize,
    ) -> Self {
        fonts::install(&cc.egui_ctx);
        #[cfg(not(feature = "screenshot"))]
        let _ = &shot_path;

        let theme = ThemeMode::Dark;
        let palette = Palette::new(theme);
        let layout = ViewLayout::from_count(view_count);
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
            views: (0..layout.count()).map(|_| View::new(0)).collect(),
            active: 0,
            layout,
            scanner: None,
            progress: Progress::default(),
            pending_scan: start_path.clone().filter(|path| path.exists()),
            scan_streams: false,
            tags: TagSet::load_or_default(&tags::config_path()),
            tag_hits: Vec::new(),
            tag_dialog: None,
            top_files: Vec::new(),
            cache: Vec::new(),
            snapshot_available: spacehound::cache::default_path().exists(),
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
        if app.tags.is_empty() {
            // Persist the starter tags once so the file can be edited by hand.
            let _ = app.tags.save(&tags::config_path());
        }
        app
    }

    // ----- views --------------------------------------------------------

    pub fn view(&self) -> &View {
        &self.views[self.active]
    }

    pub fn set_layout(&mut self, layout: ViewLayout) {
        if self.layout == layout {
            return;
        }
        self.layout = layout;
        let focus = self.tree.as_ref().map(|tree| tree.root).unwrap_or(0);
        while self.views.len() < layout.count() {
            self.views.push(View::new(focus));
        }
        if self.active >= layout.count() {
            self.active = 0;
        }
    }

    pub fn set_view(&mut self, index: usize) -> bool {
        if index < self.views.len() && index < self.layout.count() && self.active != index {
            self.active = index;
            return true;
        }
        false
    }
}
