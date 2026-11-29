//! Thin wrapper around the platform file manager, used by the details pane.

use std::io;
use std::path::Path;
use std::process::Command;

/// Reveal `path` in the system file manager (selecting it when supported).
pub fn reveal(path: &Path) -> io::Result<()> {
    #[cfg(target_os = "windows")]
    {
        Command::new("explorer.exe")
            .arg(format!("/select,{}", path.display()))
            .spawn()
            .map(|_| ())
    }
    #[cfg(target_os = "macos")]
    {
        Command::new("open").arg("-R").arg(path).spawn().map(|_| ())
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let parent = path.parent().unwrap_or(path);
        Command::new("xdg-open").arg(parent).spawn().map(|_| ())
    }
}

/// Open `path` (a folder, or a file with its default application).
pub fn open(path: &Path) -> io::Result<()> {
    #[cfg(target_os = "windows")]
    {
        Command::new("explorer.exe").arg(path).spawn().map(|_| ())
    }
    #[cfg(target_os = "macos")]
    {
        Command::new("open").arg(path).spawn().map(|_| ())
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        Command::new("xdg-open").arg(path).spawn().map(|_| ())
    }
}

/// Opens the folder that contains `path`, or `path` itself when it is one.
pub fn open_container(path: &Path, is_dir: bool) -> io::Result<()> {
    open(container(path, is_dir))
}

/// The folder to open for `path`: itself for directories, the parent for files.
pub fn container(path: &Path, is_dir: bool) -> &Path {
    if is_dir {
        path
    } else {
        path.parent().unwrap_or(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn containers_are_folders() {
        let file = Path::new("C:\\demo\\clip.mp4");
        assert_eq!(container(file, false), Path::new("C:\\demo"));
        let folder = Path::new("C:\\demo");
        assert_eq!(container(folder, true), Path::new("C:\\demo"));
    }
}
