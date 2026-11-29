# SpaceHound

**Sniff out lost disk space.**

A cross-platform disk space analyzer in Rust, inspired by [SpaceSniffer](https://www.uderzo.it/main_products/space_sniffer/index.html). Every file and folder becomes a rectangle whose area is proportional to the bytes it holds, so a glance tells you where the space went. Click a folder to zoom in, filter the tree, and export a report — all locally, with no indexing service and no telemetry.

![SpaceHound scanning C:\Windows\System32](docs/preview.png)

## Why another disk analyzer?

- **One scan, many views.** The tree, the details pane and the largest-files list all read from the same in-memory snapshot.
- **Filters keep the picture honest.** Folder areas are recomputed from the files that survive the filter, so a filtered treemap still adds up.
- **Fast on real disks.** Directory listings are split recursively across a rayon pool; a million-entry tree is built without a global lock per file.
- **Works over SSH.** `spacehound scan` prints a report and writes JSON/CSV without opening a window.
- **Safe around links.** Symlinks are never followed (they are counted), unreadable folders are recorded instead of aborting the scan.

## Build

Rust 1.80 or newer is required.

```bash
git clone https://github.com/<you>/spacehound.git
cd spacehound
cargo build --release
```

The binary lands in `target/release/spacehound` (`spacehound.exe` on Windows).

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
```

Headless scan:

```bash
spacehound scan /var/log --json report.json --csv files.csv --top 30
spacehound scan C:\ --min-size 10mb --depth 4 --threads 8
```

| Option | Meaning |
|--------|---------|
| `--json <FILE>` | Write the full tree as JSON |
| `--csv <FILE>` | Write one row per file, largest first |
| `--top <N>` | Entries in the terminal report (default 20) |
| `--min-size <SIZE>` | Ignore entries below `500kb`, `10mb`, … |
| `--depth <N>` | Limit the JSON tree depth |
| `--csv-limit <N>` | Export only the N largest files |
| `--threads <N>` | Scanner threads (default: logical CPUs) |
| `--one-file-system` | Stay on one filesystem (Unix) |
| `--skip-hidden` | Skip dot-prefixed entries |

### Interface

- **Treemap** — click selects, double-click a folder zooms in, `Backspace`/`Esc` goes up, `F5` rescans, `Ctrl+O` opens the folder picker.
- **Breadcrumbs** — jump back to any ancestor, with `Back`/`Up`/`Rescan` next to it.
- **Filter box** — see the syntax below; `Depth` controls how many levels the treemap draws.
- **Left sidebar** — volumes with usage bars, scan summary, file-type legend.
- **Right sidebar** — details of the focused folder, its contents, and the largest files in the scan.
- **Drag and drop** — drop a folder anywhere in the window to scan it.
- **Exports** — JSON or CSV from the toolbar, path editable, errors shown in the dialog.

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
├── export.rs         streamed JSON / CSV / text report
├── format.rs         human sizes, counts, durations
├── fonts.rs          cross-platform CJK font lookup
├── app.rs            application state and egui frame
└── ui/
    ├── theme.rs      dark/light palettes
    ├── panels.rs     toolbar, breadcrumbs, filter bar, sidebars
    ├── treemap_view.rs  recursive tile painting and labels
    ├── dialogs.rs    folder picker and export window
    └── text.rs       width-aware truncation
```

Design notes:

- The library is GUI-free; `gui` is a default cargo feature. `cargo test --lib --no-default-features` exercises the core in seconds.
- The tree is a flat `Vec<Node>` with `u32` ids; sizes are aggregated once, bottom-up, after the scan finishes.
- Treemap tiles are plain rectangles produced by the core, independent of egui, and unit-tested for overlap and proportionality.
- JSON and CSV are written directly to the file (no `serde`, no full-tree copy) so million-entry trees export with flat memory.

## Roadmap

- Colour tags and multiple views per scan.
- NTFS alternate data streams.
- Scan cache and incremental rescan.
- Shell context-menu integration.
- HTML report export.

## Licence

MIT — see [LICENSE](LICENSE).

SpaceHound is an independent project. SpaceSniffer is a separate product by Uderzo Software; only its general idea inspired this implementation.
