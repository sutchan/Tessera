use std::path::PathBuf;

fn app_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        if let Ok(appdata) = std::env::var("APPDATA") {
            if !appdata.is_empty() {
                return PathBuf::from(appdata).join("Tessera");
            }
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home).join("Library/Application Support/Tessera");
        }
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        if let Ok(config) = std::env::var("XDG_CONFIG_HOME") {
            if !config.is_empty() {
                return PathBuf::from(config).join("tessera");
            }
        }
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home).join(".config/tessera");
        }
    }
    PathBuf::from(".")
}

pub fn config_dir() -> PathBuf {
    app_dir()
}

/// Where the tag file lives, following each platform's convention.
pub fn config_path() -> PathBuf {
    config_dir().join("tags.txt")
}

pub(super) fn parse_color(text: &str) -> Option<u32> {
    let hex = text.trim().trim_start_matches('#');
    if hex.len() != 6 {
        return None;
    }
    u32::from_str_radix(hex, 16).ok().map(|c| c & 0x00ff_ffff)
}
