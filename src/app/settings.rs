//! Persisted application preferences.
//!
//! A line-based file is enough here: it is human-editable, survives version
//! changes, and avoids pulling a serialization stack into a GUI that otherwise
//! has no serde dependency.

use std::io;
use std::path::PathBuf;

use tessera::i18n::Lang;

use crate::ui::theme::ThemeMode;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    pub lang: Lang,
    pub theme: ThemeMode,
    pub streams: bool,
    pub skip_hidden: bool,
    /// Zero means "use the logical CPU count".
    pub threads: usize,
    pub restore_last: bool,
    /// Show the left disk-volume sidebar.
    pub show_sidebar: bool,
    /// Show the right details panel.
    pub show_details: bool,
    /// Initial depth for newly created views (1..=9).
    pub default_depth: u8,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            lang: Lang::default(),
            theme: ThemeMode::Dark,
            streams: false,
            skip_hidden: false,
            threads: 0,
            restore_last: false,
            show_sidebar: true,
            show_details: true,
            default_depth: 4,
        }
    }
}

impl Settings {
    pub fn path() -> PathBuf {
        tessera::tags::config_dir().join("settings.txt")
    }

    pub fn load() -> Self {
        let path = Self::path();
        let Ok(text) = std::fs::read_to_string(path) else {
            return Self::default();
        };
        Self::parse(&text)
    }
    fn parse(text: &str) -> Self {
        let mut out = Self::default();
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            match key.trim() {
                "lang" => out.lang = Lang::from_code(value).unwrap_or(out.lang),
                "theme" => out.theme = ThemeMode::from_code(value).unwrap_or(out.theme),
                "streams" => out.streams = parse_bool(value),
                "skip_hidden" => out.skip_hidden = parse_bool(value),
                "threads" => out.threads = value.trim().parse().unwrap_or(0).min(64),
                "restore_last" => out.restore_last = parse_bool(value),
                "show_sidebar" => out.show_sidebar = parse_bool(value),
                "show_details" => out.show_details = parse_bool(value),
                "default_depth" => {
                    out.default_depth = value.trim().parse::<u8>().unwrap_or(4).clamp(1, 9);
                }
                _ => {}
            }
        }
        out
    }

    pub fn save(self) -> io::Result<()> {
        let path = Self::path();
        let body = format!(
            "lang={}\ntheme={}\nstreams={}\nskip_hidden={}\nthreads={}\n\
             restore_last={}\nshow_sidebar={}\nshow_details={}\ndefault_depth={}\n",
            self.lang.code(),
            self.theme.code(),
            self.streams,
            self.skip_hidden,
            self.threads,
            self.restore_last,
            self.show_sidebar,
            self.show_details,
            self.default_depth.clamp(1, 9)
        );
        tessera::persist::write_atomic(&path, body.as_bytes())
    }
}

fn parse_bool(text: &str) -> bool {
    matches!(
        text.trim().to_ascii_lowercase().as_str(),
        "1" | "true" | "yes"
    )
}

impl crate::app::App {
    /// Saves preferences and surfaces a write failure instead of silently
    /// ignoring it.
    pub(crate) fn save_settings(&mut self) {
        if let Err(err) = self.settings.save() {
            let message = match self.lang {
                Lang::En => format!("Could not save settings: {err}"),
                Lang::ZhCn => format!("无法保存设置：{err}"),
            };
            self.set_status(message);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_settings_lines() {
        let settings = Settings::parse(
            "lang=en\ntheme=light\nstreams=true\nskip_hidden=yes\nthreads=99\n\
             restore_last=1\nshow_sidebar=0\nshow_details=false\ndefault_depth=12\n",
        );
        assert_eq!(settings.lang, Lang::En);
        assert_eq!(settings.theme, ThemeMode::Light);
        assert!(settings.streams);
        assert!(settings.skip_hidden);
        assert_eq!(settings.threads, 64);
        assert!(settings.restore_last);
        assert!(!settings.show_sidebar);
        assert!(!settings.show_details);
        assert_eq!(settings.default_depth, 9);
    }

    #[test]
    fn missing_interface_keys_use_defaults() {
        let settings = Settings::parse("lang=zh\n");
        assert!(settings.show_sidebar);
        assert!(settings.show_details);
        assert_eq!(settings.default_depth, 4);
        let clamped = Settings::parse("default_depth=0\n");
        assert_eq!(clamped.default_depth, 1);
    }
}
