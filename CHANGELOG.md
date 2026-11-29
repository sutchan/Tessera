# Changelog

All notable changes to SpaceHound are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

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


### Known limitations

- Colour tags, multi-view layout, NTFS alternate data streams and scan caching
  from SpaceSniffer are not implemented yet; see `docs/tasks.md`.
