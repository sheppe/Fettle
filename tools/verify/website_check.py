#!/usr/bin/env python3
"""Phase website (WEB-T4) — independent static verification of the Fettle project homepage.

Read-only checks (never edits site/, README, CHANGELOG, workflow). Stdlib Python + PyYAML.

Groups (PLAN D-WEB-1..7, brief WEB-T4):
  A files & local references      site files/shas/bytes; every src/href/CSS url() resolves
                                  under site/; no escapes; internal #anchors resolve to ids
  B self-containment              no <script>/<iframe>/<object>/<embed>/stylesheet link;
                                  no @import/@font-face/url(http)/src=http; system fonts only;
                                  external <a> navigation counted separately
  C structure & a11y              doctype, lang, charset, viewport, title/meta/canonical/OG/
                                  twitter, favicons, one h1, heading order, unique ids, skip
                                  link = first focusable -> #main, landmarks, aria-labelledby
                                  ids, img alts, Ko-fi names, aria-hidden not focusable,
                                  no tabindex > 0, prefers-reduced-motion, :focus-visible
  D copy / fact assertions        D-WEB-2 required strings + negative assertions (owlbear
                                  never called clean, no CI-green claim, no telemetry
                                  contradiction, no placeholders)
  E link allow-list               external hrefs limited to the repo + allowed subpaths +
                                  ko-fi; target=_blank rel=noopener; internal anchors
  F README/CHANGELOG/FUNDING/Pages  README lines/sections, CHANGELOG bullet, FUNDING.yml,
                                  pages.yml trigger/permissions/concurrency/job/steps
  G hygiene / scope               git diff SCOPE_BASE..HEAD -- crates empty (SCOPE_BASE =
                                  fix18 code pin eeb249f, re-baselined per O-2); check_docs 27/27;
                                  SPDX 111/111; site files type/size (< 1.5 MB); docs/website

Usage: python3 tools/verify/website_check.py [--json PATH] [--repo ROOT] [--quiet]
Exit code 0 only when every check passes.
"""
import argparse
import hashlib
import html
import json
import re
import shutil
import subprocess
import sys
import time
from html.parser import HTMLParser
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]
SITE = "site"
BASE_URL = "https://sheppe.github.io/Fettle/"
CANONICAL = BASE_URL
OG_IMAGE = BASE_URL + "assets/hero.png"
KO_FI = "https://ko-fi.com/sheppe"
REPO_URL = "https://github.com/sheppe/Fettle"
# Scope baseline for the G-group crates assertions ("no crates changes since the latest
# code pin"). Re-baselined per O-1 / phase3-fix17 (CI-WIN-1): the original website-phase
# baseline e74d2ea predated the fix17 test-only crates/app commit, so the scope diff now
# starts at the fix17 code pin (test-only; no production change). Re-baselined again per O-2 /
# phase3-fix18 (CI-BENCH-1): repair diagnostic reuse + bench diagnostics touched crates/repair and
# crates/bench (no website-visible change; site text unchanged).
SCOPE_BASE = "eeb249f"
EXPECTED_ASSETS = ["favicon-16.png", "favicon-32.png", "hero.png", "logo-lockup-dark.svg",
                   "workflow.png"]
MAX_SITE_BYTES = 1_500_000  # < 1.5 MB (brief: assert < 1.5 MB)
SITE_EXTS = {".html", ".png", ".svg"}

# External link allow-list. The brief's enumerated subpaths:
BLOB_FILES = {"docs/user-guide.md", "CHANGELOG.md", "LICENSE", "README.md", "CONTRIBUTING.md",
              "CODE_OF_CONDUCT.md", "SECURITY.md", "docs/development.md"}
# docs/development.md is not in the brief's enumeration but PLAN D-WEB-2 requires the
# development-reference link ("linking CHANGELOG/development reference") and the repo file
# exists — checked at runtime below (docs/development.md).
REPO_EXACT = {REPO_URL, REPO_URL + "/", REPO_URL + "/releases", REPO_URL + "/issues",
              REPO_URL + "/issues/new/choose"}
# System-font stacks only (local OS faces + CSS generic families); no web fonts exist since
# @font-face / external loads are banned (B.no_font_face, B.no_css_url_http, B.no_http_in_style).
ALLOWED_FAMILIES = {
    "system-ui", "-apple-system", "blinkmacsystemfont", "segoe ui", "roboto",
    "helvetica neue", "helvetica", "arial", "noto sans", "sans-serif", "ui-monospace",
    "sfmono-regular", "sf mono", "menlo", "monaco", "consolas", "liberation mono",
    "courier new", "monospace", "apple color emoji", "segoe ui emoji", "segoe ui symbol",
    "noto color emoji", "emoji", "serif",
    # common Linux/Windows/macOS system faces used as fallbacks in the stacks
    "cantarell", "ubuntu", "liberation sans", "liberation serif", "dejavu sans",
    "dejavu sans mono", "jetbrains mono", "cascadia code", "cascadia mono",
    "noto sans mono", "tahoma", "verdana", "geneva", "droid sans",
}
WEB_FONT_ONLY_BANNED = {"inter", "poppins", "montserrat", "open sans", "lato", "raleway",
                        "merriweather", "roboto slab", "source sans pro", "nunito"}

VOID = {"area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param",
        "source", "track", "wbr"}
FOCUSABLE_TAGS = {"a", "area", "button", "input", "select", "textarea", "summary"}


def sha256(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def norm_ws(s):
    return re.sub(r"\s+", " ", s).strip()


class Collector(HTMLParser):
    """Flat element list in document order (tag, attrs, inner text) + text + style blocks."""

    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.nodes = []
        self.stack = []
        self.text_parts = []
        self.style_parts = []
        self._in_style = 0
        self.hidden_focusable = []
        self.tabindex_values = []

    def _hidden(self):
        return any(n["attrs"].get("aria-hidden") == "true" for n in self.stack)

    def handle_starttag(self, tag, attrs):
        d = {k.lower(): (v if v is not None else "") for k, v in attrs}
        node = {"tag": tag, "attrs": d, "text": [], "idx": len(self.nodes)}
        self.nodes.append(node)
        if tag in VOID:
            self._after_open(node)
            return
        self.stack.append(node)
        if tag == "style":
            self._in_style += 1
        self._after_open(node)

    def _after_open(self, node):
        tag, d = node["tag"], node["attrs"]
        if "tabindex" in d:
            try:
                self.tabindex_values.append((tag, int(d["tabindex"])))
            except ValueError:
                self.tabindex_values.append((tag, None))
        focusable = (tag in FOCUSABLE_TAGS and ("href" in d or tag != "a")) or "tabindex" in d
        if tag == "a" and "href" not in d:
            focusable = "tabindex" in d
        if d.get("aria-hidden") == "true" and focusable:
            self.hidden_focusable.append((tag, d.get("class", ""), "self"))
        elif self._hidden() and focusable:
            self.hidden_focusable.append((tag, d.get("class", ""), d.get("href", "")[:60]))

    def handle_startendtag(self, tag, attrs):
        self.handle_starttag(tag, attrs)
        if tag not in VOID:
            self.handle_endtag(tag)

    def handle_endtag(self, tag):
        if tag in VOID:
            return
        for i in range(len(self.stack) - 1, -1, -1):
            if self.stack[i]["tag"] == tag:
                while len(self.stack) > i:
                    node = self.stack.pop()
                    if node["tag"] == "style" and self._in_style > 0:
                        self._in_style -= 1
                return

    def handle_data(self, data):
        if self._in_style > 0:
            self.style_parts.append(data)
            return
        if self.stack:
            for n in self.stack:
                n["text"].append(data)
            self.text_parts.append(data)


SENT_SPLIT = re.compile(r"(?<=[.!?])\s+")


def sentences(text):
    return [s.strip() for s in SENT_SPLIT.split(text) if s.strip()]


def section_slice(md, header):
    """Markdown section body for a '## Header' line (until the next level-2 heading)."""
    lines = md.splitlines()
    try:
        start = next(i for i, l in enumerate(lines) if l.strip() == header)
    except StopIteration:
        return None
    out = []
    for l in lines[start + 1:]:
        if re.match(r"^#{1,2} ", l):
            break
        out.append(l)
    return "\n".join(out)


def allowed_external(url):
    u = url.split("#", 1)[0]
    if u == KO_FI or u in REPO_EXACT:
        return True
    if u.startswith(REPO_URL + "/releases/"):
        return True
    if u.startswith(REPO_URL + "/issues/") and "/../" not in u:
        return True
    if u.startswith(REPO_URL + "/blob/main/"):
        tail = u[len(REPO_URL + "/blob/main/"):]
        return tail in BLOB_FILES
    return False


def split_srcset(v):
    out = []
    for part in v.split(","):
        part = part.strip()
        if part:
            out.append(part.split()[0])
    return out


def selftest(repo, workdir):
    """Negative self-test: mutate copies of the real files and assert the checker flips the
    expected check from PASS to FAIL (a passing suite is evidence only if the cases would
    fail on the defect). Group G (git/check_docs/SPDX) is expected to fail in the mutants
    because the mutant is not a git repo — only the mutated check ids are asserted."""
    work = Path(workdir)
    work.mkdir(parents=True, exist_ok=True)
    m = work / "mutant"
    for rel in ("site", ".github", "docs/website"):
        shutil.copytree(repo / rel, m / rel, dirs_exist_ok=True)
    (m / "docs").mkdir(exist_ok=True)
    shutil.copy2(repo / "docs/development.md", m / "docs/development.md")
    for f in ("README.md", "CHANGELOG.md"):
        shutil.copy2(repo / f, m / f)
    orig_html = (repo / "site/index.html").read_text()
    orig_readme = (repo / "README.md").read_text()
    orig_wf = (repo / ".github/workflows/pages.yml").read_text()

    def run_case(name, expect_fail, mutate):
        # reset files
        (m / "site/index.html").write_text(orig_html)
        (m / "README.md").write_text(orig_readme)
        (m / ".github/workflows/pages.yml").write_text(orig_wf)
        for f in EXPECTED_ASSETS:
            src = repo / "site/assets" / f
            if src.is_file():
                shutil.copy2(src, m / "site/assets" / f)
        mutate(m)
        out = work / f"{name}.json"
        subprocess.run([sys.executable, str(Path(__file__)), "--repo", str(m), "--json", str(out),
                        "--quiet"], capture_output=True, text=True)
        res = json.loads(out.read_text())
        failed = set(res["failed"])
        non_g = {f for f in failed if not f.startswith("G.")}
        if expect_fail is None:  # clean control: no A-F failures allowed
            ok = not non_g
            detail = f"non-G failures={sorted(non_g)}"
        else:
            ok = expect_fail in failed
            detail = f"expected {expect_fail} in failed; A-F failed={sorted(non_g)}"
        print(f"{'PASS' if ok else 'FAIL'} selftest.{name} — {detail}")
        return ok

    cases = []
    cases.append(("clean_control", None, lambda mm: None))
    cases.append(("script_tag", "B.no_script",
                  lambda mm: (m / "site/index.html").write_text(orig_html.replace("</body>", "<script>alert(1)</script></body>"))))
    cases.append(("external_img", "B.img_all_local",
                  lambda mm: (m / "site/index.html").write_text(orig_html.replace('src="assets/hero.png"', 'src="https://example.com/hero.png"', 1))))
    cases.append(("empty_alt", "C.img_alt_nonempty",
                  lambda mm: (m / "site/index.html").write_text(orig_html.replace('alt="Fettle">', 'alt="">', 1))))
    cases.append(("dup_id", "C.ids_unique",
                  lambda mm: (m / "site/index.html").write_text(orig_html.replace('id="features"', 'id="main"', 1))))
    cases.append(("bad_external_link", "E.external_allowlist",
                  lambda mm: (m / "site/index.html").write_text(orig_html.replace("</body>", '<a href="https://evil.example/">x</a></body>'))))
    cases.append(("missing_asset", "A.local_refs_resolve",
                  lambda mm: (m / "site/assets/hero.png").unlink()))
    cases.append(("og_image_wrong", "C.og_image_absolute",
                  lambda mm: (m / "site/index.html").write_text(orig_html.replace('content="https://sheppe.github.io/Fettle/assets/hero.png">', 'content="https://sheppe.github.io/Fettle/assets/hero2.png">', 1))))
    cases.append(("readme_fact_missing", "F.readme_recent_updates_facts",
                  lambda mm: (m / "README.md").write_text(orig_readme.replace("2,000,000", "many"))))
    cases.append(("wf_enablement_string", "F.wf_configure_pages_enablement",
                  lambda mm: (m / ".github/workflows/pages.yml").write_text(orig_wf.replace("enablement: true", 'enablement: "true"'))))
    results = [run_case(n, e, f) for n, e, f in cases]
    ok = all(results)
    print(f"WEBSITE_CHECK SELFTEST {'OK' if ok else 'FAILED'} — {sum(results)}/{len(results)} cases")
    return 0 if ok else 1


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--repo", default=str(ROOT))
    ap.add_argument("--json", default=None)
    ap.add_argument("--quiet", action="store_true")
    ap.add_argument("--selftest", action="store_true",
                    help="mutate scratch copies of the real files and assert the expected checks fail")
    ap.add_argument("--selftest-dir", default=str(Path.home() / ".hermes/cache/scratch/fettle-website/tester/selftest"))
    args = ap.parse_args()
    if args.selftest:
        return selftest(Path(args.repo).resolve(), args.selftest_dir)
    root = Path(args.repo).resolve()
    site = root / SITE
    index = site / "index.html"
    out_json = Path(args.json) if args.json else root / "tools" / "verify" / "results" / "website" / "r2" / "website_check.json"
    out_json.parent.mkdir(parents=True, exist_ok=True)

    checks = []  # (id, ok, detail)

    def add(cid, ok, detail=""):
        checks.append({"id": cid, "ok": bool(ok), "detail": str(detail)[:600]})
        if not args.quiet:
            print(f"{'PASS' if ok else 'FAIL'} {cid}" + (f" — {detail}" if detail else ""), flush=True)
        return bool(ok)

    head = subprocess.run(["git", "-C", str(root), "rev-parse", "--short", "HEAD"],
                          capture_output=True, text=True).stdout.strip()
    h = index.read_text(encoding="utf-8")
    parser = Collector()
    parser.feed(h)
    parser.close()
    text = norm_ws(" ".join(parser.text_parts))
    text_l = text.lower()
    style = "\n".join(parser.style_parts)
    nodes = parser.nodes
    ids = re.findall(r'\bid="([^"]+)"', h)
    id_set = set(ids)

    # ---------------- A. files & references ----------------
    add("A.site_index_exists", index.is_file(),
        f"site/index.html {index.stat().st_size if index.is_file() else 0} B sha256 {sha256(index)[:16] if index.is_file() else '-'}…")
    assets = sorted((site / "assets").glob("*")) if (site / "assets").is_dir() else []
    asset_names = [a.name for a in assets]
    add("A.assets_expected_5", asset_names == EXPECTED_ASSETS, f"{asset_names}")
    all_site_files = sorted(p for p in site.rglob("*") if p.is_file())
    site_total = sum(p.stat().st_size for p in all_site_files)
    add("A.site_files_only_expected",
        {str(p.relative_to(site)) for p in all_site_files} ==
        {"index.html"} | {f"assets/{n}" for n in EXPECTED_ASSETS},
        f"{[str(p.relative_to(site)) for p in all_site_files]}")

    local_refs, external_refs, internal_refs, bad_refs, css_urls = [], [], [], [], []
    for n in nodes:
        d, tag = n["attrs"], n["tag"]
        for attr in ("src", "href", "poster"):
            v = d.get(attr)
            if v is None:
                continue
            v = v.strip()
            if tag == "a" and attr == "href":
                if v.startswith("#"):
                    internal_refs.append((tag, v))
                elif v.startswith("http"):
                    external_refs.append(v)
                elif v.startswith(("mailto:", "tel:", "javascript:")):
                    bad_refs.append((tag, attr, v[:60]))
                else:
                    local_refs.append((tag, attr, v))
            elif v.startswith("#"):
                internal_refs.append((tag, v))
            elif v.startswith("http"):
                if not (tag == "link" and d.get("rel") == "canonical" and v == CANONICAL):
                    external_refs.append(v)  # non-<a> external ref = fail
                    bad_refs.append((tag, attr, v[:80]))
            elif v.startswith("data:"):
                pass
            else:
                local_refs.append((tag, attr, v))
        if "srcset" in d:
            for v in split_srcset(d["srcset"]):
                if v.startswith("http"):
                    bad_refs.append((tag, "srcset", v[:80]))
                else:
                    local_refs.append((tag, "srcset", v))
    for m in re.finditer(r"url\(\s*(['\"]?)(.*?)\1\s*\)", style):
        u = m.group(2).strip()
        css_urls.append(u)
        if u.startswith("http") or u.startswith("//"):
            bad_refs.append(("css", "url", u[:80]))
        elif not u.startswith("data:"):
            local_refs.append(("css", "url", u))
    resolved = []
    for tag, attr, v in local_refs:
        clean = v.split("#", 1)[0].split("?", 1)[0]
        if clean.startswith("/") or ".." in Path(clean).parts or clean == "":
            bad_refs.append((tag, attr, f"escapes site/: {v[:80]}"))
            continue
        target = (site / clean).resolve()
        ok = target.is_file() and site.resolve() in target.parents
        resolved.append((v, ok))
        if not ok:
            bad_refs.append((tag, attr, f"missing {v[:80]}"))
    add("A.local_refs_resolve",
        not bad_refs and all(ok for _, ok in resolved) and len(resolved) > 0,
        f"{len(resolved)} local refs resolve: {sorted(set(v for v, _ in resolved))}; bad={bad_refs}")
    add("A.no_refs_escape_site",
        not any("escapes" in b[2] for b in bad_refs),
        f"escaping={[b for b in bad_refs if 'escapes' in b[2]]}")
    add("A.internal_anchors_resolve",
        all(v[1:] in id_set for _, v in internal_refs) and len(internal_refs) > 0,
        f"{len(internal_refs)} #anchors; missing={sorted(set(v for _, v in internal_refs if v[1:] not in id_set))}")
    add("A.css_urls_all_local", all(u.startswith(("data:",)) or not u.startswith(("http", "//")) for u in css_urls),
        f"css url() count={len(css_urls)} values={css_urls[:5]}")

    # ---------------- B. self-containment ----------------
    add("B.no_script", len(re.findall(r"<script\b", h, re.I)) == 0, f"script tags={len(re.findall(r'<script\\b', h, re.I))}")
    emb = re.findall(r"<(iframe|object|embed)\b", h, re.I)
    add("B.no_iframe_object_embed", not emb, f"{emb}")
    link_rels = [(n["attrs"].get("rel", ""), n["attrs"].get("href", "")) for n in nodes if n["tag"] == "link"]
    add("B.no_stylesheet_link", not any("stylesheet" in r.lower() for r, _ in link_rels), f"link rels={[r for r, _ in link_rels]}")
    add("B.no_at_import", "@import" not in style and "@import" not in h, "")
    add("B.no_font_face", "@font-face" not in style and "@font-face" not in h, "")
    add("B.no_css_url_http", not re.search(r"url\(\s*['\"]?\s*(?:https?:)?//", h, re.I), "")
    add("B.no_attr_src_http", not re.search(r"\bsrc\s*=\s*['\"]\s*(?:https?:)?//", h, re.I), "")
    add("B.no_http_in_style", "http" not in style.lower(), f"http in style={style.lower().count('http')}")
    imgs = [n for n in nodes if n["tag"] == "img"]
    add("B.img_all_local", all(not (n["attrs"].get("src", "").startswith("http")) for n in imgs) and len(imgs) > 0,
        f"{len(imgs)} imgs: {[n['attrs'].get('src') for n in imgs]}")
    defs = dict((m.group(1), m.group(2).strip()) for m in re.finditer(r"--font-(sans|mono)\s*:\s*([^;]+);", style))
    used = set()
    fam_tokens = []
    for m in re.finditer(r"font-family\s*:\s*([^;}]+)", style):
        val = m.group(1).strip()
        v = re.match(r"var\(--font-(sans|mono)\)", val)
        if v:
            val = defs.get(v.group(1), "")
        if val.strip().lower() == "inherit":
            continue  # CSS-wide keyword, not a family
        for fam in val.split(","):
            fam = fam.strip().strip("'\"").lower()
            if fam:
                used.add(fam)
                fam_tokens.append(fam)
    bad_fams = sorted(f for f in used if f not in ALLOWED_FAMILIES)
    banned_web = sorted(f for f in used if f in WEB_FONT_ONLY_BANNED)
    sans, mono = defs.get("sans", ""), defs.get("mono", "")
    stack_ok = (sans.strip().endswith("sans-serif") and "system-ui" in sans
                and mono.strip().endswith("monospace") and "ui-monospace" in mono)
    add("B.fonts_system_stacks_only",
        bool(defs) and not bad_fams and not banned_web and stack_ok
        and all(f in ALLOWED_FAMILIES for f in fam_tokens),
        f"--font-sans={sans!r}; --font-mono={mono!r}; bad={bad_fams} web_fonts={banned_web}")
    ext_links = sorted(set(external_refs))
    add("B.external_links_navigation_only", len(external_refs) > 0,
        f"external <a> links={len(external_refs)} (unique {len(ext_links)}); no external resource tags")

    # ---------------- C. structure & a11y ----------------
    add("C.doctype", h.lstrip().lower().startswith("<!doctype html>"), h[:15])
    html_tag = next((n for n in nodes if n["tag"] == "html"), None)
    add("C.html_lang_en", bool(html_tag) and html_tag["attrs"].get("lang") == "en",
        f"lang={html_tag['attrs'].get('lang') if html_tag else None}")
    metas = [n["attrs"] for n in nodes if n["tag"] == "meta"]
    add("C.charset_utf8", any(m.get("charset", "").lower() == "utf-8" for m in metas),
        f"{[m.get('charset') for m in metas if m.get('charset')]}")
    add("C.viewport", any(m.get("name") == "viewport" and "width=device-width" in m.get("content", "") for m in metas),
        f"{[m.get('content') for m in metas if m.get('name') == 'viewport']}")
    title_m = re.search(r"<title>(.*?)</title>", h, re.S | re.I)
    title = title_m.group(1).strip() if title_m else ""
    add("C.title_contains_fettle", "Fettle" in title, repr(title))
    md = next((m.get("content", "") for m in metas if m.get("name") == "description"), "")
    add("C.meta_description", len(md.strip()) > 20, repr(md[:90]))
    canon = [v for r, v in link_rels if r == "canonical"]
    add("C.canonical", canon == [CANONICAL], f"{canon}")

    def prop(name):
        return [m.get("content", "") for m in metas if m.get("property") == name]
    add("C.og_basic",
        prop("og:type") == ["website"] and prop("og:title") and prop("og:description")
        and prop("og:url") == [CANONICAL],
        f"og:type={prop('og:type')} og:url={prop('og:url')} title_nonempty={bool(prop('og:title'))}")
    add("C.og_image_absolute", prop("og:image") == [OG_IMAGE], f"{prop('og:image')}")
    tw_card = [m.get("content", "") for m in metas if m.get("name") == "twitter:card"]
    tw_img = [m.get("content", "") for m in metas if m.get("name") == "twitter:image"]
    add("C.twitter_card", bool(tw_card) and bool(tw_card[0].strip()), f"twitter:card={tw_card} twitter:image={tw_img}")
    icon_links = [(r, v) for r, v in link_rels if "icon" in r.lower()]
    icon_ok = len(icon_links) >= 2 and all(
        not v.startswith("http") and (site / v.split("?")[0]).is_file() for _, v in icon_links)
    add("C.favicons_local_exist", icon_ok, f"{icon_links}")

    headings = [(int(m.group(1)), norm_ws(html.unescape(re.sub(r"<[^>]+>", " ", m.group(2))))[:60])
                for m in re.finditer(r"<h([1-6])[^>]*>(.*?)</h\1>", h, re.S | re.I)]
    seq = [lvl for lvl, _ in headings]
    add("C.exactly_one_h1", seq.count(1) == 1 and seq[:1] == [1], f"h1 count={seq.count(1)} first={seq[:1]}")
    skips = [(seq[i - 1], seq[i]) for i in range(1, len(seq)) if seq[i] - seq[i - 1] > 1]
    add("C.heading_order_no_skips", not skips and len(seq) > 10, f"{len(seq)} headings, skips={skips}")
    dups = sorted({i for i in ids if ids.count(i) > 1})
    add("C.ids_unique", not dups and len(ids) > 20, f"{len(ids)} ids, dups={dups}")

    focus_seq = []
    for n in nodes:
        t, d = n["tag"], n["attrs"]
        if t in ("a", "area") and "href" in d:
            focus_seq.append(n)
        elif t in ("button", "select", "textarea", "summary"):
            focus_seq.append(n)
        elif t == "input" and d.get("type", "text").lower() != "hidden":
            focus_seq.append(n)
        elif "tabindex" in d and d.get("tabindex", "").lstrip("-").isdigit() and int(d["tabindex"]) >= 0:
            focus_seq.append(n)
    skip = focus_seq[0] if focus_seq else None
    add("C.skip_link_first_focusable",
        bool(skip) and skip["tag"] == "a" and "skip-link" in skip["attrs"].get("class", "")
        and skip["attrs"].get("href") == "#main" and bool(norm_ws("".join(skip["text"])))
        and "main" in id_set,
        f"first focusable={skip['tag'] if skip else None} class={skip['attrs'].get('class') if skip else None} "
        f"href={skip['attrs'].get('href') if skip else None} text={norm_ws(''.join(skip['text']))[:40] if skip else None!r}")
    mains = [n for n in nodes if n["tag"] == "main"]
    add("C.landmarks",
        len(mains) == 1 and mains[0]["attrs"].get("id") == "main"
        and any(n["tag"] == "header" for n in nodes) and any(n["tag"] == "footer" for n in nodes),
        f"main={len(mains)} id={mains[0]['attrs'].get('id') if mains else None} "
        f"header={sum(1 for n in nodes if n['tag'] == 'header')} footer={sum(1 for n in nodes if n['tag'] == 'footer')}")
    labelled = [n for n in nodes if n["tag"] == "section" and n["attrs"].get("aria-labelledby")]
    missing_lbl = [(n["attrs"]["aria-labelledby"]) for n in labelled if n["attrs"]["aria-labelledby"] not in id_set]
    add("C.section_aria_labelledby_resolve", len(labelled) >= 5 and not missing_lbl,
        f"{len(labelled)} sections; missing={missing_lbl}")
    no_alt = [n["attrs"].get("src") for n in imgs if not n["attrs"].get("alt", "").strip()]
    add("C.img_alt_nonempty", len(imgs) > 0 and not no_alt, f"imgs={len(imgs)} missing_alt={no_alt}")
    kofi_anchors = [n for n in nodes if n["tag"] == "a" and n["attrs"].get("href") == KO_FI]
    bad_named = [n["idx"] for n in kofi_anchors
                 if not (n["attrs"].get("aria-label", "").strip() or norm_ws("".join(n["text"])))]
    add("C.kofi_links_named", len(kofi_anchors) >= 2 and not bad_named,
        f"{len(kofi_anchors)} ko-fi anchors; unnamed={bad_named}")
    add("C.aria_hidden_not_focusable", not parser.hidden_focusable,
        f"violations={parser.hidden_focusable[:5]}")
    bad_ti = [(t, v) for t, v in parser.tabindex_values if v is None or v > 0]
    add("C.no_positive_tabindex", not bad_ti,
        f"tabindex values={sorted(set(v for _, v in parser.tabindex_values))} bad={bad_ti}")
    add("C.prefers_reduced_motion", "prefers-reduced-motion" in style and "@media" in style,
        f"count={style.count('prefers-reduced-motion')}")
    add("C.focus_visible", ":focus-visible" in style and "outline" in style,
        f":focus-visible count={style.count(':focus-visible')}")

    # ---------------- D. copy / fact assertions (D-WEB-2) ----------------
    required = [
        ("D.copy_tagline", "Repair. Reshape. Print." in text),
        ("D.copy_status", "0.2.0 preview" in text),
        ("D.copy_mit", "MIT" in text),
        ("D.copy_no_telemetry",
         "No telemetry" in text or "no telemetry" in text_l),
        ("D.copy_ship_24858", "24,858" in text),
        ("D.copy_ship_zero_pairs", "0 intersecting pairs" in text or "0 self-intersections" in text),
        ("D.copy_dense_1029", "1,029" in text and "Partially repaired" in text),
        ("D.copy_ship_result", "Repaired — 2 found, 2 fixed, 0 remaining" in text),
        ("D.copy_never_called_clean", "never called clean" in text_l or "never calls the mesh clean" in text_l),
        ("D.copy_seam_zone", "remesh_seam_zones" in text and "seam-zone" in text_l),
        ("D.copy_make_build", "make build" in text),
        ("D.copy_cargo_build", "cargo build --release --workspace" in text),
    ]
    for cid, ok in required:
        add(cid, ok)
    updates = next((n for n in nodes if n["attrs"].get("id") == "updates"), None)
    upd_txt = norm_ws("".join(updates["text"])) if updates else ""
    up_facts = ["2,000,000", "seam", "24,858", "1,029", "blocking", "selection summary",
                "lithophane", "self-intersection"]
    missing_up = [k for k in up_facts if k.lower() not in upd_txt.lower()]
    add("D.copy_recent_updates_section",
        updates is not None and not missing_up and len(upd_txt) > 200,
        f"#updates len={len(upd_txt)} missing={missing_up}")
    link_hrefs = [n["attrs"].get("href", "") for n in nodes if n["tag"] == "a"]
    add("D.link_kofi_ge2", link_hrefs.count(KO_FI) >= 2, f"ko-fi anchors={link_hrefs.count(KO_FI)}")
    need_links = {
        "repo": REPO_URL in link_hrefs,
        "releases": any(v.startswith(REPO_URL + "/releases") for v in link_hrefs),
        "issues": any(v.startswith(REPO_URL + "/issues") for v in link_hrefs),
        "user_guide": REPO_URL + "/blob/main/docs/user-guide.md" in link_hrefs,
        "changelog": REPO_URL + "/blob/main/CHANGELOG.md" in link_hrefs,
        "license": REPO_URL + "/blob/main/LICENSE" in link_hrefs,
    }
    add("D.link_core_targets", all(need_links.values()), f"{need_links}")

    # negative assertions
    # (site copy uses generic model descriptions: no specific model/file names)
    part_sents = [s for s in sentences(text)
                  if "1,029" in s or "1.6m" in s.lower() or "1,600,010" in s]
    part_bad = [s[:140] for s in part_sents
                if re.search(r"(?<!Partially )\brepaired\b", s) and "Partially repaired" not in s
                and not re.search(r"never (?:called|calls)", s, re.I)]
    named = re.findall(r"(?i)owlbear|ship model|DnD_-_Ship|Owlbear_Cub|dragon_head|dragon head|dragon_repaired", text)
    add("D.neg_partial_not_claimed_repaired",
        len(part_sents) >= 1 and not part_bad and "Partially repaired" in text,
        f"{len(part_sents)} partial/dense sentences; bad={part_bad}")
    add("D.neg_no_specific_model_names",
        not named,
        f"named={named[:8]}")
    ci_bad = re.findall(r"(?i)\bci\b[^.]{0,30}\b(?:green|passing|passes|succeeds|clean)\b", text)
    badge_bad = [k for k in ("shields.io", "badgen", "badge.fury", "travis-ci", "/badge.svg",
                             "workflows/pages.yml/badge", "ci passing", "ci green",
                             "build passing", "builds passing")
                 if k in h.lower()]
    add("D.neg_no_ci_green_claim", not ci_bad and not badge_bad,
        f"ci_claims={ci_bad} badge_urls={badge_bad} (CI mentions in text are only 'release CI' build provenance)")
    tel_sents = [s for s in sentences(text) if "telemetry" in s.lower()]
    tel_bad = [s[:140] for s in tel_sents
               if not re.search(r"(?i)\b(no|not|never|without|nor)\b", s)]
    add("D.neg_no_telemetry_contradiction",
        len(tel_sents) >= 1 and not tel_bad, f"{len(tel_sents)} telemetry sentences; bad={tel_bad}")
    ph = []
    for pat in (r"(?i)lorem", r"(?i)\bTODO\b", r"(?i)\bTBD\b", r"(?i)\bxxx\b"):
        if re.search(pat, text) or re.search(pat, h):
            ph.append(pat)
    add("D.neg_no_placeholders", not ph, f"{ph}")

    # ---------------- E. external link allow-list ----------------
    disallowed = sorted(set(v for v in external_refs if not allowed_external(v)))
    add("E.external_allowlist", not disallowed,
        f"{len(external_refs)} external anchors, {len(set(external_refs))} unique; disallowed={disallowed}")
    add("E.allowlist_dev_doc_exists", (root / "docs/development.md").is_file(),
        "docs/development.md (PLAN D-WEB-2 development-reference link) exists in repo")
    blanks = [n for n in nodes if n["tag"] == "a" and n["attrs"].get("target") == "_blank"]
    bad_rel = [n["attrs"].get("href") for n in blanks
               if not re.search(r"noopener|noreferrer", n["attrs"].get("rel", ""))]
    add("E.blank_targets_have_noopener", not bad_rel,
        f"target=_blank anchors={len(blanks)}; missing rel={bad_rel}")

    # ---------------- F. README / CHANGELOG / FUNDING / workflow ----------------
    readme = (root / "README.md").read_text(encoding="utf-8")
    rl = readme.splitlines()
    top = "\n".join(rl[:40])
    add("F.readme_homepage_top", "**Homepage:** https://sheppe.github.io/Fettle/" in top,
        f"line={next((i + 1 for i, l in enumerate(rl) if '**Homepage:**' in l), None)}")
    add("F.readme_support_top", "**Support:** https://ko-fi.com/sheppe" in top,
        f"line={next((i + 1 for i, l in enumerate(rl) if '**Support:**' in l), None)}")
    ru = section_slice(readme, "## Recent updates")
    ru_tokens = ["seam-zone", "24,858", "0 intersecting pairs", "1,029", "blocking",
                 "Partially repaired", "Never called clean", "2,000,000", "selection summary",
                 "issue remaining"]
    missing_ru = [] if ru is None else [t for t in ru_tokens if t.lower() not in ru.lower()]
    add("F.readme_recent_updates_facts", ru is not None and not missing_ru,
        f"missing={missing_ru}")
    doc = section_slice(readme, "## Documentation")
    add("F.readme_website_in_documentation",
        doc is not None and "https://sheppe.github.io/Fettle/" in doc, "")
    i_sup = readme.find("\n## Support")
    i_lic = readme.find("\n## License")
    add("F.readme_support_before_license", 0 <= i_sup < i_lic,
        f"support@{i_sup} license@{i_lic}")
    add("F.readme_stale_limits_gone",
        "dialog bodies not scrollable" not in readme and "dialog bodies are not scrollable" not in readme
        and "not scrollable" not in readme,
        f"count 'not scrollable'={readme.count('not scrollable')}")
    changelog = (root / "CHANGELOG.md").read_text(encoding="utf-8")
    web_bullets = [l for l in changelog.splitlines() if "website" in l.lower() and l.lstrip().startswith("-")]
    web_ok = any("site/" in l and "pages.yml" in l for l in web_bullets)
    add("F.changelog_website_bullet", web_ok, f"{len(web_bullets)} website bullets")

    funding = yaml.safe_load((root / ".github/FUNDING.yml").read_text()) or {}
    add("F.funding_yml", funding == {"ko_fi": "sheppe"}, f"{funding}")

    wf = yaml.safe_load((root / ".github/workflows/pages.yml").read_text()) or {}
    on = wf.get("on", wf.get(True)) or {}
    push = on.get("push") or {}
    branches = push.get("branches") or []
    paths = push.get("paths") or []
    add("F.wf_triggers",
        isinstance(on, dict) and "main" in branches and "site/**" in paths
        and ".github/workflows/pages.yml" in paths and "workflow_dispatch" in on,
        f"branches={branches} paths={paths} dispatch={'workflow_dispatch' in on}")
    perms = wf.get("permissions") or {}
    add("F.wf_permissions",
        perms.get("contents") == "read" and perms.get("pages") == "write"
        and perms.get("id-token") == "write", f"{perms}")
    add("F.wf_concurrency", (wf.get("concurrency") or {}).get("group") == "pages",
        f"{wf.get('concurrency')}")
    job = (wf.get("jobs") or {}).get("deploy") or {}
    env = job.get("environment")
    env_name = env.get("name") if isinstance(env, dict) else env
    add("F.wf_job", job.get("runs-on") == "ubuntu-latest" and env_name == "github-pages",
        f"runs-on={job.get('runs-on')} environment={env_name!r}")
    steps = job.get("steps") or []
    step_uses = [s.get("uses", "") for s in steps]

    def sidx(prefix):
        return next((i for i, u in enumerate(step_uses) if u.startswith(prefix)), -1)
    i_chk, i_cfg, i_up, i_dep = (sidx("actions/checkout@"), sidx("actions/configure-pages@"),
                                sidx("actions/upload-pages-artifact@"), sidx("actions/deploy-pages@"))
    cfg_with = (steps[i_cfg].get("with") or {}) if i_cfg >= 0 else {}
    up_with = (steps[i_up].get("with") or {}) if i_up >= 0 else {}
    dep_id = steps[i_dep].get("id") if i_dep >= 0 else None
    add("F.wf_steps_order",
        len(steps) == 4 and 0 <= i_chk < i_cfg < i_up < i_dep,
        f"steps={step_uses} order=({i_chk},{i_cfg},{i_up},{i_dep})")
    add("F.wf_configure_pages_enablement",
        cfg_with.get("enablement") is True,
        f"enablement={cfg_with.get('enablement')!r} (type {type(cfg_with.get('enablement')).__name__})")
    add("F.wf_upload_path_site", up_with.get("path") == "site", f"path={up_with.get('path')!r}")
    add("F.wf_deploy_id", dep_id == "deployment", f"id={dep_id!r}")

    # ---------------- G. hygiene / scope ----------------
    d = subprocess.run(["git", "-C", str(root), "diff", f"{SCOPE_BASE}..HEAD", "--stat", "--", "crates"],
                       capture_output=True, text=True)
    add("G.no_crates_change", d.stdout.strip() == "", f"diff crates: {d.stdout.strip()[:200]!r}")
    st = subprocess.run(["git", "-C", str(root), "status", "--porcelain", "--", "crates"],
                        capture_output=True, text=True)
    add("G.crates_tree_clean", st.stdout.strip() == "", f"{st.stdout.strip()[:120]!r}")
    cd = subprocess.run([sys.executable, str(root / "tools/verify/phase4/check_docs.py")],
                        capture_output=True, text=True, cwd=str(root))
    add("G.check_docs_27", cd.returncode == 0 and "27/27" in cd.stdout,
        (cd.stdout.strip().splitlines() or [""])[-1][:120])
    sp = subprocess.run([sys.executable, str(root / "scripts/check-license-headers.py")],
                        capture_output=True, text=True, cwd=str(root))
    add("G.spdx_111", sp.returncode == 0 and "111/111" in sp.stdout and "0 missing" in sp.stdout,
        (sp.stdout.strip().splitlines() or [""])[-1][:120])
    bad_ext = [str(p.relative_to(site)) for p in all_site_files if p.suffix.lower() not in SITE_EXTS]
    add("G.site_types_and_size", not bad_ext and site_total < MAX_SITE_BYTES,
        f"total={site_total} B (< {MAX_SITE_BYTES}); files={len(all_site_files)}; bad_ext={bad_ext}")
    dw = root / "docs/website"
    need_dw = ["PLAN.md", "TEAM_LOG.md", "UX_REVIEW.md", "briefs/r1-ux.md", "briefs/r1-engineer.md",
               "briefs/r1-writer.md", "briefs/r2-tester.md"]
    missing_dw = [p for p in need_dw if not (dw / p).is_file()]
    shots = sorted((dw / "shots").glob("*.png")) if (dw / "shots").is_dir() else []
    add("G.docs_website_files", not missing_dw and len(shots) >= 3,
        f"missing={missing_dw} shots={len(shots)}")

    # ---------------- summary ----------------
    failed = [c for c in checks if not c["ok"]]
    summary = {
        "schema": "fettle.verify.website_check/1",
        "generated": time.strftime("%Y-%m-%dT%H:%M:%S%z"),
        "repo": str(root), "head": head,
        "results": {
            "site_index": {"path": "site/index.html", "bytes": index.stat().st_size,
                           "sha256": hashlib.sha256(index.read_bytes()).hexdigest()},
            "assets": [{"name": a.name, "bytes": a.stat().st_size, "sha256": sha256(a)} for a in assets],
            "site_total_bytes": site_total,
            "external_anchor_count": len(external_refs),
            "internal_anchor_count": len(internal_refs),
            "local_refs": len(local_refs),
            "img_count": len(imgs),
            "heading_count": len(seq), "heading_levels": seq,
            "ids": len(ids),
            "external_unique_urls": ext_links,
            "allowed_extra_blob": "docs/development.md",
        },
        "checks": checks,
        "counts": {"total": len(checks), "passed": len(checks) - len(failed), "failed": len(failed)},
        "failed": [c["id"] for c in failed],
        "verdict": "PASS" if not failed else "FAIL",
    }
    out_json.write_text(json.dumps(summary, indent=1) + "\n")
    print(f"WEBSITE_CHECK {summary['verdict']} — {summary['counts']['passed']}/{summary['counts']['total']} "
          f"checks passed; json={out_json}", flush=True)
    return 0 if not failed else 1


if __name__ == "__main__":
    sys.exit(main())
