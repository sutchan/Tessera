# Tessera

**See where your disk space went.**

[简体中文](../README.md) | English

A cross-platform disk space analyzer in Rust, inspired by [SpaceSniffer](https://www.uderzo.it/main_products/space_sniffer/index.html). Every file and folder becomes a rectangle whose area is proportional to the bytes it holds, so a glance tells you where the space went. Colour-tag what matters, open up to four views on one scan, filter the tree, export HTML/JSON/CSV, count NTFS alternate streams — all locally, with no indexing service and no telemetry.

![Tessera scanning C:\Windows\System32](preview.png)

Four views over the same scan, with colour tags painting the DLLs blue:

![Four views and colour tags](preview-views.png)

The exported HTML report: one file with an inline SVG treemap and the largest files table:

![HTML report](report.png)

## Why another disk analyzer?

- **One scan, many views.** Up to four treemap panes share the same scan, each with its own zoom position, filter and depth. The details pane and largest-files list read from the same in-memory snapshot.
- **Colour tags.** Give a filter rule a colour (`*.dll`, `type:video`, `name:cache`, `>500mb`) and matching files are painted with it; folders get a strip when tagged content lives inside.
- **Shareable HTML reports.** Export the current tree (filter included) as one self-contained HTML file with an SVG treemap, legend and largest-files table.
- **NTFS alternate data streams.** Optionally count streams such as `file.txt:Zone.Identifier`; summaries, details and JSON/CSV list the extra bytes (kept separate from the file size).
- **Scan cache.** Scans from this session reopen instantly from memory, and the last scan is saved as a snapshot so the next launch can `Restore last scan` (labelled as possibly stale, with Rescan one click away).
- **Filters keep the picture honest.** Folder areas are recomputed from the files that survive the filter, so a filtered treemap still adds up.
- **Directory-level parallelism.** Directory listings are split recursively across a rayon pool and appended to the arena in per-directory batches, so there is no global lock per file. A 408k-file `C:\Windows` scan measured 146 s and 162 MB peak; million-node behaviour is not yet benchmarked.
- **Live preview while scanning.** Pick a volume and shallow folder tiles appear immediately; directories go 3 levels deep, files 4 levels, capped at 12k nodes, and the preview refreshes every 260 ms so directory areas grow with the bytes found, without waiting for the whole disk.
- **Settings and a bilingual UI.** The settings dialog switches 简体中文 / English and dark / light themes, and tunes ADS, dot-prefixed entries, scanner threads and restore-on-launch. Choices persist to `settings.txt` in the platform config folder.
- **Separate GUI and CLI binaries.** Release `tessera.exe` uses the Windows GUI subsystem, so launching it never opens a console; `tessera-cli` keeps full console output for scripts and SSH.
- **Works over SSH.** `tessera-cli scan` prints a report and writes HTML/JSON/CSV/snapshots without opening a window.
- **Safe around links.** Symlinks are never followed (they are counted), unreadable folders are recorded instead of aborting the scan.

## Get it

- **Windows x64 portable build**: [Tessera 0.4.1](https://github.com/sutchan/tessera/releases/tag/v0.4.1), unzip and run (README, LICENSE and CHANGELOG included). That archive predates live preview, settings and the GUI/CLI split; build from source for the latest features.
- **Build from source**: see below; Linux and macOS are currently source-first.
- **Project showcase**: the static page lives in `site/` and Vercel serves that
  directory directly; see [`site/README.md`](../site/README.md) for the build
  setup.

## Build

Rust 1.95 or newer is required.

```bash
git clone https://github.com/sutchan/tessera.git
cd tessera
cargo build --release
```

Repository, directory and build outputs all use `tessera`.

Build outputs in `target/release/`:

- `tessera` / `tessera.exe`: the GUI; Windows release builds use the GUI subsystem and open no console window.
- `tessera-cli` / `tessera-cli.exe`: the console binary, keeping stdout/stderr for scripts and SSH.

Platform prerequisites:

| Platform | Needs |
|----------|-------|
| Windows | MSVC toolchain (Visual Studio Build Tools) **and** the Windows 10/11 SDK import libraries |
| macOS | Xcode Command Line Tools |
| Linux | `libxkbcommon-dev libwayland-dev libx11-dev libxcursor-dev libxrandr-dev libxi-dev libgl1-mesa-dev` (Debian/Ubuntu names) |

Build without the GUI (library and CLI only, no windowing dependencies):

```bash
cargo build --release --no-default-features
```

## Usage

```bash
tessera                     # open the GUI at your home folder
tessera ~/Downloads         # open the GUI at a path
tessera D:\                 # Windows volume
tessera --views 4 ~/Pictures   # four treemap panes on one scan
```

GUI options:

| Option | Meaning |
|--------|---------|
| `--shot <FILE>` | Render one frame, write a PNG and exit |
| `--views <N>` | Open with N views (1, 2 or 4; default 1) |

Headless scan (console binary):

```bash
tessera-cli scan /var/log --json report.json --csv files.csv --top 30
tessera-cli scan C:\ --min-size 10mb --depth 4 --threads 8
```

`tessera` still accepts the `scan` subcommand, but as a GUI-subsystem program it writes nothing useful to a terminal; use `tessera-cli` for automation.

| Option | Meaning |
|--------|---------|
| `--json <FILE>` | Write the full tree as JSON |
| `--csv <FILE>` | Write one row per file, largest first |
| `--html <FILE>` | Write a self-contained HTML treemap report |
| `--snapshot <FILE>` | Save a binary snapshot the GUI can reopen |
| `--top <N>` | Entries in the terminal report (default 20) |
| `--min-size <SIZE>` | Ignore entries below `500kb`, `10mb`, … |
| `--depth <N>` | Limit the JSON tree depth |
| `--csv-limit <N>` | Export only the N largest files |
| `--threads <N>` | Scanner threads (default: logical CPUs) |
| `--one-file-system` | Stay on one filesystem (Unix) |
| `--skip-hidden` | Skip dot-prefixed entries |
| `--streams` | Count NTFS alternate data streams (Windows; one extra syscall per file) |

### Interface

- **Live preview** — picking a volume or path starts the scan at once; the treemap first shows shallow folders and refreshes every 260 ms, then swaps to the complete tree when the scan finishes (zoom and filter are kept where possible).
- **Settings** — the status-bar `Settings` button opens language, theme, ADS, dot-prefixed entries, scanner threads (0 = auto) and restore-on-launch controls; the language button next to it flips 中文 / English immediately.
- **Treemap** — click selects, double-click a folder zooms in, `Backspace`/`Esc` goes up, `F5` rescans, `Ctrl+O` opens the folder picker.
- **Views** — toolbar `1` / `2` / `4` (or `Ctrl+1` / `Ctrl+2` / `Ctrl+4`) splits the treemap; click a pane to make it active, then zoom and filter it independently. `--views N` opens with that layout.
- **Colour tags** — left sidebar, `+ Add tag`: name it, type a filter rule and pick a colour. Files take the colour, folders show a strip, details list the tags. Saved as `tags.txt` in the platform config folder; up to 8 tags.
- **Breadcrumbs** — jump back to any ancestor, with `Back`/`Up`/`Rescan` next to it. They follow the active pane.
- **Filter box** — see the syntax below; `Depth` controls how many levels the treemap draws. Both apply to the active view.
- **Left sidebar** — volumes with usage bars, scan summary, file-type legend, colour tags.
- **Right sidebar** — details of the focused folder, its tags, ADS figures, `Reveal` (select in the file manager) / `Open folder`, contents, and the largest files in the scan.
- **Drag and drop** — drop a folder anywhere in the window to scan it.
- **Exports** — JSON, CSV or HTML from the toolbar, path editable, errors shown in the dialog.
- **Cache** — `Cached scans` in the left sidebar reopens any scan from this session without touching the disk; `Restore last scan` loads the snapshot written by the previous scan (possibly stale, Rescan is always available).
- **ADS** — on Windows, tick `ADS` in the toolbar; the next scan also counts alternate streams and shows the extra bytes in the summary and details.

### Filter syntax

| Token | Meaning |
|-------|---------|
| `>10mb`, `<1kb`, `>=2mb` | Size bounds (strict and inclusive) |
| `*.mp4`, `ext:png,jpg` | File extension |
| `type:video,audio` | File category (`image`, `video`, `audio`, `archive`, `code`, `document`, `data`, `exe`, `other`) |
| `name:cache` | Case-insensitive substring of the name |
| `dir`, `file` | Folders or files only |
| `"my documents"` | Quoted phrase, spaces preserved |
| `anything` | Shorthand for `name:anything` |

Tokens are ANDed. Folders match through the files they contain; the treemap area of a folder is the sum of the surviving bytes.

## Architecture

- `src/lib.rs` — core library root: model, scanner, treemap, filter, tags, ads, cache, shell, export, i18n, format.
- `src/model/` — flat arena tree (`Vec<Node>` + `u32` ids), categories, bottom-up aggregation, largest-files Top-N, path lookup.
- `src/scanner/` — parallel scanning, progress, cancellation, permission errors; `preview.rs` builds the live shallow tree.
- `src/treemap/` — squarified layout (Bruls/Huizing/van Wijk), pure geometry.
- `src/filter/` — query parser and filtered byte weights.
- `src/tags/` — colour-tag rules, subtree bitmasks, text persistence and platform config directory.
- `src/ads.rs` — NTFS stream enumeration on Windows; no-op elsewhere.
- `src/cache/` — `TSC1` little-endian snapshots.
- `src/export/` — streamed JSON / CSV / HTML / terminal report with hand-written escaping.
- `src/i18n.rs`, `src/format.rs` — bilingual label selection and human sizes/counts/durations.
- `src/shell.rs` — Explorer / Finder / xdg-open integration.
- `src/app/` + `src/ui/` — egui state, scan lifecycle, settings, multi-view, cached layout/painting, dialogs, CJK font fallback.
- `src/cli/` — argument parsing and headless `scan`; `src/bin/tessera-cli.rs` reuses it under the console subsystem.

The core library does not depend on egui; `gui` is a default cargo feature. Sizes are aggregated once after the scan; the live preview is a depth-limited view over the same shared arena (3 directory / 4 file levels, 12k nodes) and folds deeper bytes into visible ancestors. Treemap layout is cached per pane and invalidated only by focus/filter/depth/area/generation.

See [architecture.md](architecture.md) (Chinese) for module boundaries, data flow, formats and invariants.

## Documentation

- [Documentation index](README.md) (Chinese)
- [Feasibility analysis](feasibility.md) (Chinese)
- [Functional specification](functional-spec.md) (Chinese)
- [Project standard](project-standard.md) (Chinese)
- [Tasks](tasks.md) / [Completed tasks](tasks-done.md)
- [CHANGELOG](../CHANGELOG.md)

## Roadmap

- Installers: MSI / DMG / DEB (needs signing certificates and per-platform packaging).
- Per-directory incremental rescan is deliberately not implemented: a directory mtime does not change when an existing file is rewritten, so reusing subtrees would show stale sizes. Snapshots plus an explicit Rescan are the honest alternative.
- Unify export filtering: GUI JSON/CSV/HTML currently inherit different parts of the active filter.
- Million-node performance gate: benchmark 1M nodes, slow disks and four filtered views before claiming that scale.

## Known limitations

- A snapshot reflects the moment it was taken; rescan when you need fresh numbers.
- The live preview is shallow (3 directory / 4 file levels); its file-type totals only cover visible nodes and become exact when the full scan finishes.
- ADS bytes are reported separately and do not affect treemap areas.
- ADS enumeration is best-effort: files whose named streams cannot be read are treated as having zero streams, without aborting the scan; non-NTFS filesystems usually have no named streams.
- **Sizes are logical file lengths**: compressed, sparse and deduplicated files may be overstated, and hard links are counted more than once; this is not the same as "space freed".
- Non-UTF-8 file names are skipped and counted as errors; root and export paths use `to_string_lossy()`, so unusual paths may show replacement characters.
- GUI HTML export applies the full active filter, JSON only inherits its size floor, and CSV exports the full tree; the three reports are not strictly the same scope.
- CLI help/report is English-only and the HTML report is Chinese-only; neither follows the GUI language.
- CLI has no graceful Ctrl-C handler; interrupting a long scan does not print partial results, and a consumer that closes the pipe early (such as `head`) can trigger a BrokenPipe panic. The GUI Stop button is unaffected.
- CJK fonts are loaded from the OS, not bundled; missing fonts can render Chinese as boxes (`TESSERA_FONT` can override).
- GitHub Actions on the private repository is limited by the account's billing state, so CI is currently manual; run it before tagging.
- Screen-reader/keyboard acceptance and automated UI interaction tests are not done; no native GUI smoke test on macOS/Linux yet.

## Licence

MIT — see [LICENSE](../LICENSE).

Tessera is an independent project. SpaceSniffer is a separate product by Uderzo Software; only its general idea inspired this implementation.
