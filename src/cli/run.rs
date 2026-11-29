use spacehound::format::{human_count, human_duration, human_size};
use spacehound::scanner::{Progress, Scanner};

use super::ScanRequest;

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
