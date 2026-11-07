#!/usr/bin/env python3
"""Public-surface SEO acceptance: walk the live sitemap and assert per-URL invariants.

Checks, for every URL in sitemap.xml:
  - HTTP 200
  - canonical points at the page itself
  - no `noindex`
  - a non-empty meta description
  - exactly one <h1>
  - hreflang: zh page declares /en mirror, /en page declares the zh canonical

Usage:
    python3 scripts/check_public_seo.py                 # production
    python3 scripts/check_public_seo.py --base http://127.0.0.1:3199
"""

from __future__ import annotations

import argparse
import re
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

DEFAULT_BASE = "https://app.contextlm.top"
UA = "context-os-seo-acceptance/1.0"


def fetch(url: str, attempts: int = 3) -> tuple[int, str]:
    """curl 而不是 urllib：本机到该主机的 TLS 偶发 EOF，curl 稳定。"""
    last = ""
    for _ in range(attempts):
        proc = subprocess.run(
            ["curl", "-sS", "-m", "40", "-A", UA, "-w", "\n%{http_code}", url],
            capture_output=True,
            text=True,
        )
        if proc.returncode == 0 and proc.stdout:
            body, _, status = proc.stdout.rpartition("\n")
            return int(status or 0), body
        last = proc.stderr.strip() or f"curl exit {proc.returncode}"
    raise RuntimeError(last)


def attr(html: str, pattern: str) -> str | None:
    m = re.search(pattern, html)
    return m.group(1) if m else None


def alternates(html: str) -> list[tuple[str, str | None]]:
    """All (hreflang, href) pairs from <link> tags, attribute order agnostic."""
    pairs: list[tuple[str, str | None]] = []
    for tag in re.findall(r"<link[^>]*>", html):
        lang = attr(tag, r'hreflang="([^"]+)"')
        if lang is None:
            continue
        href = attr(tag, r'href="([^"]*)"')
        pairs.append((lang, href))
    return pairs


def check(url: str, base: str) -> list[str]:
    path = url[len(base):] or "/"
    problems: list[str] = []
    try:
        status, html = fetch(url)
    except Exception as exc:  # noqa: BLE001 - report and continue
        return [f"{path}: fetch failed ({exc})"]
    if status != 200:
        return [f"{path}: status {status}"]

    canonical = attr(html, r'<link[^>]*rel="canonical"[^>]*href="([^"]*)"')
    if canonical is None:
        canonical = attr(html, r'<link[^>]*href="([^"]*)"[^>]*rel="canonical"')
    if canonical and canonical != path:
        problems.append(f"{path}: canonical -> {canonical}")

    if re.search(r'<meta[^>]*name="robots"[^>]*content="[^"]*noindex', html):
        problems.append(f"{path}: noindex present")

    desc = attr(html, r'<meta[^>]*name="description"[^>]*content="([^"]*)"')
    if not desc or len(desc) < 10:
        problems.append(f"{path}: missing description")

    h1_count = len(re.findall(r"<h1[\s>]", html))
    if h1_count != 1:
        problems.append(f"{path}: {h1_count} h1 tags")

    alts = alternates(html)
    if path == "/en" or path.startswith("/en/"):
        if not any(lang == "zh-CN" and href and not href.startswith("/en") for lang, href in alts):
            problems.append(f"{path}: en page points back to the zh page")
    else:
        if not any(lang == "en" and href and href.startswith("/en") for lang, href in alts):
            problems.append(f"{path}: zh page missing en alternate")
    return problems


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--base", default=DEFAULT_BASE)
    parser.add_argument("--workers", type=int, default=6)
    args = parser.parse_args()
    base = args.base.rstrip("/")

    _, xml = fetch(f"{base}/sitemap.xml")
    urls = re.findall(r"<loc>([^<]+)</loc>", xml)
    print(f"sitemap: {len(urls)} URLs from {base}")

    problems: list[str] = []
    with ThreadPoolExecutor(max_workers=args.workers) as pool:
        for result in pool.map(lambda u: check(u, base), urls):
            problems.extend(result)

    for problem in problems:
        print("  !", problem)
    print(f"checked {len(urls)} URLs, {len(problems)} problems")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
