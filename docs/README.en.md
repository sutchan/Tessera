<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../assets/brand/tessera-logo-light.png">
    <img src="../assets/brand/tessera-logo-dark.png" width="380" alt="Tessera">
  </picture>
</p>

**See where your disk space went.**

[简体中文](../README.md) | English

[![CI](https://github.com/sutchan/Tessera/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/sutchan/Tessera/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/sutchan/Tessera?sort=semver)](https://github.com/sutchan/Tessera/releases)
[![License](https://img.shields.io/github/license/sutchan/Tessera)](https://github.com/sutchan/Tessera/blob/main/LICENSE)

A cross-platform disk space treemap analyzer in Rust, inspired by [SpaceSniffer](https://www.uderzo.it/main_products/space_sniffer/index.html). Every file and folder becomes a rectangle whose area is proportional to its bytes. Colour tags, up to four linked views, filters, HTML/JSON/CSV export and NTFS alternate streams — all local, with no indexing service and no telemetry.

![Tessera scanning a Rust source tree](preview.png)

## Get it

- **Windows x64 portable build**: [Tessera 0.4.3](https://github.com/sutchan/Tessera/releases/tag/v0.4.3), unzip and run; includes both GUI and CLI.
- **Other platforms or latest code**: build from source.
- **Project showcase**: [tessera.appti.cn](https://tessera.appti.cn), with Chinese/English and light/dark switching.

## Quick start

Rust 1.95 or newer is required.

```bash
git clone https://github.com/sutchan/Tessera.git
cd Tessera
cargo build --release
```

Build outputs in `target/release/`:

- `tessera` / `tessera.exe`: the GUI; Windows release builds open no console window.
- `tessera-cli` / `tessera-cli.exe`: the console binary, suitable for scripts and SSH.

Platform prerequisites:

- **Windows**: MSVC toolchain (Visual Studio Build Tools, including `cvtres`) and the Windows 10/11 SDK import libraries.
- **macOS**: Xcode Command Line Tools.
- **Linux**: `libxkbcommon-dev libwayland-dev libx11-dev libxcursor-dev libxrandr-dev libxi-dev libgl1-mesa-dev`.

Build without the GUI (library and CLI only):

```bash
cargo build --release --no-default-features
```

## Highlights

- **One scan, many views**: up to four treemap panes share the same scan, with independent zoom and filters; the details pane and largest-files list stay in sync.
- **Colour tags**: paint files by rules such as `*.dll`, `type:video`, `name:cache` or `>500mb`, with a colour strip on folders that contain matches.
- **Shareable HTML reports**: one self-contained file with an SVG treemap, legend and largest-files table.
- **Live preview while scanning**: shallow folder tiles appear immediately and refresh every 260 ms, without waiting for the whole disk.
- **Cache and snapshots**: reopen scans from this session instantly; restore the previous scan on launch, clearly marked as possibly stale.
- **Separate GUI and CLI**: the desktop binary opens no console; `tessera-cli` keeps full output for automation and headless environments.
- **Directory-level parallelism**: directory listings are split across a Rayon pool; symlinks are never followed and unreadable folders are recorded without aborting the scan.

## Usage

```bash
tessera                  # open the GUI at your home folder
tessera ~/Downloads
tessera --views 4 ~/Pictures   # four views on one scan
```

Headless scan:

```bash
tessera-cli scan /var/log --json report.json --csv files.csv
tessera-cli scan C:\ --html report.html --min-size 10mb --threads 8
```

Common options:

| Option | Meaning |
|--------|---------|
| `--html <FILE>` | Write a self-contained HTML treemap report |
| `--json <FILE>` | Write the full tree as JSON |
| `--csv <FILE>` | Write one row per file, largest first |
| `--snapshot <FILE>` | Save a snapshot the GUI can reopen |
| `--min-size <SIZE>` | Ignore entries below `500kb`, `10mb`, … |
| `--threads <N>` | Scanner threads, defaulting to logical CPUs |
| `--streams` | Count NTFS alternate data streams (Windows) |

See `tessera-cli scan --help` for the full set.

The interface is straightforward: pick a volume or path to start scanning; click the top-left volume chip to switch volumes, or double-click it (or the Tessera name) to scan the next volume directly. Scan and Stop share one primary button, the Export ▼ menu groups JSON, CSV and HTML, and `1` / `2` / `4` split the view; the sidebar lists volumes compactly as drive plus label and marks the active one. The filter box accepts size, extension, type and name conditions. The larger Settings button at the top-right opens General / Scanning / Interface / About tabs for language, theme, threads, ADS, restore-on-launch, panel visibility, default zoom depth, version, repository, releases and local config paths. See the [functional specification](functional-spec.md) for details.

## Known limitations

- A snapshot reflects the moment it was taken; rescan when you need fresh numbers.
- Sizes are logical file lengths: compressed, sparse and deduplicated files may be overstated, and hard links are counted more than once.
- ADS bytes are reported separately and do not affect treemap areas.
- GUI HTML export applies the full active filter, JSON only inherits its size floor, and CSV exports the full tree.
- CLI help and terminal reports are English-only, the HTML report is Chinese-only. CJK fonts come from the OS; use `TESSERA_FONT` to override.
- `tessera-cli` does not install a graceful Ctrl-C handler, so an interrupted long scan ends by OS default. Broken pipes on stdout/stderr are tolerated and no longer panic.

## Documentation

- [Documentation index](README.md)
- [Architecture](architecture.md)
- [Functional specification](functional-spec.md)
- [Tasks](tasks.md)
- [Contributing](../CONTRIBUTING.md)
- [Security policy](../SECURITY.md)
- [CHANGELOG](../CHANGELOG.md)

## Licence

MIT — see [LICENSE](../LICENSE).

Tessera is an independent project. SpaceSniffer is a separate product by Uderzo Software; only its general idea inspired this implementation.
