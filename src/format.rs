//! Small formatting helpers shared by the GUI and the CLI.

use std::time::{SystemTime, UNIX_EPOCH};

const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];

/// `1.4 GB`, `812 KB`, `17 B`.
pub fn human_size(bytes: u64) -> String {
    let mut value = bytes as f64;
    let mut unit = 0usize;
    while value >= 1024.0 && unit + 1 < UNITS.len() {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{} B", bytes)
    } else if value >= 100.0 {
        format!("{:.0} {}", value, UNITS[unit])
    } else {
        format!("{:.1} {}", value, UNITS[unit])
    }
}

/// Very compact form for tight treemap tiles: `1.4G`, `812K`.
pub fn compact_size(bytes: u64) -> String {
    let mut value = bytes as f64;
    let mut unit = 0usize;
    while value >= 1024.0 && unit + 1 < UNITS.len() {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{}B", bytes)
    } else if value >= 10.0 {
        format!("{:.0}{}", value, &UNITS[unit][..1])
    } else {
        format!("{:.1}{}", value, &UNITS[unit][..1])
    }
}

/// `1,234,567`.
pub fn human_count(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

/// `37.2%` of a total. Returns `0.0%` for empty totals.
pub fn percent(part: u64, total: u64) -> String {
    if total == 0 {
        return "0.0%".to_string();
    }
    let p = part as f64 / total as f64 * 100.0;
    if p >= 10.0 {
        format!("{:.0}%", p)
    } else {
        format!("{:.1}%", p)
    }
}

/// Parse sizes such as `1024`, `10kb`, `1.5 MB`, `2GiB`.
pub fn parse_size(text: &str) -> Option<u64> {
    let t = text.trim().to_ascii_lowercase().replace(' ', "");
    if t.is_empty() {
        return None;
    }
    let mut num = String::new();
    let mut rest = String::new();
    for ch in t.chars() {
        if ch.is_ascii_digit() || ch == '.' {
            if rest.is_empty() {
                num.push(ch);
            } else {
                return None;
            }
        } else {
            rest.push(ch);
        }
    }
    if num.is_empty() || rest.is_empty() && num.parse::<f64>().is_err() {
        return None;
    }
    let value: f64 = num.parse().ok()?;
    let multiplier: f64 = match rest.as_str() {
        "" | "b" | "byte" | "bytes" => 1.0,
        "k" | "kb" | "kib" => 1024.0,
        "m" | "mb" | "mib" => 1024.0 * 1024.0,
        "g" | "gb" | "gib" => 1024.0 * 1024.0 * 1024.0,
        "t" | "tb" | "tib" => 1024.0 * 1024.0 * 1024.0 * 1024.0,
        _ => return None,
    };
    Some((value * multiplier).round() as u64)
}

/// `45s`, `2m 31s`, `1h 04m`.
pub fn human_duration(ms: u64) -> String {
    let secs = ms / 1000;
    if secs < 60 {
        format!("{:.1}s", ms as f64 / 1000.0)
    } else if secs < 3600 {
        format!("{}m {:02}s", secs / 60, secs % 60)
    } else {
        format!("{}h {:02}m", secs / 3600, (secs % 3600) / 60)
    }
}

pub fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// `2026-11-29 13:30 UTC` for report headers, without pulling in a date crate.
pub fn utc_timestamp(seconds: u64) -> String {
    let days = (seconds / 86_400) as i64;
    let secs = seconds % 86_400;
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02} UTC",
        secs / 3600,
        (secs % 3600) / 60
    )
}

/// Howard Hinnant's days-to-civil conversion (proleptic Gregorian, UTC).
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let mut year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    if month <= 2 {
        year += 1;
    }
    (year, month, day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unix_timestamps_render_as_dates() {
        assert_eq!(utc_timestamp(1_795_958_749), "2026-11-29 13:25 UTC");
    }

    #[test]
    fn sizes_are_human_readable() {
        assert_eq!(human_size(0), "0 B");
        assert_eq!(human_size(1024), "1.0 KB");
        assert_eq!(human_size(1536), "1.5 KB");
        assert_eq!(human_size(10 * 1024 * 1024), "10.0 MB");
        assert_eq!(human_size(900 * 1024), "900 KB");
    }

    #[test]
    fn compact_sizes_fit_small_tiles() {
        assert_eq!(compact_size(1024), "1.0K");
        assert_eq!(compact_size(40 * 1024 * 1024), "40M");
        assert_eq!(compact_size(7), "7B");
    }

    #[test]
    fn counts_use_thousands_separators() {
        assert_eq!(human_count(1), "1");
        assert_eq!(human_count(1234), "1,234");
        assert_eq!(human_count(1234567), "1,234,567");
    }

    #[test]
    fn percents_are_readable() {
        assert_eq!(percent(0, 0), "0.0%");
        assert_eq!(percent(50, 100), "50%");
        assert_eq!(percent(1, 1000), "0.1%");
    }

    #[test]
    fn size_parser_accepts_common_units() {
        assert_eq!(parse_size("100"), Some(100));
        assert_eq!(parse_size("1kb"), Some(1024));
        assert_eq!(parse_size("1.5 MB"), Some(1536 * 1024));
        assert_eq!(parse_size("2GiB"), Some(2 * 1024 * 1024 * 1024));
        assert_eq!(parse_size("nope"), None);
        assert_eq!(parse_size("12zz"), None);
    }

    #[test]
    fn durations_are_human_readable() {
        assert_eq!(human_duration(500), "0.5s");
        assert_eq!(human_duration(151_000), "2m 31s");
        assert_eq!(human_duration(3_840_000), "1h 04m");
    }
}
