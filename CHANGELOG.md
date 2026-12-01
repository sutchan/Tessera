# Changelog

All notable changes to Tessera are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Standalone static project showcase at `site/` (single-file HTML, inline CSS
  and JS, self-contained screenshots, lightbox, responsive layout). Vercel
  deploys it as a static site; Rust sources are excluded from the upload.
- Showcase light/dark theme switch: the header toggle persists the choice in
  `localStorage` (`tessera-theme`), otherwise follows
  `prefers-color-scheme`; ARIA state and `theme-color` stay in sync. App
  screenshots, code blocks, the download panel, footer, lightbox and toast
  remain dark islands in light mode.
- Live scan preview: selecting a volume or path immediately builds a
  depth-limited treemap (3 directory / 4 file levels, 12k nodes) from the
  shared scanner arena and refreshes it every 260 ms, folding deeper bytes into
  visible ancestors. The complete tree replaces the preview when the scan ends.
- Settings dialog and `settings.txt` persistence: language, theme, ADS,
  skip-hidden, scanner threads and restore-on-launch. The status bar adds a
  one-click 中文 / English toggle, and the whole GUI (toolbar, sidebars, dialogs,
  help, exports and status messages) is localised.
- `tessera-cli` console binary. Release `tessera.exe` now uses the
  Windows GUI subsystem (`Subsystem 2`), so launching the GUI no longer opens a
  console window; the CLI keeps the console subsystem for scripts and SSH.

### Fixed

- Vercel deployment no longer runs `cargo build` in an environment whose rustc
  1.92 cannot satisfy the project's 1.95 MSRV (and which lacks Linux GUI
  libraries). `vercel.json` pins `framework: null`, a no-op build command and
  `outputDirectory: site`; `.vercelignore` keeps `Cargo.toml`/`target/` out of
  the build input.
- Filter keywords are consistently case-insensitive: `NAME:`, `TYPE:`, `EXT:`
  and `DIR`/`FILE` all work in any case, and the original value after `name:`
  is preserved for display.
- Showcase theme toggle exposes a stable `role="switch"` / `aria-checked`
  state, and the 320px hero buttons stack instead of wrapping.

### Changed

- Project naming is now Tessera throughout: crate/library, both binaries, the
  platform config directory, font environment variables, docs and the showcase
  use `Tessera` / `tessera`, and snapshot magic is `TSC1`.
- CI Clippy now covers `--all-features` (including the development-only
  `screenshot` feature), and a headless `cargo check --no-default-features
  --all-targets` step verifies both binaries without GUI dependencies.

### Docs

- Added a project documentation set: `docs/architecture.md` (module
  boundaries, data flow, formats, invariants), `docs/functional-spec.md`
  (requirements, CLI contract, acceptance), `docs/project-standard.md`
  (SSOT, tasks, quality gates, release and security rules) and
  `docs/feasibility.md` (feasibility verdict, measured baseline, risks and
  gates), plus `docs/README.md` as the index.
- README (Chinese and English) now indexes the documentation, uses current
  module paths, localises the Chinese UI labels it quotes, and records the
  measured 408k-file/146s/162MB baseline plus the real limitations: logical
  versus allocated size, hard links, non-UTF-8 names, export-filter scope,
  fixed CLI/HTML languages, CLI Ctrl-C/BrokenPipe and CJK font fallback.
- Clarified that NTFS alternate-data-stream enumeration is best-effort: an
  unreadable stream is treated as zero streams and never aborts the scan.

## [0.4.2] - 2026-12-01

### Fixed

- Directory navigation on large scans is now much faster. The sidebar's
  file-category totals are cached by scan `generation` instead of walking the
  whole tree every frame; the details panel caches each folder's sorted child
  list by `(generation, focus, filter)` while colours still update instantly
  when tags or the theme change; and the treemap no longer sorts child nodes
  twice because `squarify` already sorts them by weight.

## [0.4.1] - 2026-11-30

### Fixed

- `type:` filters mixing known and unknown categories (e.g. `type:video,xyz`)
  no longer duplicate the token in the status bar's `unrecognized:` note.
- The scan overlay's progress bar no longer shows a misleading constant 0%
  percentage; it stays an animated indeterminate bar because the scanner
  cannot know the total up front.
- The scanner no longer clones every directory's child list just to drop it,
  removing one avoidable allocation per directory on large trees.
- Stable IDs added to the scan overlay's progress bar and percentage labels.

### Released

- Tag `v0.4.1` → `d5232b2`; CI run 46340800163 green on Ubuntu / macOS /
  Windows plus the Rust 1.95 MSRV job. Windows x64 portable zip attached to
  [the GitHub release](https://github.com/sutchan/tessera/releases/tag/v0.4.1).

## [0.4.0] - 2026-11-30

### Added

- Stable semantic IDs for the scan path, per-view filters, export/tag/picker
  inputs, each split pane and the HTML report sections, so UI automation and
  bug reports can address exact widgets.
- MSRV CI job (`cargo check --all-targets` on Rust 1.95) and SHA256 checksum
  files next to every release archive.

### Changed

- Split every Rust source file over 200 lines into focused modules:
  `model`, `scanner`, `cache`, `filter`, `tags`, `treemap`, `cli`, `export`,
  `ui::dialogs`, `ui::panes` and `ui::treemap_view`.
- Declared MSRV is now 1.95 (matching `eframe 0.37` / `sysinfo 0.40`); the
  release workflow builds the matrix target and packages its artifacts.
- Version bumped to 0.4.0. No standalone `/prototype` directory exists in the
  repository; the audit used README, `docs/tasks.md` and the preview/report
  screenshots as the visual and behaviour baseline.

### Fixed

- JSON export no longer emits a trailing comma for file nodes; output parses
  with strict JSON readers.
- `dir`/`folder` filters keep real folder weight instead of collapsing to zero.
- Treemaps no longer truncate folders to 120 children; every weighted child is
  laid out, and undrawn nodes are reported with their size.
- Empty directories are accepted as valid scans; cancelled scans no longer
  overwrite the previous snapshot.
- Snapshot loading rejects impossible node counts, caps names at 64 KiB and
  caps pre-allocation; saves are atomic via a temporary file and rename.
- A panicking scan worker reports failure instead of leaving the UI stuck
  forever; poisoned locks are recovered.
- Filtered details use filtered sizes consistently and show `200 of N`.
- Folder picker filters directories before the 2,500-entry cap and says when
  the list is truncated.
- CSV export escapes spreadsheet formulas; HTML counts and ADS figures follow
  the filtered view; non-UTF-8 names are skipped with an error instead of
  producing unreachable paths.
- `--top 0`, `Top-level entries`, unknown filter tokens and default export
  locations behave predictably.

## [0.3.0] - 2026-11-29

### Added

- HTML report export: one self-contained page with an inline SVG treemap,
  category legend and the largest files table. Available as `--html` and from
  the GUI toolbar; when a view has an active filter the report follows it.
- NTFS alternate data streams: `--streams` (and an `ADS` toggle in the GUI)
  counts named streams per file via `FindFirstStreamW`/`FindNextStreamW`, sums
  their bytes and shows them in the summary, details, JSON, CSV, HTML and
  terminal report. Stream bytes stay separate from the file size so treemap
  areas remain truthful.
- Scan cache: finished scans are kept in memory (four most recent) and can be
  reopened from the sidebar without touching the disk. The last scan is also
  written to a compact binary snapshot (`cache::default_path`, `--snapshot`)
  that `Restore last scan` loads on the next launch, clearly labelled as a
  snapshot.
- File-manager integration: `Reveal` selects the focused item in Explorer /
  Finder (xdg-open's parent on Linux) and `Open folder` opens its container.
- Layout cache: tile geometry is recomputed only when focus, filter, depth,
  area or generation changes; hover and selection repaint cached tiles.
- Regression test that lays out a 50k-node synthetic tree and asserts the tile
  budget and a generous time bound; measured ~13 ms in a debug build.

### Changed

- `treemap_view` was split into `layout` and `paint`; folder decorations
  (tag strips, error dots) are painted after children in reverse order.
- JSON summaries and nodes expose `ads_streams` / `ads_bytes`; CSV appends the
  same columns; the HTML report gains an ADS note when streams were counted.
- `tags::config_path` now builds on a shared `config_dir`.
- Version bumped to 0.3.0.

### Known limitations

- Snapshots can be stale: directory timestamps cannot prove file contents are
  unchanged, so per-directory incremental rescan is deliberately not
  implemented; Rescan is always available.
- Installers (MSI/DMG/DEB) require signing certificates and per-platform
  packaging toolchains, so 0.3.0 ships as an archive.

## [0.2.0] - 2026-11-29

### Added

- Colour tags: up to eight rules (same syntax as the filter box), each with a
  colour; matching files are painted, folders get a bottom strip when tagged
  content lives inside, details list the tags. Rules persist to `tags.txt` in
  the platform config folder, with sensible starter tags.
- Multiple views: one scan can be shown in 1, 2 or 4 treemap panes, each with
  its own zoom position, filter, depth and selection. Toolbar buttons and
  `Ctrl+1` / `Ctrl+2` / `Ctrl+4` switch layouts; clicking a pane makes it active.
- `--views N` opens the GUI with a split layout, useful for screenshots and
  multi-monitor setups.
- Tag editor dialog with colour swatches; tags can be added and removed from
  the sidebar.

### Changed

- Breadcrumbs and the filter/depth bar now follow the active view.
- The details pane shows tag chips for the focused folder.
- The default README is Simplified Chinese; the English version moved to
  `docs/README.en.md`, with cross-links in both directions.

### Known limitations

- NTFS alternate data streams, scan caching and HTML report export are still
  unimplemented; see `docs/tasks.md`.

## [0.1.0] - 2026-11-29

### Added

- Parallel disk scanner with cancellation, live progress, permission-error
  counting and symlink loop protection.
- Squarified treemap layout with zoomable navigation, breadcrumbs and double
  click drill-down.
- Filters: size bounds, extension, category, name substring, file/folder kind,
  plus quoted phrases; treemap areas stay honest to filtered bytes.
- Exports: streamed JSON tree, CSV of the largest files, and a terminal report.
- GUI: volumes sidebar, details pane, largest-files list, dark/light themes,
  CJK font fallback, drag-and-drop folders, in-app export dialog.
- CLI: `tessera scan` for headless use over SSH with `--json`, `--csv`,
  `--top`, `--min-size`, `--depth`, `--csv-limit`, `--threads`,
  `--one-file-system`, `--skip-hidden`.
- Optional `screenshot` feature to capture the window for documentation.
- GitHub Actions CI matrix for Linux, macOS and Windows (fmt, clippy, tests,
  release build).

### Fixed

- Strict size filters (`>1kb`) no longer match the boundary value.
- `tessera --shot FILE PATH` parsed the screenshot path as a scan path.
