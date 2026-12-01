# SpaceHound

**Sniff out lost disk space.**

[简体中文](../README.md) | English

A cross-platform disk space analyzer in Rust, inspired by [SpaceSniffer](https://www.uderzo.it/main_products/space_sniffer/index.html). Every file and folder becomes a rectangle whose area is proportional to the bytes it holds, so a glance tells you where the space went. Colour-tag what matters, open up to four views on one scan, filter the tree, export HTML/JSON/CSV, count NTFS alternate streams — all locally, with no indexing service and no telemetry.

![SpaceHound scanning C:\Windows\System32](preview.png)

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
- **Fast on real disks.** Directory listings are split recursively across a rayon pool; a million-entry tree is built without a global lock per file. Layout and painting are separate, so hovering no longer re-squares thousands of tiles.
- **Live preview while scanning.** Pick a volume and shallow folder tiles appear immediately; the preview folds and refreshes every 260 ms so directory areas grow with the bytes found, without waiting for the whole disk.
- **Settings and a bilingual UI.** The settings dialog switches 简体中文 / English and dark / light themes, and tunes ADS, dot-prefixed entries, scanner threads and restore-on-launch. Choices persist to `settings.txt` in the platform config folder.
- **Separate GUI and CLI binaries.** Release `spacehound.exe` uses the Windows GUI subsystem, so launching it never opens a console; `spacehound-cli` keeps full console output for scripts and SSH.
- **Works over SSH.** `spacehound-cli scan` prints a report and writes HTML/JSON/CSV/snapshots without opening a window.
- **Safe around links.** Symlinks are never followed (they are counted), unreadable folders are recorded instead of aborting the scan.

## Get it

- **Windows x64 portable build**: [SpaceHound 0.4.1](https://github.com/sutchan/spacehound/releases/tag/v0.4.1), unzip and run (README, LICENSE and CHANGELOG included). That archive predates live preview, settings and the GUI/CLI split; build from source for the latest features.
- **Build from source**: see below; Linux and macOS are currently source-first.
- **Project showcase**: the static page lives in `site/` and Vercel serves that
  directory directly; see [`site/README.md`](../site/README.md) for the build
  setup.

## Build

Rust 1.95 or newer is required.

```bash
git clone https://github.com/sutchan/spacehound.git
cd spacehound
cargo build --release
```

Build outputs in `target/release/`:

- `spacehound` / `spacehound.exe`: the GUI; Windows release builds use the GUI subsystem and open no console window.
- `spacehound-cli` / `spacehound-cli.exe`: the console binary, keeping stdout/stderr for scripts and SSH.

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
spacehound                     # open the GUI at your home folder
spacehound ~/Downloads         # open the GUI at a path
spacehound D:\                 # Windows volume
spacehound --views 4 ~/Pictures   # four treemap panes on one scan
```

GUI options:

| Option | Meaning |
|--------|---------|
| `--shot <FILE>` | Render one frame, write a PNG and exit |
| `--views <N>` | Open with N views (1, 2 or 4; default 1) |

Headless scan (console binary):

```bash
spacehound-cli scan /var/log --json report.json --csv files.csv --top 30
spacehound-cli scan C:\ --min-size 10mb --depth 4 --threads 8
```

`spacehound` still accepts the `scan` subcommand, but as a GUI-subsystem program it writes nothing useful to a terminal; use `spacehound-cli` for automation.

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

```
src/
├── lib.rs            crate root, re-exports, APP_NAME / APP_TAGLINE
├── main.rs           entry point: parse args, run GUI or CLI
├── cli.rs            argument parsing + headless `scan`
├── model.rs          arena tree, categories, aggregation, largest files
├── scanner.rs        parallel scanner, progress, cancellation
├── treemap.rs        squarified layout (Bruls/Huizing/van Wijk)
├── filter.rs         query parser + filtered sizes
├── tags.rs           colour-tag rules, subtree bitmasks, text persistence
├── ads.rs            NTFS stream enumeration (Windows; no-op elsewhere)
├── cache.rs          binary snapshots of finished scans
├── shell.rs          platform file-manager integration
├── export.rs         streamed JSON / CSV / HTML / text report
├── format.rs         human sizes, counts, durations
├── fonts.rs          cross-platform CJK font lookup
├── app.rs            application state and egui frame
└── ui/
    ├── theme.rs      dark/light palettes
    ├── panels.rs     toolbar, breadcrumbs, filter bar, sidebars
    ├── panes.rs      view layouts, per-pane header, interaction, tooltip
    ├── treemap_view.rs  cached tile layout, painting, labels
    ├── dialogs.rs    folder picker, export window, tag editor
    └── text.rs       width-aware truncation
```

Design notes:

- The library is GUI-free; `gui` is a default cargo feature. `cargo test --lib --no-default-features` exercises the core in seconds.
- The tree is a flat `Vec<Node>` with `u32` ids; sizes are aggregated once, bottom-up, after the scan finishes. While scanning, `scanner/preview.rs` builds a depth-limited view (3 directory / 4 file levels, 12k nodes) from the same shared arena and folds deeper bytes into visible ancestors, so it never rescans the disk.
- Treemap tiles are plain rectangles produced by the core, independent of egui, and unit-tested for overlap and proportionality.
- JSON and CSV are written directly to the file (no `serde`, no full-tree copy) so million-entry trees export with flat memory.
- Treemap layout is cached per pane and invalidated only by focus/filter/depth/area/generation; hover and selection repaint without re-squaring (a synthetic 50k-node tree lays out in ~13 ms even in a debug build).
- Snapshots store a compact little-endian stream instead of JSON; the GUI labels a restored tree as a snapshot because directory timestamps cannot prove file contents are unchanged.

## Roadmap

- Installers: MSI / DMG / DEB (needs signing certificates and per-platform packaging).
- Per-directory incremental rescan is deliberately not implemented: a directory mtime does not change when an existing file is rewritten, so reusing subtrees would show stale sizes. Snapshots plus an explicit Rescan are the honest alternative.

## Known limitations

- A snapshot reflects the moment it was taken; rescan when you need fresh numbers.
- The live preview is shallow (3 directory / 4 file levels); its file-type totals only cover visible nodes and become exact when the full scan finishes.
- ADS bytes are reported separately and do not affect treemap areas.
- ADS enumeration is best-effort: files whose named streams cannot be read are
  treated as having zero streams, without aborting the scan; non-NTFS
  filesystems usually have no named streams.
- GitHub Actions on the private repository is limited by the account's billing state, so CI is currently manual.

## Licence

MIT — see [LICENSE](../LICENSE).

SpaceHound is an independent project. SpaceSniffer is a separate product by Uderzo Software; only its general idea inspired this implementation.
