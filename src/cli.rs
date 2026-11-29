//! Command-line parsing and the headless `scan` command.
//!
//! The GUI is the default when no arguments are given; `scan` runs without
//! opening a window, which makes SpaceHound usable on servers over SSH.

use std::path::PathBuf;

use spacehound::format::{human_count, human_duration, human_size};
use spacehound::scanner::{Progress, ScanOptions, Scanner};

pub const HELP: &str = "\
SpaceHound — sniff out lost disk space.

USAGE:
    spacehound [PATH]                 Open the GUI, optionally at PATH
    spacehound [--shot <FILE>] [--views <N>] [PATH]
    spacehound scan <PATH> [OPTIONS]  Scan without a window and print a report
    spacehound --help | --version

GUI OPTIONS:
    --shot <FILE>        Render one frame, save it as PNG and exit
    --views <N>          Open with N treemap views (1, 2 or 4; default 1)

SCAN OPTIONS:
    --json <FILE>        Write a JSON report of the whole tree
    --csv <FILE>         Write a CSV of files, largest first
    --html <FILE>        Write a self-contained HTML treemap report
    --snapshot <FILE>    Save a snapshot for instant reopening in the GUI
    --top <N>            Entries shown in the terminal report (default 20)
    --min-size <SIZE>    Ignore entries smaller than SIZE (e.g. 1mb, 500kb)
    --depth <N>          Limit the JSON tree depth (default: unlimited)
    --csv-limit <N>      Only export the N largest files to CSV
    --threads <N>        Scanner threads (default: logical CPU count)
    --one-file-system    Do not cross filesystem boundaries (Unix)
    --skip-hidden        Skip dot-prefixed entries
    --streams            Count NTFS alternate data streams (Windows, slower)

EXAMPLES:
    spacehound ~/Downloads
    spacehound scan /var/log --json report.json --top 30
    spacehound scan C:\\ --csv files.csv --min-size 10mb
";

#[derive(Debug, Clone, PartialEq)]
pub struct ScanRequest {
    pub opts: ScanOptions,
    pub json: Option<PathBuf>,
    pub csv: Option<PathBuf>,
    pub html: Option<PathBuf>,
    pub snapshot: Option<PathBuf>,
    pub top: usize,
    pub export_depth: Option<u16>,
    pub min_size: u64,
    pub csv_limit: Option<usize>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    Gui {
        path: Option<PathBuf>,
        shot: Option<PathBuf>,
        views: usize,
    },
    Scan(ScanRequest),
    Help,
    Version,
}

pub fn parse<I: IntoIterator<Item = String>>(args: I) -> Result<Command, String> {
    let args: Vec<String> = args.into_iter().collect();
    let Some(first) = args.first() else {
        return Ok(Command::Gui {
            path: None,
            shot: None,
            views: 1,
        });
    };

    match first.as_str() {
        "--help" | "-h" | "help" => Ok(Command::Help),
        "--version" | "-V" | "version" => Ok(Command::Version),
        "scan" => parse_scan(&args[1..]),
        "--shot" | "--views" => parse_gui(&args),
        other if other.starts_with('-') => Err(format!("unknown option '{other}'")),
        other => {
            if args.len() > 1 {
                return Err("only one path can be opened in the GUI".to_string());
            }
            Ok(Command::Gui {
                path: Some(PathBuf::from(other)),
                shot: None,
                views: 1,
            })
        }
    }
}

fn parse_gui(args: &[String]) -> Result<Command, String> {
    let mut shot = None;
    let mut path = None;
    let mut views = 1usize;
    let mut index = 0usize;
    while index < args.len() {
        match args[index].as_str() {
            "--shot" => {
                shot = Some(PathBuf::from(value(args, &mut index, "--shot")?));
            }
            "--views" => {
                let raw = value(args, &mut index, "--views")?;
                let count: usize = raw
                    .parse()
                    .map_err(|_| format!("--views needs a number, not '{raw}'"))?;
                views = count.clamp(1, 4);
            }
            "--help" | "-h" => return Ok(Command::Help),
            other if other.starts_with('-') => {
                return Err(format!("unknown option '{other}'"));
            }
            other => {
                if path.is_some() {
                    return Err("only one path can be opened in the GUI".to_string());
                }
                path = Some(PathBuf::from(other));
            }
        }
        index += 1;
    }
    Ok(Command::Gui { path, shot, views })
}

fn parse_scan(args: &[String]) -> Result<Command, String> {
    if args.is_empty() {
        return Err("`scan` needs a path".to_string());
    }

    let mut request = ScanRequest {
        opts: ScanOptions::new(""),
        json: None,
        csv: None,
        html: None,
        snapshot: None,
        top: 20,
        export_depth: None,
        min_size: 0,
        csv_limit: None,
    };
    let mut path: Option<PathBuf> = None;
    let mut index = 0usize;

    while index < args.len() {
        let arg = args[index].as_str();
        match arg {
            "--json" => {
                request.json = Some(PathBuf::from(value(args, &mut index, arg)?));
            }
            "--csv" => {
                request.csv = Some(PathBuf::from(value(args, &mut index, arg)?));
            }
            "--html" => {
                request.html = Some(PathBuf::from(value(args, &mut index, arg)?));
            }
            "--snapshot" => {
                request.snapshot = Some(PathBuf::from(value(args, &mut index, arg)?));
            }
            "--top" => {
                request.top = number::<usize>(value(args, &mut index, arg)?, arg)?;
            }
            "--min-size" => {
                request.min_size =
                    spacehound::format::parse_size(&value(args, &mut index, arg)?)
                        .ok_or_else(|| "invalid size for --min-size (try 10mb)".to_string())?;
            }
            "--depth" => {
                request.export_depth = Some(number::<u16>(value(args, &mut index, arg)?, arg)?);
            }
            "--csv-limit" => {
                request.csv_limit = Some(number::<usize>(value(args, &mut index, arg)?, arg)?);
            }
            "--threads" => {
                request.opts.threads = Some(number::<usize>(value(args, &mut index, arg)?, arg)?);
            }
            "--one-file-system" => request.opts.one_file_system = true,
            "--skip-hidden" => request.opts.skip_hidden = true,
            "--streams" => request.opts.streams = true,
            "--help" | "-h" => return Ok(Command::Help),
            other if other.starts_with('-') => {
                return Err(format!("unknown option '{other}'"));
            }
            other => {
                if path.is_some() {
                    return Err(format!("unexpected extra path '{other}'"));
                }
                path = Some(PathBuf::from(other));
            }
        }
        index += 1;
    }

    let path = path.ok_or_else(|| "`scan` needs a path".to_string())?;
    request.opts.root = path;
    Ok(Command::Scan(request))
}

fn value(args: &[String], index: &mut usize, option: &str) -> Result<String, String> {
    *index += 1;
    args.get(*index)
        .cloned()
        .ok_or_else(|| format!("{option} needs a value"))
}

fn number<T: std::str::FromStr>(text: String, option: &str) -> Result<T, String> {
    text.parse::<T>()
        .map_err(|_| format!("invalid number for {option}: {text}"))
}

/// Runs a headless scan with a single-line progress display on stderr.
pub fn run(request: ScanRequest) -> i32 {
    let root = request.opts.root.clone();
    if !root.exists() {
        eprintln!("error: path does not exist: {}", root.display());
        return 1;
    }
    println!(
        "{} {} — scanning {}",
        spacehound::APP_NAME,
        env!("CARGO_PKG_VERSION"),
        root.display()
    );

    let scanner = match Scanner::start(request.opts.clone()) {
        Ok(scanner) => scanner,
        Err(err) => {
            eprintln!("error: cannot scan {}: {err}", root.display());
            return 1;
        }
    };

    let mut last_draw = std::time::Instant::now();
    loop {
        let progress = scanner.snapshot();
        if progress.finished {
            draw_progress(&progress);
            eprintln!();
            break;
        }
        if last_draw.elapsed() >= std::time::Duration::from_millis(150) {
            draw_progress(&progress);
            last_draw = std::time::Instant::now();
        }
        std::thread::sleep(std::time::Duration::from_millis(60));
    }

    let Some(result) = scanner.join() else {
        eprintln!("error: scanner stopped without a result");
        return 1;
    };

    println!();
    print!(
        "{}",
        spacehound::export::text_report(&result.tree, request.top)
    );
    if result.tree.cancelled {
        println!("\nScan was cancelled; figures are incomplete.");
    }
    if !result.errors.is_empty() {
        println!("\nSkipped due to access errors:");
        for error in result.errors.iter().take(5) {
            println!("  {error}");
        }
    }

    let export_opts = spacehound::export::ExportOptions {
        max_depth: request.export_depth,
        min_size: request.min_size,
    };

    if let Some(path) = &request.json {
        match spacehound::export::write_json(&result.tree, path, export_opts) {
            Ok(bytes) => println!("\nJSON report  {} ({})", path.display(), human_size(bytes)),
            Err(err) => {
                eprintln!("error: could not write {}: {err}", path.display());
                return 1;
            }
        }
    }
    if let Some(path) = &request.csv {
        match spacehound::export::write_csv(&result.tree, path, request.csv_limit, request.min_size)
        {
            Ok(rows) => println!("CSV report   {} ({rows} rows)", path.display()),
            Err(err) => {
                eprintln!("error: could not write {}: {err}", path.display());
                return 1;
            }
        }
    }
    if let Some(path) = &request.html {
        match spacehound::export::write_html(&result.tree, path, export_opts, None) {
            Ok(bytes) => println!("HTML report  {} ({})", path.display(), human_size(bytes)),
            Err(err) => {
                eprintln!("error: could not write {}: {err}", path.display());
                return 1;
            }
        }
    }
    if let Some(path) = &request.snapshot {
        match spacehound::cache::save(&result.tree, path) {
            Ok(bytes) => println!("Snapshot     {} ({})", path.display(), human_size(bytes)),
            Err(err) => {
                eprintln!("error: could not write {}: {err}", path.display());
                return 1;
            }
        }
    }
    0
}

fn draw_progress(progress: &Progress) {
    let mut line = format!(
        "  {:>9}  {:>10} files  {:>9} folders  {:>8}",
        human_size(progress.bytes),
        human_count(progress.files),
        human_count(progress.dirs),
        human_duration(progress.elapsed.as_millis() as u64)
    );
    if !progress.current_dir.is_empty() {
        let current = truncate(&progress.current_dir, 60);
        line.push_str("  ");
        line.push_str(&current);
    }
    if progress.errors > 0 {
        line.push_str(&format!("  [{} errors]", progress.errors));
    }
    eprint!("\r{line}\x1b[K");
}

fn truncate(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_string();
    }
    let mut out: String = text.chars().take(max.saturating_sub(1)).collect();
    out.push('…');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn no_arguments_opens_gui() {
        assert_eq!(
            parse(args(&[])),
            Ok(Command::Gui {
                path: None,
                shot: None,
                views: 1
            })
        );
    }

    #[test]
    fn bare_path_opens_gui_there() {
        match parse(args(&["/tmp"])).unwrap() {
            Command::Gui { path, shot, .. } => {
                assert_eq!(path, Some(PathBuf::from("/tmp")));
                assert_eq!(shot, None);
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn shot_flag_is_parsed() {
        match parse(args(&["--shot", "preview.png", "/tmp"])).unwrap() {
            Command::Gui { path, shot, .. } => {
                assert_eq!(path, Some(PathBuf::from("/tmp")));
                assert_eq!(shot, Some(PathBuf::from("preview.png")));
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn views_flag_is_clamped() {
        match parse(args(&["--views", "4", "/tmp"])).unwrap() {
            Command::Gui { views, .. } => assert_eq!(views, 4),
            other => panic!("unexpected {other:?}"),
        }
        match parse(args(&["--views", "9", "/tmp"])).unwrap() {
            Command::Gui { views, .. } => assert_eq!(views, 4),
            other => panic!("unexpected {other:?}"),
        }
        assert!(parse(args(&["--views", "two"])).is_err());
    }

    #[test]
    fn scan_parses_options() {
        let command = parse(args(&[
            "scan",
            "/var",
            "--json",
            "out.json",
            "--top",
            "50",
            "--min-size",
            "10mb",
        ]))
        .unwrap();
        match command {
            Command::Scan(request) => {
                assert_eq!(request.opts.root, PathBuf::from("/var"));
                assert_eq!(request.json, Some(PathBuf::from("out.json")));
                assert_eq!(request.top, 50);
                assert_eq!(request.min_size, 10 * 1024 * 1024);
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn scan_requires_a_path() {
        assert!(parse(args(&["scan"])).is_err());
    }

    #[test]
    fn scan_rejects_unknown_options() {
        assert!(parse(args(&["scan", "/tmp", "--wat"]))
            .unwrap_err()
            .contains("unknown option"));
    }

    #[test]
    fn missing_option_value_is_reported() {
        assert!(parse(args(&["scan", "/tmp", "--top"]))
            .unwrap_err()
            .contains("--top needs a value"));
    }
}
