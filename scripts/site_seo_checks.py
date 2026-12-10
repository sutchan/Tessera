#!/usr/bin/env python3
"""Per-document parsing and checks for the Tessera showcase SEO/GEO audit.

Standard library only. Every check is read-only: the module parses one HTML file
and returns a list of issues so the CLI in ``site_seo_audit.py`` can aggregate
them, compare against a baseline and set an exit code.
"""

from __future__ import annotations

import json
from dataclasses import dataclass, field
from html.parser import HTMLParser
from pathlib import Path
from typing import Optional

ORIGIN = "https://tessera.appti.cn"
SOCIAL_IMAGE = f"{ORIGIN}/assets/social-preview.png"

SKIP_TAGS = {"script", "style", "svg"}


@dataclass(frozen=True)
class Page:
    """A page the audit knows about, described by URL rather than by file path."""

    path: str
    url: str
    lang: str
    schema_types: tuple[str, ...]
    noindex: bool = False
    max_bytes: int = 160_000
    min_h2: int = 6


PAGES: tuple[Page, ...] = (
    Page("index.html", f"{ORIGIN}/", "zh-CN", ("SoftwareApplication", "WebSite"), max_bytes=170_000, min_h2=7),
    Page(
        "guide/index.html",
        f"{ORIGIN}/guide/",
        "zh-CN",
        ("BreadcrumbList", "HowTo", "FAQPage"),
        max_bytes=100_000,
        min_h2=6,
    ),
    Page(
        "cli/index.html",
        f"{ORIGIN}/cli/",
        "zh-CN",
        ("BreadcrumbList", "TechArticle", "FAQPage"),
        max_bytes=100_000,
        min_h2=6,
    ),
    Page("404.html", f"{ORIGIN}/404.html", "zh-CN", (), noindex=True, max_bytes=12_000, min_h2=0),
)

# Served files that are not HTML pages but are legitimately linked.
ASSET_PREFIXES = ("/assets/",)
ASSET_FILES = ("/favicon.svg", "/favicon-32.png", "/apple-touch-icon.png", "/llms.txt", "/robots.txt", "/sitemap.xml")


@dataclass
class Document:
    page: Page
    raw: str
    html_attrs: dict[str, Optional[str]] = field(default_factory=dict)
    metas: list[dict[str, Optional[str]]] = field(default_factory=list)
    links: list[dict[str, Optional[str]]] = field(default_factory=list)
    anchors: list[dict[str, Optional[str]]] = field(default_factory=list)
    images: list[dict[str, Optional[str]]] = field(default_factory=list)
    headings: list[tuple[int, str]] = field(default_factory=list)
    json_ld: list[str] = field(default_factory=list)
    title: str = ""
    landmarks: set[str] = field(default_factory=set)
    has_skip_link: bool = False

    @property
    def bytes(self) -> int:
        return len(self.raw.encode("utf-8"))

    def meta(self, key: str) -> Optional[str]:
        for item in self.metas:
            if (item.get("name") or "").lower() == key.lower():
                return item.get("content")
            if (item.get("property") or "").lower() == key.lower():
                return item.get("content")
        return None

    def meta_names(self) -> set[str]:
        return {
            ((item.get("name") or item.get("property") or "").lower())
            for item in self.metas
            if item.get("content") is not None
        }

    def hreflang(self) -> dict[str, str]:
        return {
            (item.get("hreflang") or ""): (item.get("href") or "")
            for item in self.links
            if "alternate" in (item.get("rel") or "") and item.get("hreflang")
        }

    def canonical(self) -> Optional[str]:
        for item in self.links:
            if (item.get("rel") or "").lower() == "canonical":
                return item.get("href")
        return None

    def schema_types(self) -> set[str]:
        found: set[str] = set()

        def walk(node: object) -> None:
            if isinstance(node, dict):
                for key, value in node.items():
                    if key == "@type":
                        if isinstance(value, str):
                            found.add(value)
                        elif isinstance(value, list):
                            found.update(str(entry) for entry in value)
                    else:
                        walk(value)
            elif isinstance(node, list):
                for entry in node:
                    walk(entry)

        for block in self.json_ld:
            try:
                walk(json.loads(block))
            except json.JSONDecodeError:
                continue
        return found


class _Parser(HTMLParser):
    def __init__(self) -> None:
        super().__init__(convert_charrefs=True)
        self.doc = Document(page=PAGES[0], raw="")
        self._stack: list[str] = []
        self._heading: Optional[tuple[int, list[str]]] = None
        self._script: Optional[list[str]] = None
        self._script_json = False
        self._title: Optional[list[str]] = None
        self._skip_text = 0

    def handle_starttag(self, tag: str, attrs: list[tuple[str, Optional[str]]]) -> None:
        values = {key: value for key, value in attrs}
        if tag == "html":
            self.doc.html_attrs = values
        elif tag == "meta":
            self.doc.metas.append(values)
        elif tag == "link":
            self.doc.links.append(values)
        elif tag == "a":
            self.doc.anchors.append(values)
            if (values.get("href") or "") in ("#main", "#content") and "skip" in (values.get("class") or ""):
                self.doc.has_skip_link = True
        elif tag == "img":
            self.doc.images.append(values)
        elif tag in ("main", "header", "nav", "footer"):
            self.doc.landmarks.add(tag)
        elif tag == "title":
            self._title = []
        elif tag == "script":
            self._script_json = (values.get("type") or "").lower() == "application/ld+json"
            self._script = [] if self._script_json else None
            self._skip_text += 1
        elif tag in SKIP_TAGS:
            self._skip_text += 1
        elif len(tag) == 2 and tag[0] == "h" and tag[1].isdigit():
            self._heading = (int(tag[1]), [])

    def handle_endtag(self, tag: str) -> None:
        if tag == "title" and self._title is not None:
            self.doc.title = " ".join("".join(self._title).split())
            self._title = None
        elif tag == "script":
            if self._script is not None:
                self.doc.json_ld.append("".join(self._script))
                self._script = None
                self._script_json = False
            self._skip_text = max(0, self._skip_text - 1)
        elif tag in SKIP_TAGS:
            self._skip_text = max(0, self._skip_text - 1)
        elif tag in ("h1", "h2", "h3", "h4", "h5", "h6") and self._heading is not None:
            level, parts = self._heading
            self.doc.headings.append((level, " ".join("".join(parts).split())))
            self._heading = None

    def handle_data(self, data: str) -> None:
        if self._title is not None:
            self._title.append(data)
        if self._script is not None:
            self._script.append(data)
        if self._skip_text:
            return
        if self._heading is not None:
            self._heading[1].append(data)


def load(path: Path, page: Page) -> Document:
    parser = _Parser()
    parser.doc = Document(page=page, raw=path.read_text(encoding="utf-8"))
    parser.feed(parser.doc.raw)
    parser.close()
    return parser.doc


def issue(code: str, severity: str, page: str, message: str) -> dict[str, str]:
    return {"code": code, "severity": severity, "page": page, "message": message}


def _link_exists(site: Path, href: str) -> Optional[str]:
    """Resolve a root-relative href to a file path inside the site directory."""
    clean = href.split("#", 1)[0].split("?", 1)[0]
    if not clean.startswith("/") or clean.startswith("//"):
        return None
    if clean == "/" or clean.endswith("/"):
        candidate = site / clean.strip("/") / "index.html"
    else:
        candidate = site / clean.lstrip("/")
    return str(candidate) if candidate.is_file() else None


def check_document(doc: Document, site: Path) -> list[dict[str, str]]:
    page = doc.page
    url = page.url
    found: list[dict[str, str]] = []

    def expect(condition: bool, code: str, message: str, severity: str = "error") -> None:
        if not condition:
            found.append(issue(code, severity, url, message))

    expect(doc.bytes <= page.max_bytes, "page.weight", f"{doc.bytes} B exceeds the {page.max_bytes} B budget", "warn")
    expect(doc.html_attrs.get("lang") == page.lang, "html.lang", f'html lang is {doc.html_attrs.get("lang")!r}, expected {page.lang!r}')

    expect(bool(doc.title), "title.missing", "no <title>")
    expect(12 <= len(doc.title) <= 70, "title.length", f"title is {len(doc.title)} chars, aim for 12-70")
    expect("Tessera" in doc.title, "title.brand", "title does not mention Tessera", "warn")

    description = doc.meta("description") or ""
    expect(bool(description), "description.missing", "no meta description")
    expect(60 <= len(description) <= 220, "description.length", f"description is {len(description)} chars, aim for 60-220")
    expect(description != (doc.title or ""), "description.copy", "description duplicates the title", "warn")

    robots = (doc.meta("robots") or "").lower()
    if page.noindex:
        expect("noindex" in robots, "robots.noindex", "expected noindex on this page")
        expect(doc.canonical() is None, "canonical.on-404", "404 must not declare a canonical URL", "warn")
    else:
        expect("noindex" not in robots, "robots.indexable", "indexable page declares noindex")
        expect(doc.canonical() == url, "canonical.value", f"canonical is {doc.canonical()!r}, expected {url!r}")
        alternates = doc.hreflang()
        expect(set(alternates) == {"zh-CN", "en", "x-default"}, "hreflang.set", f"hreflang set is {sorted(alternates)}")
        expect(alternates.get("zh-CN") == url, "hreflang.zh", f"zh-CN points to {alternates.get('zh-CN')!r}")
        expect(alternates.get("en") == f"{url}?lang=en", "hreflang.en", f"en points to {alternates.get('en')!r}")
        expect(alternates.get("x-default") == url, "hreflang.default", f"x-default points to {alternates.get('x-default')!r}")

        expect(doc.meta("og:title") == doc.title, "og.title", "og:title differs from <title>", "warn")
        expect(bool(doc.meta("og:description")), "og.description", "og:description missing")
        expect(doc.meta("og:url") == url, "og.url", f"og:url is {doc.meta('og:url')!r}")
        expect(doc.meta("og:type") in ("website", "article"), "og.type", f"og:type is {doc.meta('og:type')!r}")
        expect(doc.meta("og:image") == SOCIAL_IMAGE, "og.image", "og:image must be the 1280x640 social preview")
        expect(doc.meta("og:image:width") == "1280" and doc.meta("og:image:height") == "640", "og.image.size", "og:image width/height must be 1280x640")
        expect(doc.meta("og:image:type") == "image/png", "og.image.type", "og:image:type missing or wrong")
        expect(bool(doc.meta("og:image:alt")), "og.image.alt", "og:image:alt missing")
        expect((doc.meta("twitter:card") or "") == "summary_large_image", "twitter.card", "twitter:card must be summary_large_image")
        expect(doc.meta("twitter:image") == SOCIAL_IMAGE, "twitter.image", "twitter:image must be the social preview")
        expect(bool(doc.meta("twitter:image:alt")), "twitter.image.alt", "twitter:image:alt missing")

    levels = [level for level, _ in doc.headings]
    h1s = [text for level, text in doc.headings if level == 1]
    expect(len(h1s) == 1, "heading.h1", f"expected exactly one h1, found {len(h1s)}")
    expect(bool(h1s and h1s[0]), "heading.h1-text", "h1 has no text")
    if levels:
        expect(levels[0] == 1, "heading.order", "first heading is not an h1")
        jumps = [(a, b) for a, b in zip(levels, levels[1:]) if b > a + 1]
        expect(not jumps, "heading.jump", f"heading level jumps: {jumps[:3]}")
    expect(sum(1 for level in levels if level == 2) >= page.min_h2, "heading.h2", f"expected at least {page.min_h2} h2 sections")

    for image in doc.images:
        src = image.get("src") or ""
        expect("alt" in image, "img.alt", f"image without alt: {src or '(inline)'}")
        if src:
            expect(bool(image.get("width")) and bool(image.get("height")), "img.size", f"image without width/height: {src}", "warn")

    types: set[str] = set()
    for block in doc.json_ld:
        try:
            json.loads(block)
        except json.JSONDecodeError as err:
            found.append(issue("jsonld.parse", "error", url, f"invalid JSON-LD: {err}"))
    types = doc.schema_types()
    for wanted in page.schema_types:
        expect(wanted in types, "jsonld.type", f"missing structured data type {wanted}")

    expect("main" in doc.landmarks, "a11y.main", "no <main> landmark", "warn")
    expect(bool(doc.anchors) and any((a.get("href") or "").startswith("#main") for a in doc.anchors), "a11y.skip", "no skip link to #main", "warn")

    internal = [a.get("href") or "" for a in doc.anchors if (a.get("href") or "").startswith("/")]
    for href in internal:
        path = href.split("#", 1)[0].split("?", 1)[0]
        if not path or path in ASSET_FILES or path.startswith(ASSET_PREFIXES):
            continue
        expect(_link_exists(site, href) is not None, "link.broken", f"internal link target missing: {href}")
    return found


def internal_targets(doc: Document) -> set[str]:
    """Root-relative link targets without query or fragment."""
    return {
        (a.get("href") or "").split("#", 1)[0].split("?", 1)[0]
        for a in doc.anchors
        if (a.get("href") or "").startswith("/") and not (a.get("href") or "").startswith("//")
    }
