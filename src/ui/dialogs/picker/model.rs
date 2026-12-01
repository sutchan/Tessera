use std::path::{Path, PathBuf};

use spacehound::i18n::Lang;

pub struct PickerEntry {
    pub name: String,
    pub path: PathBuf,
}

/// Upper bound on sub-folder rows rendered by the picker.
pub(super) const MAX_PICKER_DIRS: usize = 2_500;

pub struct Picker {
    pub cwd: PathBuf,
    pub input: String,
    pub entries: Vec<PickerEntry>,
    pub error: Option<String>,
    pub lang: Lang,
    /// The folder has more sub-folders than the picker lists.
    pub truncated: bool,
}

impl Picker {
    pub fn new(start: &Path, lang: Lang) -> Self {
        let start = if start.is_dir() {
            start.to_path_buf()
        } else if start.is_file() {
            start
                .parent()
                .map(Path::to_path_buf)
                .unwrap_or_else(crate::app::home_dir)
        } else {
            crate::app::home_dir()
        };
        let mut picker = Self {
            cwd: start,
            input: String::new(),
            entries: Vec::new(),
            error: None,
            lang,
            truncated: false,
        };
        picker.refresh();
        picker
    }

    pub fn set_lang(&mut self, lang: Lang) {
        self.lang = lang;
    }

    pub fn refresh(&mut self) {
        self.entries.clear();
        self.error = None;
        self.truncated = false;
        self.input = self.cwd.display().to_string();
        let read = match std::fs::read_dir(&self.cwd) {
            Ok(read) => read,
            Err(err) => {
                self.error = Some(match self.lang {
                    Lang::En => format!("Cannot read {}: {err}", self.cwd.display()),
                    Lang::ZhCn => format!("无法读取 {}：{err}", self.cwd.display()),
                });
                return;
            }
        };
        let mut entries = Vec::new();
        for entry in read.flatten() {
            let path = entry.path();
            let is_dir = entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false);
            if !is_dir {
                continue;
            }
            if entries.len() >= MAX_PICKER_DIRS {
                self.truncated = true;
                break;
            }
            entries.push(PickerEntry {
                name: entry.file_name().to_string_lossy().into_owned(),
                path,
            });
        }
        entries.sort_by_key(|a| a.name.to_lowercase());
        self.entries = entries;
    }

    pub fn go(&mut self, path: PathBuf) {
        if path.is_dir() {
            self.cwd = path;
            self.refresh();
        } else {
            self.error = Some(match self.lang {
                Lang::En => format!("Not a folder: {}", path.display()),
                Lang::ZhCn => format!("不是文件夹：{}", path.display()),
            });
        }
    }

    pub fn up(&mut self) {
        if let Some(parent) = self.cwd.parent() {
            let parent = parent.to_path_buf();
            self.go(parent);
        }
    }
}
