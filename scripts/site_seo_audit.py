#!/usr/bin/env python3
"""Audit the Tessera showcase (site/) for page-level SEO and GEO quality.

Read-only. Checks every HTML document, then cross-checks sitemap.xml, robots.txt
and llms.txt against the pages actually shipped. Emits a JSON report so a run can
be compared with a stored baseline.

Usage:
    python scripts/site_seo_audit.py
    python scripts/site_seo_audit.py --json docs/site-seo-baseline.json
    python scripts/site_seo_audit.py --baseline docs/site-seo-baseline.json --strict
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from datetime import date, datetime, timezone
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from site_seo_checks import PAGES, ORIGIN, Document, check_document, internal_targets, issue, load  # noqa: E402

ROOT = Path(__file__).resolve().parents[1]
SITE = ROOT / "site"
AI_AGENTS = ("GPTBot", "ClaudeBot", "PerplexityBot", "Google-Extended")


def local_date(path: Path) -> str:
    return datetime.fromtimestamp(path.stat().st_mtime, tz=timezone.utc).date().isoformat()


def title_overlap(left: str, right: str) -> float:
    def grams(text: str) -> set[str]:
        clean = re.sub(r"[\s\W_]+", "", text.lower())
        return {clean[i : i + 3] for i in range(max(0, len(clean) - 2))}

    a, b = grams(left), grams(right)
    if not a or not b:
        return 0.0
    return len(a & b) / len(a | b)


def check_duplicates(docs: list[Document]) -> list[dict[str, str]]:
    found: list[dict[str, str]] = []
    indexed = [doc for doc in docs if not doc.page.noindex]
    for attr, code in (("title", "title.duplicate"), ("description", "description.duplicate")):
        seen: dict[str, str] = {}
        for doc in indexed:
            value = doc.title if attr == "title" else (doc.meta("description") or "")
            if value and value in seen:
                found.append(issue(code, "error", doc.page.url, f"same {attr} as {seen[value]}"))
            seen.setdefault(value, doc.page.url)
    h1s: dict[str, str] = {}
    for doc in indexed:
        h1 = next((text for level, text in doc.headings if level == 1), "")
        if h1 in h1s:
            found.append(issue("heading.duplicate", "error", doc.page.url, f"same h1 as {h1s[h1]}"))
        else:
            h1s[h1] = doc.page.url
    for i, left in enumerate(indexed):
        for right in indexed[i + 1 :]:
            ratio = title_overlap(left.title, right.title)
            if ratio >= 0.7:
                found.append(
                    issue("title.overlap", "warn", right.page.url, f"{ratio:.0%} 3-gram overlap with {left.page.url}")
                )
    return found


def check_internal_links(docs: list[Document]) -> list[dict[str, str]]:
    found: list[dict[str, str]] = []
    inlinks = {"/guide/": 0, "/cli/": 0, "/": 0}
    for doc in docs:
        targets = internal_targets(doc)
        for key in inlinks:
            if key in targets:
                inlinks[key] += 1
        if not doc.page.noindex:
            for required in ("/guide/", "/cli/"):
                if required not in targets:
                    found.append(issue("link.hub", "warn", doc.page.url, f"no link to {required}"))
        else:
            if "/" not in targets:
                found.append(issue("link.home", "error", doc.page.url, "no link back to the home page"))
    for key in ("/guide/", "/cli/"):
        if inlinks[key] < 2:
            found.append(issue("link.inlinks", "error", key, f"only {inlinks[key]} inlink(s); aim for 2+"))
    return found


def check_sitemap(docs: list[Document], site: Path) -> list[dict[str, str]]:
    found: list[dict[str, str]] = []
    path = site / "sitemap.xml"
    if not path.is_file():
        return [issue("sitemap.missing", "error", "/sitemap.xml", "sitemap.xml not found")]
    text = path.read_text(encoding="utf-8")
    locs = set(re.findall(r"<loc>(.*?)</loc>", text))
    expected = {doc.page.url for doc in docs if not doc.page.noindex}
    for missing in sorted(expected - locs):
        found.append(issue("sitemap.missing-url", "error", missing, "indexable page missing from sitemap"))
    for extra in sorted(locs - expected):
        found.append(issue("sitemap.extra-url", "error", extra, "sitemap lists a URL that is not an indexable page"))
    blocks = re.findall(r"<url>(.*?)</url>", text, re.S)
    for block in blocks:
        loc = re.search(r"<loc>(.*?)</loc>", block)
        if not loc:
            continue
        alternates = dict(re.findall(r'hreflang="([^"]+)"\s+href="([^"]+)"', block))
        if set(alternates) != {"zh-CN", "en", "x-default"}:
            found.append(issue("sitemap.hreflang", "error", loc.group(1), f"alternates are {sorted(alternates)}"))
        lastmod = re.search(r"<lastmod>(.*?)</lastmod>", block)
        if not lastmod:
            found.append(issue("sitemap.lastmod", "warn", loc.group(1), "no lastmod"))
    return found


def check_robots(site: Path) -> list[dict[str, str]]:
    found: list[dict[str, str]] = []
    path = site / "robots.txt"
    if not path.is_file():
        return [issue("robots.missing", "error", "/robots.txt", "robots.txt not found")]
    text = path.read_text(encoding="utf-8")
    if "User-agent: *" not in text or "Allow: /" not in text:
        found.append(issue("robots.allow-all", "error", "/robots.txt", "missing a permissive wildcard group"))
    if f"Sitemap: {ORIGIN}/sitemap.xml" not in text:
        found.append(issue("robots.sitemap", "error", "/robots.txt", "does not declare the sitemap URL"))
    if "Disallow: /404" in text:
        found.append(issue("robots.noindex-conflict", "warn", "/robots.txt", "404 is disallowed, so its noindex is never read"))
    for agent in AI_AGENTS:
        if f"User-agent: {agent}" not in text:
            found.append(issue("robots.ai-agent", "warn", "/robots.txt", f"{agent} is not explicitly allowed"))
    return found


def check_llms(docs: list[Document], site: Path) -> list[dict[str, str]]:
    found: list[dict[str, str]] = []
    path = site / "llms.txt"
    if not path.is_file():
        return [issue("llms.missing", "error", "/llms.txt", "llms.txt not found")]
    text = path.read_text(encoding="utf-8")
    for doc in docs:
        if doc.page.noindex:
            continue
        if doc.page.url not in text:
            found.append(issue("llms.page", "warn", doc.page.url, "page is not listed in llms.txt"))
    if "## Preferred citation" not in text:
        found.append(issue("llms.citation", "warn", "/llms.txt", "no citation guidance for generative engines"))
    return found


def run(site: Path = SITE) -> dict:
    docs: list[Document] = []
    for page in PAGES:
        path = site / page.path
        if not path.is_file():
            docs.append(Document(page=page, raw=""))
            continue
        docs.append(load(path, page))

    issues: list[dict[str, str]] = []
    for doc in docs:
        if not (site / doc.page.path).is_file():
            issues.append(issue("page.missing", "error", doc.page.url, f"{doc.page.path} not found"))
            continue
        issues.extend(check_document(doc, site))
    issues.extend(check_duplicates(docs))
    issues.extend(check_internal_links(docs))
    issues.extend(check_sitemap(docs, site))
    issues.extend(check_robots(site))
    issues.extend(check_llms(docs, site))

    errors = sum(1 for item in issues if item["severity"] == "error")
    warnings = len(issues) - errors
    return {
        "generated_at": datetime.now(timezone.utc).replace(microsecond=0).isoformat(),
        "site_root": str(site),
        "pages": [
            {
                "url": doc.page.url,
                "path": doc.page.path,
                "bytes": doc.bytes,
                "title": doc.title,
                "description_chars": len(doc.meta("description") or ""),
                "h1": next((text for level, text in doc.headings if level == 1), ""),
                "h2": sum(1 for level, _ in doc.headings if level == 2),
                "json_ld_types": sorted(doc.schema_types()),
                "noindex": doc.page.noindex,
                "modified": local_date(site / doc.page.path) if (site / doc.page.path).is_file() else None,
            }
            for doc in docs
        ],
        "summary": {"pages": len(docs), "errors": errors, "warnings": warnings, "checked_on": date.today().isoformat()},
        "issues": sorted(issues, key=lambda item: (item["severity"] != "error", item["page"], item["code"])),
    }


def diff_against(report: dict, baseline: dict) -> dict:
    def keys(payload: dict) -> set[tuple[str, str]]:
        issues = payload.get("issues", []) if isinstance(payload, dict) else payload
        return {(item["page"], item["code"]) for item in issues}

    before, after = keys(baseline), keys(report["issues"])
    return {
        "baseline_generated_at": baseline.get("generated_at"),
        "resolved": sorted(f"{page} :: {code}" for page, code in before - after),
        "added": sorted(f"{page} :: {code}" for page, code in after - before),
        "before": baseline.get("summary", {}),
        "after": report["summary"],
    }


def main() -> int:
    parser = argparse.ArgumentParser(description="Audit the Tessera showcase for SEO/GEO quality")
    parser.add_argument("--site", type=Path, default=SITE, help="site root to audit (default: repo site/)")
    parser.add_argument("--json", type=Path, help="write the report to this path instead of stdout")
    parser.add_argument("--baseline", type=Path, help="compare against a previously stored report")
    parser.add_argument("--strict", action="store_true", help="fail on warnings as well as errors")
    args = parser.parse_args()

    report = run(args.site)
    if args.baseline and args.baseline.is_file():
        report["comparison"] = diff_against(report, json.loads(args.baseline.read_text(encoding="utf-8")))
    payload = json.dumps(report, ensure_ascii=False, indent=2)
    if args.json:
        args.json.parent.mkdir(parents=True, exist_ok=True)
        args.json.write_text(payload + "\n", encoding="utf-8")
        summary = report["summary"]
        print(f"site audit: {summary['pages']} pages, {summary['errors']} error(s), {summary['warnings']} warning(s) -> {args.json}")
        if report.get("comparison"):
            print(f"  added: {len(report['comparison']['added'])}  resolved: {len(report['comparison']['resolved'])}")
    else:
        print(payload)
    blocking = report["summary"]["errors"] + (report["summary"]["warnings"] if args.strict else 0)
    return 1 if blocking else 0


if __name__ == "__main__":
    raise SystemExit(main())
