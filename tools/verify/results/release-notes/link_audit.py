#!/usr/bin/env python3
"""Relative-link audit for the release-notes/docs refresh (R2, D-RN-9).

Resolves every markdown link/image in the given files against a root directory (use a
clean git worktree of the docs pin): local paths must exist (file), and any `#fragment`
must match a GitHub-style heading slug or an explicit id/anchor in the target file.
External http(s)/mailto/tel links are counted but not fetched.

Usage:
  python3 tools/verify/results/release-notes/link_audit.py --root WT \
      --files README.md CHANGELOG.md docs/user-guide.md docs/releases/v1.0.0.md \
      --json link_audit.json
"""
import argparse
import json
import re
import sys
from pathlib import Path

LINK_RE = re.compile(r"!?\[(?:[^\[\]]|\[[^\]]*\])*\]\(\s*<?([^)\s>]+)>?(?:\s+\"[^\"]*\")?\s*\)")
HEADING_RE = re.compile(r"^(#{1,6})\s+(.*?)\s*#*\s*$", re.M)
ID_RE = re.compile(r'(?:id|name)="([^"]+)"|id=\'([^\']+)\'|<a\s+id="([^"]+)"')


def slugify(text):
    t = text.strip().lower()
    t = re.sub(r"`([^`]*)`", r"\1", t)
    t = re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", t)  # links -> text
    t = re.sub(r"[*_~]", "", t)
    t = re.sub(r"[^\w\s-]", "", t, flags=re.UNICODE)
    t = re.sub(r"\s+", "-", t)
    return t


def anchors_of(path):
    text = path.read_text(encoding="utf-8", errors="replace")
    out = set()
    for m in HEADING_RE.finditer(text):
        out.add(slugify(m.group(2)))
    for m in ID_RE.finditer(text):
        out.update(g for g in m.groups() if g)
    # explicit HTML anchors <a name="..."> / <a id="..."> covered by ID_RE
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", required=True)
    ap.add_argument("--files", nargs="+", required=True)
    ap.add_argument("--json", default=None)
    args = ap.parse_args()
    root = Path(args.root).resolve()
    anchor_cache = {}
    summary = {"root": str(root), "files": {}, "totals": {"links": 0, "relative": 0,
               "external": 0, "internal_anchor": 0, "ok": 0, "broken": 0}}
    broken = []
    for rel in args.files:
        src = root / rel
        text = src.read_text(encoding="utf-8", errors="replace")
        entry = {"links": 0, "relative": 0, "external": 0, "internal": 0, "ok": 0, "broken": []}
        for m in LINK_RE.finditer(text):
            url = m.group(1).strip()
            entry["links"] += 1
            summary["totals"]["links"] += 1
            if url.startswith(("http://", "https://", "mailto:", "tel:")):
                entry["external"] += 1
                summary["totals"]["external"] += 1
                continue
            if url.startswith("#"):
                entry["internal"] += 1
                target = src
                frag = url[1:]
            else:
                entry["relative"] += 1
                summary["totals"]["relative"] += 1
                path_part, _, frag = url.partition("#")
                path_part = path_part.split("?", 1)[0]
                target = (src.parent / path_part).resolve()
                frag = frag or ""
            problems = []
            if not target.is_file():
                problems.append(f"missing file: {target.relative_to(root) if root in target.parents else target}")
            elif frag:
                if target not in anchor_cache:
                    anchor_cache[target] = anchors_of(target)
                if frag.lower() not in anchor_cache[target]:
                    problems.append(f"missing anchor #{frag} in {target.relative_to(root)}")
            if problems:
                entry["broken"].append({"url": url, "problems": problems,
                                        "line": text[:m.start()].count("\n") + 1})
                broken.append({"file": rel, "url": url, "line": text[:m.start()].count("\n") + 1,
                               "problems": problems})
            else:
                entry["ok"] += 1
                summary["totals"]["ok"] += 1
                summary["totals"]["internal_anchor"] += (1 if url.startswith("#") else 0)
        summary["files"][rel] = entry
    summary["broken"] = broken
    summary["totals"]["broken"] = len(broken)
    summary["verdict"] = "PASS" if not broken else "FAIL"
    if args.json:
        Path(args.json).write_text(json.dumps(summary, indent=1) + "\n")
    print(f"LINK_AUDIT {summary['verdict']} — {summary['totals']['links']} links "
          f"({summary['totals']['relative']} relative, {summary['totals']['external']} external, "
          f"{summary['totals']['internal_anchor']} internal-anchor), ok={summary['totals']['ok']}, "
          f"broken={summary['totals']['broken']}")
    for b in broken:
        print("  BROKEN", b["file"], f"L{b['line']}", b["url"], b["problems"])
    return 0 if not broken else 1


if __name__ == "__main__":
    sys.exit(main())
