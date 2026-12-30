# Project website (WEB) — independent verification (WEB-T4, R2)

**Status: PASS — 85/85 checks, 0 open P0/P1/P2.** Independent static verification of the
project homepage phase per PLAN `docs/website/PLAN.md` (D-WEB-1…7) and the R2 tester brief
(`docs/website/briefs/r2-tester.md`). Checker: `tools/verify/website_check.py`
(stdlib Python + PyYAML, read-only; `--json` summary, `--selftest` mutation self-test,
exit non-zero on any failure). Evidence:
`tools/verify/results/website/r2/website_check.json` + `website_check.log`.

- **Pin:** repo `main` HEAD `8345469` (docs R1 collected + tester brief); website phase
  commits — scope `8b24767`, engineer `b42f816` (`.github/workflows/pages.yml`,
  `.github/FUNDING.yml`), site `936bbf7` (`site/index.html` + `site/assets/` 5 files), writer
  `519ed7a` (README, CHANGELOG), UX review `3188875`. Scope baseline `e74d2ea`.
- **Commands:**
  - `python3 tools/verify/website_check.py` → `WEBSITE_CHECK PASS — 85/85 checks passed`
    (exit 0; JSON `tools/verify/results/website/r2/website_check.json`, log `.log`)
  - `python3 tools/verify/website_check.py --selftest` → `WEBSITE_CHECK SELFTEST OK — 10/10 cases`
    (mutates scratch copies in `~/.hermes/cache/scratch/fettle-website/tester/selftest/`)
- **Not claimed here:** responsive DOM sweep, contrast, screenshots/vision review and the
  real-pointer checks are UX's (`docs/website/UX_REVIEW.md`); live-URL verification
  (Pages workflow run, 200, byte-identical `site/index.html`, live DOM) happens **after the
  push** by the coordinator (WEB-T5 / D-WEB-7) — not asserted in this report.

## 1. Files and references (group A — 7 checks)

| item | measured |
|---|---|
| `site/index.html` | 58,078 B, sha256 `ecb20a303cad1b82838b74f066a0c49695baf57cd6170cd88dc58e2ec2a6e5eb` |
| `site/assets/favicon-16.png` | 575 B |
| `site/assets/favicon-32.png` | 1,123 B |
| `site/assets/hero.png` | 263,919 B |
| `site/assets/logo-lockup-dark.svg` | 2,126 B |
| `site/assets/workflow.png` | 247,722 B |
| `site/` total | **573,543 B** (< 1.5 MB; 6 files: 1 html + 5 assets only) |
| local refs | 6 (4 `<img src>` + 2 favicon `<link href>`), all resolve under `site/` |
| CSS `url()` | 0 declared (inline CSS uses none) |
| refs escaping `site/` (`../` or `/…`) | 0 |
| internal `#anchors` | 26 (8 `<a href="#…">` + 18 SVG `<use href="#i-…">`), all resolve to ids |

## 2. Self-containment (group B — 11 checks)

- `<script>`: **0**; `<iframe>`/`<object>`/`<embed>`: **0**; `<link rel="stylesheet">`: **0**
  (only `canonical` + 2 icon links); `@import`: 0; `@font-face`: 0; `url(http…`: 0;
  `src="http…`/`srcset` http: 0; `http` inside `<style>`: 0.
- `<img>`: 4, all local (`logo-lockup-dark.svg` ×2, `hero.png`, `workflow.png`).
- Fonts: system stacks only — `--font-sans: system-ui, -apple-system, "Segoe UI", Roboto,
  "Noto Sans", Cantarell, Ubuntu, "Liberation Sans", "Helvetica Neue", Arial, sans-serif`;
  `--font-mono: ui-monospace, "JetBrains Mono", "Cascadia Code", "SF Mono", Menlo, Consolas,
  "Liberation Mono", "DejaVu Sans Mono", monospace`; every `font-family` is
  `var(--font-sans|mono)` or `inherit`; every family is an OS-local face or a CSS generic.
- External *links* (navigation `<a>` only): **24 anchors, 8 unique URLs** — see §5.

## 3. Structure and accessibility (group C — 23 checks)

- `<!DOCTYPE html>`; `<html lang="en">`; `<meta charset="utf-8">`; viewport
  `width=device-width, initial-scale=1`; `<title>` `Fettle — Repair. Reshape. Print.`;
  meta description non-empty; canonical `https://sheppe.github.io/Fettle/`.
- Open Graph: `og:type website`, non-empty `og:title`/`og:description`, `og:url` == canonical,
  `og:image` == `https://sheppe.github.io/Fettle/assets/hero.png` (absolute); twitter:card
  `summary_large_image` (+ twitter:image absolute).
- Favicons: 2 icon links, local, files exist.
- Headings: 32 total (h1 ×1, h2 ×6, h3 ×22, h4 ×3), sequence starts h1, **no skipped levels**.
- Ids: 35, all unique. Landmarks: one `<main id="main">`, `<header>`, `<footer>`.
- Skip link is the **first focusable element** (`a.skip-link href="#main"` "Skip to content",
  target exists).
- 7 `section[aria-labelledby]` sections, all targets exist (hero/features/repair/updates/
  install/faq/support-title).
- 4 `<img>` all have non-empty `alt`; 3 Ko-fi anchors have accessible names (2 `aria-label`
  "Support on Ko-fi" + footer text link "Ko-fi").
- `aria-hidden="true"` elements: 22, **0 focusable** inside/on them; tabindex values only `0`
  (3 `tabindex="0"` on scrollable code blocks), **none > 0**.
- `@media (prefers-reduced-motion: reduce)` block present (transitions/animations 0.01 ms,
  scroll-behavior auto); `:focus-visible` styling present (4 rules, outline + offset).

## 4. Copy / fact assertions (group D — 19 checks, D-WEB-2)

Present (visible text): `Repair. Reshape. Print.`; `0.2.0 preview`; `MIT`; no-telemetry
statement (`No telemetry`, "no accounts, no cloud, no telemetry, and no network code in the
app"); `24,858`; `0 intersecting pairs`; owlbear `1,029` + `Partially repaired`;
`Repaired — 2 found, 2 fixed, 0 remaining` (ship); "never called clean" / "it never calls the
mesh clean"; `remesh_seam_zones` + `seam-zone`; `make build`; `cargo build --release
--workspace`; `#updates` section contains 2,000,000 · seam · 24,858 · 1,029 · blocking ·
selection summary · lithophane · self-intersection; Ko-fi ≥ 2 anchors (3); core link
targets (repo root, releases, issues, user-guide, CHANGELOG, LICENSE).

Negative assertions:

- **Owlbear never claimed repaired/clean** — every sentence containing "owlbear" avoids
  `repaired` outside `Partially repaired`; negated `clean` only ("never called clean",
  "never calls the mesh clean", "not a clean claim"); `Partially repaired` present.
- **No CI-green claim** — no "CI green/passing" sentence, no shields.io/badgen/Travis/
  workflow-badge URLs, no badge images. (The 3 `CI` mentions are `release CI` build
  provenance; the `report-badge` CSS class is the report status chip "Repaired" in the ship
  report card, not a CI badge.) D-WEB-6 note: the public CI is failing on `windows-latest`
  unrelated to this work — the site makes no CI claim.
- **No telemetry contradiction** — all 4 sentences mentioning telemetry are negations
  ("No telemetry", "no accounts, no cloud, no telemetry, and no network code", "There is no
  telemetry, no account system, …", "no telemetry is collected").
- **No placeholders** — no `lorem`, `TODO`, `TBD`, `xxx` (case-insensitive) in text or source.

## 5. External link allow-list (group E — 3 checks)

24 external `<a>` anchors → **8 unique URLs**, all allow-listed:

- `https://github.com/sheppe/Fettle` (4), `/releases` (3), `/issues` (4),
  `/blob/main/docs/user-guide.md` (5), `/blob/main/CHANGELOG.md` (2),
  `/blob/main/LICENSE` (1), `/blob/main/docs/development.md` (2), `https://ko-fi.com/sheppe` (3).

Allow-list rule (§brief): repo root + `/releases[/…]`, `/issues`, `/issues/new/choose`,
`/blob/main/{docs/user-guide.md, CHANGELOG.md, LICENSE, README.md, CONTRIBUTING.md,
CODE_OF_CONDUCT.md, SECURITY.md}` + Ko-fi. **One documented extension:** the brief's
enumeration omits `/blob/main/docs/development.md`; PLAN D-WEB-2 requires the
development-reference link ("linking CHANGELOG/development reference") and
`docs/development.md` exists in the repo at the pin (asserted by
`E.allowlist_dev_doc_exists`). Recorded as an allow-list extension, not a finding.
`target="_blank"` anchors: 0 (so the `rel="noopener"` requirement is vacuous — recorded).
Internal `#anchors`: all resolve (§1).

## 6. README / CHANGELOG / FUNDING / workflow (group F — 16 checks)

- **README:** `**Homepage:** https://sheppe.github.io/Fettle/` (line 14) and
  `**Support:** https://ko-fi.com/sheppe` (line 15) near the top; `## Recent updates`
  section carries fix13–fix16 facts — seam-zone rebuild + ship (`24,858`, `0 intersecting
  pairs`), owlbear (`1,029`, `blocking`, `Partially repaired`, `Never called clean`),
  `2,000,000`-triangle self-intersection honesty, `selection summary` / `1 issue remaining`;
  website link inside `## Documentation` ("Project homepage — features, screenshots, recent
  updates, and install links"); `## Support` (line 181) before `## License` (line 185); stale "dialog
  bodies not scrollable" line gone (0 hits).
- **CHANGELOG:** `### Added` bullet **Project website (website phase)** mentions `site/`,
  `.github/workflows/pages.yml`, `enablement: true` and `FUNDING.yml`.
- **`.github/FUNDING.yml`:** parses (PyYAML) to exactly `{ko_fi: sheppe}`.
- **`.github/workflows/pages.yml`** (PyYAML): name `Pages`; triggers — `push` on
  `branches: [main]` with `paths: ['site/**', '.github/workflows/pages.yml']`, plus
  `workflow_dispatch`; permissions `contents: read`, `pages: write`, `id-token: write`;
  concurrency group `pages` (`cancel-in-progress: true`); job `deploy` on `ubuntu-latest`,
  environment `github-pages`; exactly 4 steps in order: `actions/checkout@v7` →
  `actions/configure-pages@v6` with **`enablement: true` (bool)** →
  `actions/upload-pages-artifact@v5` with **`path: site`** → `actions/deploy-pages@v5` with
  **`id: deployment`**.

## 7. Hygiene / scope (group G — 6 checks)

- `git diff e74d2ea..HEAD --stat -- crates`: **empty** (no product-code change); working
  tree clean under `crates/`.
- `python3 tools/verify/phase4/check_docs.py` → `DOCS CHECK: PASS — 27/27 checks`.
- `python3 scripts/check-license-headers.py` → `RESULT: PASS — 111/111 files with SPDX, 0 missing`.
- `site/` file inventory: exactly `index.html` + 5 assets; extensions only `.html/.png/.svg`;
  total 573,543 B < 1.5 MB.
- `docs/website/` present: `PLAN.md`, `TEAM_LOG.md`, `UX_REVIEW.md`, briefs
  `r1-ux.md`, `r1-engineer.md`, `r1-writer.md`, `r2-tester.md`, `shots/` (4 PNGs).

## 8. Negative self-test of the checker (`--selftest`, 10/10 cases OK)

The checker flips PASS→FAIL on mutated scratch copies of the real files:

| mutant | expected failing check(s) observed |
|---|---|
| clean control (no mutation) | none among A–F (only group-G git/SPDX checks fail outside a repo) |
| `<script>alert(1)</script>` injected | `B.no_script` |
| img src → `https://example.com/hero.png` | `B.img_all_local` (+ `A.local_refs_resolve`, `B.no_attr_src_http`, `E.external_allowlist`) |
| first `alt` emptied | `C.img_alt_nonempty` |
| `id="features"` → `id="main"` (duplicate) | `C.ids_unique` (+ `A.internal_anchors_resolve`) |
| `<a href="https://evil.example/">` added | `E.external_allowlist` |
| `site/assets/hero.png` deleted | `A.local_refs_resolve` (+ `A.assets_expected_5`, `A.site_files_only_expected`) |
| `og:image` wrong filename | `C.og_image_absolute` |
| README Recent updates: `2,000,000` removed | `F.readme_recent_updates_facts` |
| workflow `enablement: true` → `"true"` (string) | `F.wf_configure_pages_enablement` |

## 9. Results summary

| group | checks | passed | failed |
|---|---:|---:|---:|
| A files & references | 7 | 7 | 0 |
| B self-containment | 11 | 11 | 0 |
| C structure & a11y | 23 | 23 | 0 |
| D copy / facts (incl. negatives) | 19 | 19 | 0 |
| E external link allow-list | 3 | 3 | 0 |
| F README/CHANGELOG/FUNDING/workflow | 16 | 16 | 0 |
| G hygiene / scope | 6 | 6 | 0 |
| **total** | **85** | **85** | **0** |

## 10. Findings

**None — 0 open P0/P1/P2.** No missing required copy, no broken local reference, no external
resource load, no allow-listed-external violation, no README/CHANGELOG/workflow mismatch.
Observations recorded (not findings): the `docs/development.md` allow-list extension (§5);
0 `target="_blank"` anchors so the noopener rule is vacuous; the word "badge" occurs only as
the `report-badge` CSS class on the ship report card.

## 11. Verdict

**PASS at HEAD `8345469`** (website commits `8b24767`/`b42f816`/`936bbf7`/`519ed7a`;
UX review `3188875`): 85/85 independent static checks pass, checker self-test 10/10, scope
clean (no `crates/` change), docs 27/27, SPDX 111/111. **Live-URL verification (Pages
workflow run, HTTP 200, byte-identical `site/index.html`, live DOM sweep + screenshot)
remains with the coordinator after push (WEB-T5 / D-WEB-7)** and is not claimed here.
