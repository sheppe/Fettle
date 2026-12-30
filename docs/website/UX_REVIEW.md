# Project website (WEB-T1) — UX review: Fettle homepage build, measurements, shots

**Author:** @ux-designer · **Ticket:** WEB-T1 · **Baseline:** `main` at `e74d2ea` + docs (`docs/website/PLAN.md`, rulings D-WEB-1…7) · **Deliverables:** `site/index.html`, `site/assets/{favicon-16.png,favicon-32.png,logo-lockup-dark.svg,hero.png,workflow.png}`, `docs/website/shots/*.png`, this review · **Status:** **PASS** — self-contained static homepage verified on headless Chromium (`Google Chrome for Testing 145.0.7632.6`) at all 14 widths, contrast computed, screenshots reviewed.

## 1. What was built

- `site/index.html` — single self-contained page: inline `<style>`, inline SVG `<symbol>` icon sprite (16 icons, `<use href="#i-…">`), system font stacks, zero JavaScript, zero external resource loads; relative `assets/...` paths only. 58,078 B; total `site/` **576 KB** (index + 5 local assets). No build step.
- Structure (semantic landmarks, one `h1`, ordered h2→h3→h4):
  1. Skip link `Skip to content` → `#main`; sticky header: brand lockup (`logo-lockup-dark.svg`), anchor nav `Features · Repair · Updates · Install · FAQ`, GitHub link, coral Ko-fi pill (`aria-label="Support on Ko-fi"`, heart icon, label, `white-space: nowrap`, 42 px target).
  2. Hero (`#hero-title`): `Fettle` / `Repair. Reshape. Print.`, MIT/open-source description, amber status pill `0.2.0 preview · beta`, CTAs `View on GitHub` → repo, `Releases` → releases (+ `Prebuilt packages are attached to Releases when published.`), `User guide` → `docs/user-guide.md`; hero screenshot (`assets/hero.png`, exact alt text) + truthful fixture caption.
  3. Features (`#features`, 9 cards + CLI panel + workflow figure): import/export formats, honest repair report, Merge/Subtract/Intersect, modeling tools (six primitives, Move/Rotate/Scale, Cut, Hollow, Simplify, Emboss, Settle, Image to Lithophane, colour), Export check + `Save to`, `.fettle` projects, headless CLI (`repair|combine|convert|run`, `--json`, exits 0/1/2), navigation presets, local/private; CLI snippet block; `assets/workflow.png` with truthful caption (`part_a_bottom`, 1,274 tris, L-bracket with circular recess, phase-4 script fixture).
  4. Honesty section `#repair` — **“Repair you can trust — no silent successes”**: blocking-vs-advisory rule, 2,000,000-triangle check bound + exact unchecked note, deep stop reasons (`clean`, `no_progress`, `round_budget`, `time_budget`), watertight≠printable rule; two real report cards: ship model (`Result: Repaired — 2 found, 2 fixed, 0 remaining. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.`, 24,918→24,858 tris, ~2.1 s, 0 pairs, `remesh_seam_zones` ×4 replaced 155 faces with 95 clean faces) and owlbear cub (`Result: Partially repaired — 8 found, 7 fixed, 1 remaining (self-intersections). Mesh is watertight but not cleanly printable. Warning: thin walls — thinnest 0.01 mm < 0.8 mm. Note: deep repair stopped after 3 rounds — no further progress: 1029 self-intersections (blocking) remain.`, 1,600,010 tris, 4 shells, 1,029 pairs blocking, never called clean, `deep.watertight` caveat).
  5. Recent updates `#updates` — fix13–fix16 + UI list (large-mesh honesty, pair-validated bowties, deep stop honesty/thin-wall advisories, seam-zone rebuild, deep bowtie completion + honest summary, fixed-footers dialogs + Export `Save to` + start-card lithophane), linking CHANGELOG/development reference.
  6. Install `#install` — Releases card (Linux tarball/AppImage/Flatpak; Windows MSI/zip; unsigned macOS DMG; CI-built Win/macOS), source card (`make build && make run`, `cargo build --release --workspace`, Rust stable/edition 2024, Linux desktop/Vulkan/GL libs), first-run 3 steps, user-guide/development links.
  7. FAQ `#faq` — beta + v1.0 human gate (50 users, ≥95% crash-free, ≥85% repair success, 0 P0 data-loss), no telemetry/accounts/cloud/network code, dense-pair owlbear limitation/f32-stable solver R&D, Windows/macOS CI builds + unsigned macOS, >2M unchecked note, MIT/issues.
  8. Support `#support` — Ko-fi block/button + GitHub issues card; footer — brand, link row (GitHub, MIT license → LICENSE, User guide, CHANGELOG, Issues, Ko-fi), `© 2026 Fettle contributors · MIT`, honest-report disclaimer.
- Meta: `<title>Fettle — Repair. Reshape. Print.</title>`, description, canonical `https://sheppe.github.io/Fettle/`, OG/Twitter title/description, `og:image`/`twitter:image` absolute `https://sheppe.github.io/Fettle/assets/hero.png`, `og:image:alt`, `theme-color #0a0f13`, `color-scheme: dark` (meta + CSS), favicons 32/16, `<html lang="en">`.

## 2. Local DOM sweep (headless Chromium, `file:///…/site/index.html`)

Widths `[1440, 1280, 1024, 900, 860, 820, 768, 480, 390, 375, 360, 345, 340, 320]`; viewport height 900; measured with `getBoundingClientRect`/`getComputedStyle`.

| Width | `scrollWidth − innerWidth` | Header / nav height | Anchors visible | Ko-fi pill (w×h) | Label `getClientRects()` | min tap height |
|---:|---:|---:|---:|---:|---:|---:|
| 1440 | −15 | 65 / 42 | 5 | 80×42 | 1 rect (32.1×19.6) | 42 |
| 1280 | −15 | 65 / 42 | 5 | 80×42 | 1 | 42 |
| 1024 | −15 | 65 / 42 | 5 | 80×42 | 1 | 42 |
| 900 | −15 | 65 / 42 | 5 | 80×42 | 1 | 42 |
| 860 | −15 | 65 / 42 | 5 | 80×42 | 1 | 42 |
| 820 | −15 | 65 / 42 | 5 | 80×42 | 1 | 42 |
| 768 | −15 | 65 / 42 | 0 | 80×42 | 1 | 42 |
| 480 | 0 | 65 / 42 | 0 | 80×42 | 1 | 42 |
| 390 | 0 | 65 / 42 | 0 | 76×42 | 1 | 42 |
| 375 | 0 | 65 / 42 | 0 | 76×42 | 1 | 42 |
| 360 | 0 | 65 / 42 | 0 | 76×42 | 1 | 42 |
| 345 | 0 | 65 / 42 | 0 | 76×42 | 1 | 42 |
| 340 | 0 | 65 / 42 | 0 | 76×42 | 1 | 42 |
| 320 | 0 | 65 / 42 | 0 | 42×42 (icon circle) | label hidden (`display:none`) | 42 |

- `scrollWidth − innerWidth <= 0` at **all 14 widths** (desktop values are −15 because the vertical scrollbar occupies 15 px of `innerWidth`; no horizontal scroll anywhere). Header height **65 px** and nav height **42 px** constant at every width.
- **No horizontal page overflow**; code blocks scroll only inside themselves: at 1280 all three `<pre>` have `scrollWidth == clientWidth` (996/996, 466/466, 466/466); at 390 client 306 with internal scroll 652/387/306; at 320 client 236 with internal scroll 652/387/285 — `overflow-x: auto` on `<pre>`, page overflow 0.
- **Ko-fi pill:** computed at 1280 — label `display:block`, `white-space: nowrap`, `font-size:14px`, `font-weight:600`, `getClientRects().length = 1` (label rect 32.1×19.6), link 80.1×42, `border-radius:999px`, border `rgb(255,133,121)` (coral), bg `rgba(255,133,121,0.12)`, color `rgb(233,241,242)`, `aria-label="Support on Ko-fi"`. At 390–340 label single-line 76×42; at 320 label hidden, pill 42×42. Anchor nav hidden below 820 px (5 anchors visible ≥820, 0 at ≤768).
- **Tap targets:** `.nav a`, `.btn`, `.text-link`, `.footer-nav a`, `.brand`, `.skip-link` — **0** under 42 px at every width (min height 42 px). Inline prose links are exempt inline links (WCAG 2.5.8 exception), not discrete controls.
- **Structure:** `lang=en`, title exact, canonical exact (+http/https), OG image absolute hero URL, **1** `h1`, heading order H1→H2→H3→H4, all section `aria-labelledby` resolve (`ariaBad: []`), **0 duplicate ids**, **0 broken in-page anchors** (`#top`, `#main`, `#features`, `#repair`, `#updates`, `#install`, `#faq`, `#support` all resolve), 7 `main section`s with labelled headings, 4 imgs all `complete` with natural dimensions and alt text.
- **Self-containment:** CDP `Network` recorded **4 requests, all `file://`** (index.html, logo-lockup-dark.svg, hero.png, workflow.png); **non-file requests: 0**. Zero `<script>` tags, zero CSS `url(...)`, all local asset refs exist (`favicon-16/32.png`, `logo-lockup-dark.svg`, `hero.png`, `workflow.png`). External links are plain `<a>` on the allowlist: GitHub repo, releases, blob/main `docs/user-guide.md`, `docs/development.md`, `CHANGELOG.md`, `LICENSE`, issues, `ko-fi.com/sheppe` (plus canonical/OG meta URLs).

## 3. WCAG 2.1 contrast (Python, actual tokens vs. surfaces `#0a0f13` bg, `#0d1419` band, `#101922` surface, `#15222c` surface-2)

**Text — minimum across all four surfaces (threshold 4.5:1):**

| Token | Min | Token | Min |
|---|---:|---|---:|
| `--text` #e9f1f2 | **14.13** | `--eyebrow` #6cc8b9 | **8.17** |
| `--text-soft` #c3d3d6 | **10.49** | `--amber` #f5a623 | **7.99** |
| `--text-muted` #a4b7bc | **7.77** | `--kofi` #ff8579 | **6.85** |
| `--text-faint` #8ea3a9 | **6.14** | `--state-warn` #f5b350 | **8.82** |
| `--accent` #7fd1c1 | **9.09** | `--state-error` #ff8a80 | **7.09** |
| `--accent-bright` #a8e6da | **11.56** | `--code-inline` #b7e6dc | **11.85** |
| `--code-text` #d6e4e4 | **12.39** | | |

**UI / borders / controls (threshold 3:1):** hairline #527485 min **3.23**, border #55788a min **3.42**, border-strong #6f95a8 min **5.04**, border-interactive #7ba1b4 min **5.86**, Ko-fi border min **6.85**, brand #2fb6a8 min **6.46**, accent min **9.09**, amber min **7.99**; primary button text `#041614` on `#2fb6a8` **7.41** (hover `#4ac6b7` **8.90**); secondary button border vs surface **6.42**, text **15.48**; focus ring `#a8e6da` vs bg **13.75** / surface **12.66**; amber status pill text on blended bg **7.90**; Ko-fi pill text on blended bg **14.30**, heart **6.93**; amber `Partially repaired` badge on blended card badge bg **7.85**. Every value clears the target with margin.

## 4. Screenshots + visual review

Shots (`docs/website/shots/`, full-page `Page.captureScreenshot` with `captureBeyondViewport`):

| Shot | Size (px) | Review method |
|---|---|---|
| `home-1280.png` | 1280×8584 | section crops reviewed with vision + OCR |
| `home-390.png` | 390×13919 | top crop reviewed with vision (`mob390`/`mob390b`) |
| `home-320.png` | 320×15929 | top crop reviewed with vision (`mob320s`) |
| `hero-1280.png` | 1280×704 | hero section crop reviewed with vision |

**Vision findings (reviewed on downscaled JPEG crops: header strip, hero, Features top, Repair section, Support/footer at 1280; 390 top; 320 top; `hero.png`; `workflow.png`):** dark ink surfaces, teal accent hierarchy, amber status pill, calm dense layout; header brand/nav/GitHub/Ko-fi single-line and aligned; hero typography and buttons clean; 9-card grid aligned; report cards side-by-side with clear Repaired/Partially-repaired distinction; footer aligned; mobile 390/320 header fits, controls stack cleanly, no overflow/clipping. **Fixes made from review:**
1. Long owlbear card title pushed the `Partially repaired` badge to its own line (visual asymmetry) → `.report-head` now `flex-wrap: nowrap` with shrinkable `h3`; badges always top-right.
2. `.path code { white-space: nowrap }` collapsed newlines inside `<pre><code>` source blocks (pre scrollWidth 644/746 at 1280) → nowrap removed for pre code; inline code wraps safely via `overflow-wrap:anywhere`; all three pre blocks fit at 1280 (466/466, 996/996) and scroll only internally on mobile.
3. 390 mobile: dangling meta separator middot and unbalanced eyebrow wrap → separators hidden <480 px, `text-wrap: balance` on eyebrows.
4. Hairline token contrast raised to **3.23:1** minimum (was 1.48) so every border token clears 3:1.
5. Hero caption trimmed of an unsupported dimension claim; notes it is a fixture capture. Hero/workflow images are the repo's two existing screenshot assets and show earlier fixture UI chrome; captions describe the content truthfully (workflow caption names the phase-4 fixture, `part_a_bottom`, 1,274 tris) — noted for the coordinator as an asset limitation, not a page defect.
6. `og:image`/`twitter:image` absolute URL, `color-scheme` CSS property, canonical meta confirmed.

**Image content verified with vision:** `hero.png` = dark Fettle window, Objects (2: box, cylinder), box and upright cylinder on gridded print bed, Properties "Nothing selected", status bar diagnostics; `workflow.png` = dark Fettle window, Objects (1: `part_a_bottom`), L-shaped bracket with a circular top recess in flat shading, `1,274 tris`, phase-4 full-workflow fixture chrome. Captions match both.

## 5. Verdict

**PASS for WEB-T1.** `site/index.html` + 5 local assets (576 KB) meet D-WEB-1/2/3 content, self-containment, structure, link allowlist and accessibility requirements: 14/14 widths with no horizontal overflow, flat 65/42 px header/nav, single-line Ko-fi label (icon-only at 320), all tap targets ≥42 px, all contrast targets cleared, zero external requests, no JS, unique ids and resolving anchors. No open UX blockers. Remaining known asset limitation: `hero.png`/`workflow.png` show earlier fixture UI chrome (documented in captions); replacing them with current-build screenshots is optional follow-up for the owner, not a WEB-T1 gate. `check_docs.py` 27/27 PASS.
