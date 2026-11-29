//! Load a system CJK font so folder names in Chinese/Japanese/Korean are not
//! rendered as tofu. egui's bundled fonts only cover Latin, Cyrillic and Greek.

use std::sync::Arc;

/// Installs a fallback font, if one can be found. Best effort: failure is
/// silent, the UI still works with Latin text.
pub fn install(ctx: &eframe::egui::Context) {
    let Some((name, bytes, index)) = load() else {
        return;
    };
    if bytes.len() < 4096 {
        return;
    }

    let mut fonts = eframe::egui::FontDefinitions::default();
    fonts.font_data.insert(
        name.clone(),
        Arc::new(eframe::egui::FontData {
            index,
            ..eframe::egui::FontData::from_owned(bytes)
        }),
    );
    for family in [
        eframe::egui::FontFamily::Proportional,
        eframe::egui::FontFamily::Monospace,
    ] {
        fonts.families.entry(family).or_default().push(name.clone());
    }
    ctx.set_fonts(fonts);
}

fn load() -> Option<(String, Vec<u8>, u32)> {
    if let Ok(custom) = std::env::var("SPACEHOUND_FONT") {
        let index = std::env::var("SPACEHOUND_FONT_INDEX")
            .ok()
            .and_then(|value| value.parse::<u32>().ok())
            .unwrap_or(0);
        if let Ok(bytes) = std::fs::read(&custom) {
            return Some(("spacehound-custom".to_string(), bytes, index));
        }
    }

    for (label, path, index) in candidates() {
        if let Ok(bytes) = std::fs::read(&path) {
            if bytes.len() >= 4096 {
                return Some((label.to_string(), bytes, index));
            }
        }
    }
    None
}

#[cfg(target_os = "windows")]
fn candidates() -> Vec<(&'static str, String, u32)> {
    let windir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".to_string());
    let font_dir = format!("{windir}\\Fonts");
    [
        "msyh.ttc",
        "msyhl.ttc",
        "Deng.ttf",
        "simhei.ttf",
        "simsun.ttc",
    ]
    .into_iter()
    .map(|file| ("windows-cjk", format!("{font_dir}\\{file}"), 0))
    .collect()
}

#[cfg(target_os = "macos")]
fn candidates() -> Vec<(&'static str, String, u32)> {
    [
        "/System/Library/Fonts/PingFang.ttc",
        "/System/Library/Fonts/Hiragino Sans GB.ttc",
        "/System/Library/Fonts/STHeiti Light.ttc",
        "/Library/Fonts/Arial Unicode.ttf",
        "/System/Library/Fonts/Supplemental/Songti.ttc",
    ]
    .into_iter()
    .map(|path| ("macos-cjk", path.to_string(), 0))
    .collect()
}

#[cfg(all(unix, not(target_os = "macos")))]
fn candidates() -> Vec<(&'static str, String, u32)> {
    [
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/truetype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/truetype/wqy/wqy-microhei.ttc",
        "/usr/share/fonts/truetype/wqy/wqy-zenhei.ttc",
        "/usr/share/fonts/truetype/arphic/uming.ttc",
        "/usr/share/fonts/opentype/noto/NotoSerifCJK-Regular.ttc",
    ]
    .into_iter()
    .map(|path| ("linux-cjk", path.to_string(), 0))
    .collect()
}
