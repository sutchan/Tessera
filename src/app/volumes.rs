//! Disk-volume helpers for the toolbar switch chip.

use std::path::{Path, PathBuf};
use std::time::Instant;

use tessera::i18n::Lang;

use super::{App, DiskInfo};

impl App {
    /// Index of the disk that contains the current tree (or typed path).
    pub fn current_volume_index(&self) -> Option<usize> {
        let path = self
            .tree
            .as_ref()
            .map(|tree| tree.root_path.clone())
            .or_else(|| {
                let typed = self.path_input.trim();
                (!typed.is_empty()).then(|| PathBuf::from(typed))
            })?;
        let mut best: Option<(usize, usize)> = None;
        for (index, disk) in self.disks.iter().enumerate() {
            if path_belongs_to(&path, &disk.mount) {
                let len = disk.mount.to_string_lossy().len();
                if best.map(|(_, current)| len > current).unwrap_or(true) {
                    best = Some((index, len));
                }
            }
        }
        best.map(|(index, _)| index)
    }

    /// Short label for the chip, e.g. `C:` or `/home`.
    pub fn current_volume_label(&self) -> String {
        self.current_volume_index()
            .and_then(|index| self.disks.get(index))
            .map(DiskInfo::mount_label)
            .unwrap_or_else(|| match self.lang {
                Lang::En => "Volumes".to_string(),
                Lang::ZhCn => "磁盘".to_string(),
            })
    }

    /// Double-click behavior: move to the next mounted volume and scan it.
    pub fn cycle_volume(&mut self) {
        if self.disks.is_empty() {
            self.disks = DiskInfo::list();
        }
        if self.disks.is_empty() {
            let message = self.lang.t("No disk volumes found.", "没有找到磁盘卷。");
            self.status = Some((message.to_string(), Instant::now()));
            return;
        }
        let next = self
            .current_volume_index()
            .map(|index| (index + 1) % self.disks.len())
            .unwrap_or(0);
        self.scan_volume(next);
    }

    /// Select a volume from the popup list and request a scan.
    pub fn scan_volume(&mut self, index: usize) {
        let Some(disk) = self.disks.get(index).cloned() else {
            return;
        };
        self.volume_menu_open = false;
        self.request_scan(disk.mount.clone());
        let message = match self.lang {
            Lang::En => format!("Scanning volume {}", disk.mount_label()),
            Lang::ZhCn => format!("正在扫描磁盘 {}", disk.mount_label()),
        };
        self.status = Some((message, Instant::now()));
    }

    pub fn refresh_disks(&mut self) {
        self.disks = DiskInfo::list();
    }
}

fn path_belongs_to(path: &Path, mount: &Path) -> bool {
    let normalize = |value: &Path| {
        value
            .to_string_lossy()
            .replace('\\', "/")
            .trim_end_matches('/')
            .to_ascii_lowercase()
    };
    let path = normalize(path);
    let mount = normalize(mount);
    if mount.is_empty() {
        return path.starts_with('/');
    }
    path == mount || path.starts_with(&format!("{mount}/"))
}

#[cfg(test)]
mod tests {
    use super::path_belongs_to;
    use std::path::Path;

    #[test]
    fn windows_mounts_match_case_insensitively() {
        assert!(path_belongs_to(
            Path::new(r"c:\Users\Admin"),
            Path::new("C:\\")
        ));
        assert!(path_belongs_to(Path::new(r"C:\"), Path::new(r"C:\")));
        assert!(!path_belongs_to(Path::new(r"D:\Data"), Path::new(r"C:\")));
    }

    #[test]
    fn unix_root_and_nested_mounts_match() {
        assert!(path_belongs_to(Path::new("/home/user"), Path::new("/")));
        assert!(path_belongs_to(Path::new("/home/user"), Path::new("/home")));
        assert!(!path_belongs_to(
            Path::new("/home/user"),
            Path::new("/home2")
        ));
    }
}
