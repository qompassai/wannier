#!/usr/bin/env python3
"""Conformance check for the unified MCP card (wannier cells/mcp-card, SPEC §7).

Reads a prerendered qompass.ai dist tree and checks EVERY MCP
card page under <dist>/solutions/mcp/<slug>/index.html:

  1. the six tab labels, in order; no price tab / pricing text;
  2. the Playground panel carries the not-functional notice and
     no form controls;
  3. every Skills-tab link resolves inside the dist tree;
  4. the Security panel carries the score line with P/F/U
     counts and the family blocks;
  5. the DOI element matches registry/doi-census.json (when
     given): resolving servers show concept + version DOIs;
     all others show no doi.org link.

Usage: check_mcp_card.py --dist DIST [--doi-census registry/doi-census.json]
Exit: 0 all pages conform; 1 any failure (named per page).
"""
import argparse
import json
import re
import sys
from html.parser import HTMLParser
from pathlib import Path

TABS = ["Overview", "Tools", "Versions", "Security", "Playground", "Skills"]
FAMILIES = [
    "Estate verification",
    "Provenance & signing",
    "Repository posture",
    "Dependency vulnerabilities",
    "Contents",
    "Best Practices criteria",
    "Producer practices",
]


class Panels(HTMLParser):
    """Collect the inner text + tags of each .mcp-panel div."""

    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.panels = {}
        self._cur = None
        self._depth = 0

    def handle_starttag(self, tag, attrs):
        a = dict(attrs)
        if self._cur is None and tag == "div" and "mcp-panel" in a.get("class", ""):
            for cls in a["class"].split():
                if cls.startswith("mcp-panel-"):
                    self._cur = cls[len("mcp-panel-"):]
            self._depth = 1
            self.panels[self._cur] = {"text": "", "tags": []}
            return
        if self._cur is not None:
            if tag == "div":
                self._depth += 1
            self.panels[self._cur]["tags"].append(tag)

    def handle_endtag(self, tag):
        if self._cur is not None and tag == "div":
            self._depth -= 1
            if self._depth == 0:
                self._cur = None

    def handle_data(self, data):
        if self._cur is not None:
            self.panels[self._cur]["text"] += data


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--dist", required=True)
    ap.add_argument("--doi-census")
    args = ap.parse_args()
    dist = Path(args.dist)
    census = {}
    if args.doi_census:
        census = json.loads(Path(args.doi_census).read_text())["entries"]

    pages = sorted((dist / "solutions" / "mcp").glob("*/index.html"))
    failures = []
    checked = 0
    for page in pages:
        slug = page.parent.name
        html = page.read_text()
        checked += 1
        # 1. tabs in order; no pricing
        pos = [html.find(f">{t}</label>") for t in TABS]
        if any(p < 0 for p in pos) or pos != sorted(pos):
            failures.append(f"{slug}: tab set/order wrong (positions {pos})")
        if re.search(r">\s*Price\s*<|\bPrice\s*:|\bpricing\b", html, re.I):
            failures.append(f"{slug}: pricing content present")
        p = Panels()
        p.feed(html)
        # 2. playground
        pg = p.panels.get("playground")
        if pg is None:
            failures.append(f"{slug}: no playground panel")
        else:
            if "not functional yet" not in pg["text"]:
                failures.append(f"{slug}: playground notice missing")
            bad = [t for t in pg["tags"] if t in ("button", "input", "select", "textarea", "form", "a")]
            if bad:
                failures.append(f"{slug}: playground panel carries controls/links {bad}")
        # 3. skills links resolve
        sk = p.panels.get("skills")
        if sk is None:
            failures.append(f"{slug}: no skills panel")
        for href in re.findall(r'href="(/solutions/skills/[^"]+|/registry/skills/v1/[^"]+)"', html):
            target = dist / href.lstrip("/")
            ok = (target / "index.html").exists() if href.startswith("/solutions/") else target.exists()
            if not ok:
                failures.append(f"{slug}: skills link does not resolve: {href}")
        # 4. security
        sec = p.panels.get("security")
        if sec is None:
            failures.append(f"{slug}: no security panel")
        else:
            if not re.search(r"Security score: \d+/100 \(\d+ pass · \d+ fail · \d+ not yet checked\)", sec["text"]):
                failures.append(f"{slug}: security score line missing/malformed")
            for fam in FAMILIES:
                if fam not in sec["text"]:
                    failures.append(f"{slug}: security family missing: {fam}")
        # 5. DOI vs census
        if census:
            entry = census.get(slug) or {}
            doi_links = re.findall(r'href="https://doi\.org/([^"]+)"', html)
            if entry.get("state") == "resolves":
                for want in (entry.get("concept_doi"), entry.get("version_doi")):
                    if want and want not in doi_links:
                        failures.append(f"{slug}: resolving DOI not linked: {want}")
            elif doi_links:
                failures.append(f"{slug}: DOI links present but census state is {entry.get('state')}: {doi_links}")
    print(f"conformance: {checked} pages checked, {len(failures)} failures")
    for f in failures:
        print("FAIL", f)
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
