#!/usr/bin/env python3
"""Check the links in the built mdbook site.

Fails if a relative link inside page content points at a missing page or
anchor, or if a redirect in book.toml points at a missing page. External
links are not fetched.

Usage: python3 docs/check_links.py [docs/book]
"""

from __future__ import annotations

import html
import re
import sys
import tomllib
from pathlib import Path

DOCS = Path(__file__).resolve().parent
EXTERNAL = re.compile(r"^(?:[a-z][a-z0-9+.-]*:|//)", re.IGNORECASE)


def page_ids(page: Path, cache: dict[Path, set[str]]) -> set[str]:
    if page not in cache:
        cache[page] = set(re.findall(r'\bid="([^"]+)"', page.read_text(encoding="utf-8")))
    return cache[page]


def content(text: str) -> str:
    """The page's <main> element, so theme navigation is not checked."""
    start, end = text.find("<main>"), text.find("</main>")
    return text[start:end] if start >= 0 and end > start else text


def check_links(book: Path) -> list[str]:
    problems: list[str] = []
    ids: dict[Path, set[str]] = {}
    for page in sorted(book.rglob("*.html")):
        text = page.read_text(encoding="utf-8")
        if 'http-equiv="refresh"' in text:
            continue  # redirect pages are checked against book.toml
        for href in re.findall(r'href="([^"]+)"', content(text)):
            href = html.unescape(href)
            if EXTERNAL.match(href):
                continue
            path, _, anchor = href.partition("#")
            target = (page.parent / path).resolve() if path else page
            if target.is_dir():
                target = target / "index.html"
            where = page.relative_to(book)
            if not target.exists():
                problems.append(f"{where}: link to missing page {href}")
            elif anchor and target.suffix == ".html" and anchor not in page_ids(target, ids):
                problems.append(f"{where}: link to missing anchor {href}")
    return problems


def check_redirects(book: Path) -> list[str]:
    config = tomllib.loads((DOCS / "book.toml").read_text(encoding="utf-8"))
    redirects = config.get("output", {}).get("html", {}).get("redirect", {})
    problems = []
    for source, destination in redirects.items():
        page = book / source.lstrip("/")
        if not page.exists():
            problems.append(f"redirect {source}: page was not generated")
        elif not EXTERNAL.match(destination):
            target = (page.parent / destination.partition("#")[0]).resolve()
            if not target.exists():
                problems.append(f"redirect {source}: target {destination} does not exist")
    return problems


def main() -> int:
    book = Path(sys.argv[1]) if len(sys.argv) > 1 else DOCS / "book"
    if not (book / "index.html").exists():
        print(f"{book} is not a built book; run `mdbook build docs` first", file=sys.stderr)
        return 2
    problems = check_links(book) + check_redirects(book)
    for problem in problems:
        print(problem, file=sys.stderr)
    pages = sum(1 for _ in book.rglob("*.html"))
    if problems:
        print(f"{len(problems)} link problems in {pages} HTML files", file=sys.stderr)
        return 1
    print(f"links ok: {pages} HTML files; every internal link, anchor, and redirect resolves")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
