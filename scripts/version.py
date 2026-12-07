#!/usr/bin/env python3
"""Keep Tessera's release version identical across its declared surfaces.

`VERSION` at the repository root is the single source of truth. This script
does not invent a version from any other file: it reads `VERSION`, then checks
or rewrites the managed surfaces that must display the current release version.

Commands:
    show    Print the authoritative version.
    check   Fail if any managed surface is missing or disagrees.
    sync    Rewrite managed surfaces to match `VERSION`.
    bump    Raise `VERSION` by major/minor/patch, then rewrite managed surfaces.
"""

from __future__ import annotations

import argparse
import re
import sys
from dataclasses import dataclass
from pathlib import Path

SEMVER = re.compile(r"^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$")
VERSION_FILE = "VERSION"


@dataclass(frozen=True)
class Surface:
    path: str
    label: str
    pattern: str
    replacement: str
    expected: int = 1


# Every mutable, current-release version surface. Historical records such as
# CHANGELOG entries, tasks-done.md, feasibility snapshots and git tags are
# intentionally absent: they describe the past and must not be rewritten.
SURFACES = (
    Surface(
        "Cargo.toml",
        "crate package version",
        r'(?m)(^\[package\]\r?\nname = "tessera"\r?\nversion = ")([0-9]+\.[0-9]+\.[0-9]+)(")',
        r"\g<1>{version}\g<3>",
    ),
    Surface(
        "Cargo.lock",
        "locked tessera package version",
        r'(?m)(^\[\[package\]\]\r?\nname = "tessera"\r?\nversion = ")([0-9]+\.[0-9]+\.[0-9]+)(")',
        r"\g<1>{version}\g<3>",
    ),
    Surface(
        "README.md",
        "Chinese download release link",
        r"(\[Tessera )([0-9]+\.[0-9]+\.[0-9]+)(\]\(https://github\.com/sutchan/tessera-disk-analyzer/releases/tag/v)([0-9]+\.[0-9]+\.[0-9]+)(\))",
        r"\g<1>{version}\g<3>{version}\g<5>",
    ),
    Surface(
        "docs/README.en.md",
        "English download release link",
        r"(\[Tessera )([0-9]+\.[0-9]+\.[0-9]+)(\]\(https://github\.com/sutchan/tessera-disk-analyzer/releases/tag/v)([0-9]+\.[0-9]+\.[0-9]+)(\))",
        r"\g<1>{version}\g<3>{version}\g<5>",
    ),
    Surface(
        "site/index.html",
        "showcase release badge",
        r'(<span class="ver-badge">LATEST RELEASE · v)([0-9]+\.[0-9]+\.[0-9]+)(</span>)',
        r"\g<1>{version}\g<3>",
    ),
    Surface(
        "site/index.html",
        "showcase Chinese lead",
        r"(当前版本 <strong>)([0-9]+\.[0-9]+\.[0-9]+)(</strong>)",
        r"\g<1>{version}\g<3>",
    ),
    Surface(
        "site/index.html",
        "showcase English lead",
        r"(Current version <strong>)([0-9]+\.[0-9]+\.[0-9]+)(</strong>)",
        r"\g<1>{version}\g<3>",
    ),
    Surface(
        "site/index.html",
        "showcase release button",
        r'(id="downloadRelease" href="https://github\.com/sutchan/tessera-disk-analyzer/releases/tag/v)([0-9]+\.[0-9]+\.[0-9]+)(")',
        r"\g<1>{version}\g<3>",
    ),
    Surface(
        "site/README.md",
        "showcase release note",
        r"(当前发布版本为 `)([0-9]+\.[0-9]+\.[0-9]+)(`)",
        r"\g<1>{version}\g<3>",
    ),
    Surface(
        "docs/project-standard.md",
        "project-standard baseline",
        r"(基线 `)([0-9]+\.[0-9]+\.[0-9]+)(`（审查起点)",
        r"\g<1>{version}\g<3>",
    ),
    Surface(
        "docs/project-standard.md",
        "project-standard current release",
        r"(\*\*当前状态\*\*：`)([0-9]+\.[0-9]+\.[0-9]+)(` 已发布（tag `v)([0-9]+\.[0-9]+\.[0-9]+)(`)",
        r"\g<1>{version}\g<3>{version}\g<5>",
    ),
    Surface(
        "docs/architecture.md",
        "architecture baseline",
        r"(基线：`)([0-9]+\.[0-9]+\.[0-9]+)(`（审查起点)",
        r"\g<1>{version}\g<3>",
    ),
    Surface(
        "docs/functional-spec.md",
        "functional-spec baseline",
        r"(当前实现基线（`)([0-9]+\.[0-9]+\.[0-9]+)(`，审查起点)",
        r"\g<1>{version}\g<3>",
    ),
)


def repo_root() -> Path:
    return Path(__file__).resolve().parent.parent


def read_version(root: Path) -> str:
    path = root / VERSION_FILE
    if not path.is_file():
        raise ValueError(f"{VERSION_FILE} is missing at {root}")
    data = path.read_bytes()
    if data.startswith(b"\xef\xbb\xbf"):
        raise ValueError(f"{VERSION_FILE} must not contain a UTF-8 BOM")
    try:
        text = data.decode("utf-8")
    except UnicodeDecodeError as exc:
        raise ValueError(f"{VERSION_FILE} is not valid UTF-8: {exc}") from exc
    if not text.endswith("\n") or text.count("\n") != 1 or "\r" in text:
        raise ValueError(f"{VERSION_FILE} must be one LF-terminated line")
    value = text[:-1]
    if value != value.strip():
        raise ValueError(f"{VERSION_FILE} must not contain surrounding whitespace")
    if not SEMVER.fullmatch(value):
        raise ValueError(
            f"{VERSION_FILE} must be stable SemVer MAJOR.MINOR.PATCH, got {value!r}"
        )
    return value


def read_text(root: Path, relative: str) -> str:
    try:
        return (root / relative).read_bytes().decode("utf-8")
    except FileNotFoundError as exc:
        raise ValueError(f"{relative} is missing") from exc
    except UnicodeDecodeError as exc:
        raise ValueError(f"{relative} is not valid UTF-8: {exc}") from exc


def plan(root: Path, version: str) -> tuple[dict[str, str], list[str]]:
    errors: list[str] = []
    updates: dict[str, str] = {}
    surfaces_by_path: dict[str, list[Surface]] = {}

    for surface in SURFACES:
        surfaces_by_path.setdefault(surface.path, []).append(surface)

    for relative, surfaces in surfaces_by_path.items():
        try:
            text = read_text(root, relative)
        except ValueError as exc:
            errors.append(str(exc))
            continue

        for surface in surfaces:
            replacement = surface.replacement.replace("{version}", version)
            updated, count = re.subn(surface.pattern, replacement, text)
            if count != surface.expected:
                errors.append(
                    f"{relative}: {surface.label} expected {surface.expected} "
                    f"reference(s), found {count}"
                )
            text = updated

        updates[relative] = text

    return updates, errors


def check(root: Path) -> int:
    version = read_version(root)
    updates, errors = plan(root, version)
    stale = [
        relative
        for relative, text in updates.items()
        if text != read_text(root, relative)
    ]

    if errors or stale:
        print(f"FAIL: version surfaces do not match VERSION {version}", file=sys.stderr)
        for error in errors:
            print(f"  - {error}", file=sys.stderr)
        for relative in stale:
            print(f"  - {relative}: stale version reference", file=sys.stderr)
        print("Run: python scripts/version.py sync", file=sys.stderr)
        return 1

    print(f"OK: VERSION {version}; {len(SURFACES)} managed version references are in sync")
    return 0


def sync(root: Path) -> int:
    version = read_version(root)
    updates, errors = plan(root, version)
    if errors:
        print("FAIL: refusing to sync; managed surfaces are incomplete", file=sys.stderr)
        for error in errors:
            print(f"  - {error}", file=sys.stderr)
        return 1

    changed = 0
    for relative, text in updates.items():
        current = read_text(root, relative)
        if text != current:
            (root / relative).write_bytes(text.encode("utf-8"))
            print(f"updated: {relative}")
            changed += 1

    if changed == 0:
        print(f"OK: VERSION {version}; all managed version references already in sync")
    else:
        print(f"OK: VERSION {version}; updated {changed} file(s)")
    return 0


def bump(root: Path, part: str) -> int:
    old = read_version(root)
    major, minor, patch = (int(value) for value in old.split("."))
    if part == "major":
        new = f"{major + 1}.0.0"
    elif part == "minor":
        new = f"{major}.{minor + 1}.0"
    else:
        new = f"{major}.{minor}.{patch + 1}"

    updates, errors = plan(root, new)
    if errors:
        print("FAIL: refusing to bump; managed surfaces are incomplete", file=sys.stderr)
        for error in errors:
            print(f"  - {error}", file=sys.stderr)
        return 1

    (root / VERSION_FILE).write_bytes((new + "\n").encode("utf-8"))
    for relative, text in updates.items():
        current = read_text(root, relative)
        if text != current:
            (root / relative).write_bytes(text.encode("utf-8"))
            print(f"updated: {relative}")

    print(f"OK: bumped {old} -> {new}; run checks and tag v{new} only when ready")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=repo_root(), help="repository root")
    subcommands = parser.add_subparsers(dest="command", required=True)
    subcommands.add_parser("show", help="print the authoritative version")
    subcommands.add_parser("check", help="verify every managed surface")
    subcommands.add_parser("sync", help="rewrite managed surfaces from VERSION")
    bump_parser = subcommands.add_parser("bump", help="raise VERSION and resync")
    bump_parser.add_argument("part", choices=("major", "minor", "patch"))
    args = parser.parse_args()

    try:
        if args.command == "show":
            print(read_version(args.root))
            return 0
        if args.command == "check":
            return check(args.root)
        if args.command == "sync":
            return sync(args.root)
        if args.command == "bump":
            return bump(args.root, args.part)
    except ValueError as exc:
        print(f"FAIL: {exc}", file=sys.stderr)
        return 1
    return 2


if __name__ == "__main__":
    raise SystemExit(main())
