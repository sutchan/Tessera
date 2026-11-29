# Changelog

All notable changes to SpaceHound are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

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
- CLI: `spacehound scan` for headless use over SSH with `--json`, `--csv`,
  `--top`, `--min-size`, `--depth`, `--csv-limit`, `--threads`,
  `--one-file-system`, `--skip-hidden`.
- Optional `screenshot` feature to capture the window for documentation.
- GitHub Actions CI matrix for Linux, macOS and Windows (fmt, clippy, tests,
  release build).

### Fixed

- Strict size filters (`>1kb`) no longer match the boundary value.
- `spacehound --shot FILE PATH` parsed the screenshot path as a scan path.
