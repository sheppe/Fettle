# Release-notes & docs refresh (RN) — independent verification (R2)

**Status: PASS — no defects found (0 P0/P1/P2) at writer commits `4300342`, `253078d`,
`0e50e12` (final docs pin).** Independent, read-only verification of the v1.0 release-notes
and public-docs refresh per `docs/release-notes/PLAN.md` (D-RN-1…9 + D-RN-1a surface
amendment) and the writer report `docs/release-notes/WRITER_REPORT.md` (main + ADDENDUM +
ADDENDUM 2, 37 corrections). One **observation (O-1, not a writer defect)**: the website
checker's phase-scope assertion (`G.no_crates_change`, diffing `crates` since `e74d2ea`)
fails at the final pin because the sibling phase3-fix17 commit `d2a14d5` (test-only
`crates/app` changes) sits in the pin's ancestry — 85/86 at `0e50e12`, **86/86 at
`4300342`** where the four public docs are byte-identical to `0e50e12`; see §1/§7.

## 0. Pins and audited commits

| item | value |
|---|---|
| Writer commits audited | `4300342` (main refresh), `253078d` (R1b), `0e50e12` (R1c) |
| **Final docs pin** | **`0e50e12`** (`docs(development): mark the dialog-scroll limit as fixed in fix11`) |
| Verification HEAD (repo) | `61dcb90` — later commits are coordinator phase3-fix17 collection only; the four public docs are identical at `0e50e12` and `HEAD` |
| Sibling (not part of this refresh) | `d2a14d5` phase3-fix17 test portability (test-only `crates/app` changes), `docs/phase3-fix17/**` |
| Clean worktrees used | `~/.hermes/cache/scratch/fettle-release-notes/verify-0e50e12`, `verify-4300342` (detached; `corpus/3mf-samples/MANIFEST.md` copied in) |
| Tester artifacts | `tools/verify/results/release-notes/{link_audit.py,link_audit.json}` |

## 1. Checkers at the pin (clean worktrees — an in-place run can see sibling untracked files)

| checker | at `4300342` (main refresh) | at `0e50e12` (final pin) |
|---|---|---|
| `python3 tools/verify/phase4/check_docs.py` | `DOCS CHECK: PASS — 27/27 checks` | `DOCS CHECK: PASS — 27/27 checks` |
| `python3 scripts/check-license-headers.py` | `RESULT: PASS — 111/111 files with SPDX, 0 missing` | `RESULT: PASS — 111/111 files with SPDX, 0 missing` |
| `python3 tools/verify/website_check.py --json …` | **`WEBSITE_CHECK PASS — 86/86 checks passed`** | **`WEBSITE_CHECK FAIL — 85/86 checks passed`** — single failure `G.no_crates_change` (`crates/app/src/lib.rs` 329 lines, `crates/app/tests/ui_fix16_export_destination.rs` 114 lines) |

- The four public docs are **byte-identical** between `4300342` and `0e50e12` (`git diff
  4300342 0e50e12 -- README.md CHANGELOG.md docs/user-guide.md docs/releases/v1.0.0.md` →
  0 lines); the only later edits are two lines in `docs/development.md` (`253078d`,
  `0e50e12`) plus the writer-report addenda.
- `G.no_crates_change` diffs `crates` from `e74d2ea` (the website-phase baseline hard-coded
  in `website_check.py`) to the worktree HEAD; at `0e50e12` that range contains **only**
  sibling commit `d2a14d5` (phase3-fix17, test-only `crates/app` files — see §2). No file
  in `crates/`, `Cargo.toml`, `Cargo.lock`, `packaging/`, `.github/`, `site/` or
  `tools/verify/` was touched by any writer commit. Not a defect of the refresh — see O-1.
- Checker scripts were not weakened: no writer commit touches `tools/verify/**`.

## 2. Docs-only diff proof

`git show --stat` on the three writer commits:

| commit | files |
|---|---|
| `4300342` | `README.md` (2 ±, line 171), `CHANGELOG.md` (38 ±), `docs/user-guide.md` (40 ±), `docs/releases/v1.0.0.md` (24 ±), `docs/release-notes/WRITER_REPORT.md` (+77) |
| `253078d` | `docs/development.md` (2 ±, R1b `--deep` bullet), `docs/release-notes/WRITER_REPORT.md` (+17) |
| `0e50e12` | `docs/development.md` (2 ±, R1c dialog-scroll bullet), `docs/release-notes/WRITER_REPORT.md` (+13) |

Union of paths touched by the writer commits: `README.md`, `CHANGELOG.md`,
`docs/user-guide.md`, `docs/releases/v1.0.0.md`, `docs/development.md` (D-RN-1a),
`docs/release-notes/WRITER_REPORT.md` — **nothing** under `crates/`, `Cargo.toml`,
`Cargo.lock`, `packaging/`, `.github/`, `site/`, `tools/verify/`.

For the whole pin range `git diff --stat 8debf7c 0e50e12 -- crates Cargo.toml Cargo.lock
packaging .github site tools/verify` the only entries are the two sibling phase3-fix17
test files (`crates/app/src/lib.rs`, `crates/app/tests/ui_fix16_export_destination.rs`) —
from `d2a14d5`, not from the writer; manifests, packaging, workflow, site and verify
scripts show **no diff**.

## 3. Naming proof (D-RN-3)

```
$ grep -rniE 'owlbear|ship model|DnD_-_Ship|dragon head|dragon_head|Owlbear_Cub' \
    README.md CHANGELOG.md docs/user-guide.md docs/releases/v1.0.0.md
(no output — exit 1)
```
Re-run at `0e50e12`: same (empty). Generic descriptors only (`1.6M-triangle model`,
`24,918-triangle seam model`, `500k-triangle model`, `1,401 pairs`, …).

## 4. Structural proof (D-RN-2, D-RN-5, D-RN-7)

- `grep -n '^## \[' CHANGELOG.md` →
  `5:## [Unreleased] — v1.0.0 (draft, unreleased)` and `88:## [0.1.0] - 2026-12-17`;
  `grep -c '^## \[1\.0\.0\]' CHANGELOG.md` → **0** (no dated `[1.0.0]`). The
  `[Unreleased]` section keeps the beta-gate paragraph ("held until the human beta field
  trial closes (50 users; ≥95% crash-free sessions; ≥85% measured repair success; 0 P0
  data-loss bugs) … workspace version remains `0.2.0`") and the website bullet (`site/` +
  `pages.yml`).
- `docs/releases/v1.0.0.md`: title `# Fettle v1.0.0 — release notes (draft)`; line 3
  `**Status: DRAFT — not yet released.** … The current preview version is 0.2.0`; sections
  intact (Highlights, Install, What's fixed since 0.1.0, Known limits & residuals in this
  draft, Full changelog).
- Version statements: `README.md:12` "Status: 0.2.0 preview (beta)…", `README.md:168`
  "The workspace version stays `0.2.0` until the beta closes"; `Cargo.toml`
  `[workspace.package] version = "0.2.0"`.
- `grep -n -i 'not scrollable' README.md CHANGELOG.md docs/user-guide.md docs/releases/v1.0.0.md`
  → **no output (exit 1)**; the stale claim is gone from the public docs (and from
  `docs/development.md`, §6 row 4).
- README website-checker tokens: the website checker's F group passes at `4300342`
  (86/86) and its only failure at `0e50e12` is `G.no_crates_change` — the README
  Homepage/Support lines, `## Recent updates` facts, Documentation website link, Support
  before License, absent "not scrollable", CHANGELOG website bullet, FUNDING and Pages
  workflow assertions all pass. README reads sensibly after the line-171 Known-limits
  rewrite (§6 row 15).

## 5. Relative-link audit (four files + `docs/development.md`, at `0e50e12`)

`python3 tools/verify/results/release-notes/link_audit.py --root verify-0e50e12 --files
README.md CHANGELOG.md docs/user-guide.md docs/releases/v1.0.0.md docs/development.md
--json tools/verify/results/release-notes/link_audit.json`:

```
LINK_AUDIT PASS — 113 links (103 relative, 8 external, 2 internal-anchor), ok=105, broken=0
```

Relative paths resolve (images `docs/images/hero.png`, user-guide, CHANGELOG, phase
reports, LICENSE, CONTRIBUTING/CODE_OF_CONDUCT/SECURITY, beta plan, …); anchors
(`#install`, `#support`, `#contributing`, internal doc anchors) resolve to GitHub-style
heading slugs / explicit ids; **0 broken targets or anchors**. External links (8) counted,
not fetched (live site probed separately, §6 row 18).

## 6. Independent claim spot-checks (18 rows; command/source → observed)

| # | claim (doc) | source / command | observed |
|---|---|---|---|
| 1 | Version is `0.2.0` (README:12,168; v1.0.0:3; CHANGELOG:7) | `[workspace.package]` in `Cargo.toml`; release binary `fettle --version` (clean-archive pin `0253c38`, CLI unchanged since) | `version = "0.2.0"`; `fettle 0.2.0` |
| 2 | Draft stays draft; no dated `[1.0.0]` (D-RN-2) | `grep -n '^## \[' CHANGELOG.md`; `grep -c '^## \[1\.0\.0\]'` | `[Unreleased] — v1.0.0 (draft, unreleased)` @5, `[0.1.0]` @88, dated `[1.0.0]` count **0**; v1.0.0:3 DRAFT + `0.2.0` |
| 3 | Dialogs: action row(s) in a fixed footer outside the body scroll area, only the body scrolls (v1.0.0 "Dialogs, Export and the start screen"; user-guide §Dialogs) | `docs/phase3-fix11/CLOSEOUT.md:14–15`; tests `crates/app/tests/ui_fix17_dialog_footers.rs`, `ui_dialogs.rs` present | CLOSEOUT: "Every dialog now renders its action row(s) in a **fixed footer outside the scroll area**" / "only the body scrolls" — matches copy; dialog footer tests exist |
| 4 | R1c: `docs/development.md` marks the old dialog-scroll limit fixed | `docs/development.md:238` at `0e50e12` | "dialog bodies were not scrollable at Phase 3 / 3.1 (…kittest pointer-hit issue with ScrollArea inside Modal) — **fixed in phase3-fix11:** every dialog now renders a…" ✓ |
| 5 | R1b: `--deep` = iterative diagnose→fix→re-diagnose until clean (strictly watertight **and** checked self-intersection state clean) or no progress/budget; `deep.stopped` values; defaults 5 rounds / 600 s; JSON `deep: {rounds, watertight, elapsed_s, stopped}` | `crates/repair/src/deep.rs:543–549` (`stopped`: `clean`, `no_progress`, `round_budget`, `time_budget`); `fettle repair --help`; `docs/development.md:86` | help: "`--deep` runs the iterative repair loop (defaults: 5 rounds / 600 s; `--max-rounds` / `--max-time` override) and adds a top-level `deep: {rounds, watertight, elapsed_s, stopped}` object"; deep.rs lists exactly those 4 stopped values; development.md:86 wording matches |
| 6 | Self-intersection check runs to **2,000,000 triangles**; Note `Note: self-intersections were not checked for meshes above 2,000,000 triangles.` (v1.0.0; CHANGELOG fix13; user-guide) | `crates/repair/src/lib.rs:45, :498` | `pub const REPAIR_SELF_INTERSECTION_MAX_TRIS: usize = 2_000_000;`; exact Note string at :498 identical to docs |
| 7 | Navigation presets `Fusion 360` (default), `Blender`, `SolidWorks` (README, v1.0.0, user-guide) | `crates/app/src/nav.rs:34–36`, tests :283–284 | labels `"Fusion 360"`, `"Blender"`, `"SolidWorks"`; tests assert Blender/SolidWorks labels |
| 8 | Shortcuts `M`/`R`/`S` switch Move/Rotate/Scale; toolbar `Move — M`; `Lock proportions`; `Invert vertical camera motion (pan & orbit)` (user-guide §Keyboard shortcuts; v1.0.0 "UI feedback round 2") | `crates/app/src/lib.rs:4287–4299, 4396–4399, 4961, 5481, 7694, 8838` | `Key::M/R/S` handlers + `"Move mode."`/`"Rotate mode."`; tooltip `"Move — M"`; `"Lock proportions"` label + status "Lock proportions is on — use the centre handle."; toggle label `"Invert vertical camera motion (pan & orbit)"` |
| 9 | CLI: `fettle` commands `repair`, `combine`, `convert`, `run`; exit 0 clean/repaired, 1 remaining issues/rejected simplify, 2 usage/IO/parse; flags `--json`, `--thickness`, `--simplify`, `--simplify-algorithm auto\|tolerance\|meshopt`, `--deep --max-rounds/--max-time` (user-guide §Headless CLI) | `fettle --help`; `fettle repair --help` (release binary) | help lists the 4 commands and flags; repair help: "Exit: 0 clean/repaired, 1 remaining issues/rejected simplify/dropped below watertight, 2 usage/IO/parse error."; `auto` uses tolerance at ≤50k tris and meshopt above — matches user-guide |
| 10 | `--open` opens `.fettle` projects only (README Known limits; v1.0.0 Known app limits; user-guide:147, 305) | `fettle-app --help`; `crates/app/src/lib.rs:9480`; user-guide 147/253/305 | usage `fettle-app [--open <file>]`; code "D3 semantics: any `.fettle` opens the project (dirty-guard flow)"; FAQ "`fettle-app --open model.fettle` opens `.fettle` projects; use the Import button/picker for STL/OBJ/PLY/3MF" |
| 11 | Export dialog read-only `Save to` destination row (CHANGELOG fix10; user-guide) | `crates/app/src/lib.rs:500 resolve_export_destination`; unit `export_destination_tests` (9 tests); integration `ui_fix16_export_destination` (5 tests) | resolver present; suites pass 9 + 5 on Linux (phase3-fix17 verification) and 11 + 5 on windows CI |
| 12 | Dense-pair honest partial: 1.6M-triangle model → 4 shells, 1,600,010 triangles, 0 NM vertices, strict topology, **1,029 blocking pairs**, `Partially repaired — 8 found, 7 fixed, 1 remaining (self-intersections). Mesh is watertight but not cleanly printable.` (v1.0.0 Known limits; CHANGELOG fix16; user-guide) | `docs/phase3-fix16/STATUS.md:18,32`; own R3 measurements at `0253c38` (`after_r3`) | STATUS: "NM 12 → 0, strict topology true, **1,029 pairs reported blocking**, 4 shells…, exit 1"; own pair_probe 1,029, 4 shells (1,599,948+38+14+10), 1,600,010 tris, exit 1 `partially_repaired` ✓ |
| 13 | Seam rebuild: 24,918-triangle closed mesh → `Repaired`, exit 0, ~2.1 s, 24,858 triangles, **29 → 0** pairs, strict (v1.0.0; CHANGELOG fix15; README Recent updates `24,858` / `0 intersecting pairs`) | `docs/phase3-fix15/STATUS.md:17,23,24,26`; tester R3 (`62463c9`) | STATUS: normal repair exit 1 `partially_repaired` → **exit 0 `repaired`**, 2.11 s; triangles 24,918 → **24,858**; pairs 29 → **0**, strict true; tester R3 own pair_probe 0, 24,858 tris |
| 14 | Repair report vocabulary `Repaired` / `Partially repaired` / `Checked — {w} warnings, 0 issues to fix.` / `Could not repair` (v1.0.0 "Repair copy & errors"; user-guide) | `crates/bench/src/main.rs:2901–2912` (template mirror); `crates/cli/tests/corpus_scan.rs:170,197` | templates `Result: Repaired — {f} found… Mesh is watertight.`, `Partially repaired — … {not_clean}`, `Checked — {w} …, 0 issues to fix. Mesh is watertight.`, `Could not repair — …`; corpus scan asserts `Result: Repaired` never with pairs and the `Checked —` prefix |
| 15 | Limits parity README "Known limits today" ↔ v1.0.0 "Known limits & residuals" ↔ user-guide "Known limitations" (D-RN-6) | README:171; v1.0.0:46–52; user-guide:272–280 | both lists carry: human beta pending; Windows/macOS CI-produced not field-run + unsigned macOS; iGPU 60 fps unvalidated; usability study deferred; dense-pair partial (blocking, never `Repaired`); gizmo 15° steps; STL units separate scale; `--open` `.fettle` only; vendor nav extras not shipped; `--fps-probe`/`--stats` host-only; no telemetry / no network calls. User-guide queued-gap list (repair cannot fix most self-intersections; passes leave pairs 785→960 normal / 785→1,029 deep, NM 24→0; centre summary fix; no Robust engine; `combine` empty-result rule) — no contradiction with README. |
| 16 | Install table & packaging statements: Linux tarball/AppImage/Flatpak (`org.freedesktop.Platform` 26.08, app id `org.fettle.Fettle`, local build needs `org.freedesktop.Sdk//26.08`); Windows MSI + zip from CI; macOS unsigned DMG x86_64 + arm64 CI builds (v1.0.0 Install; README:55) | `packaging/{flatpak,linux,macos,windows}` exist; `packaging/flatpak/org.fettle.Fettle.yml:3 runtime-version: "26.08"`; `.github/workflows/release.yml:100,102` matrix `x86_64-apple-darwin`, `aarch64-apple-darwin`; `Makefile:140 package-flatpak` | all statements match: release matrix produces both macOS arch targets; flatpak manifest runtime 26.08 and id `org.fettle.Fettle`; scripts dirs present |
| 17 | CHANGELOG `[Unreleased]` interim numbers reconciled (D-RN-4): final 960 normal / 1,029 deep; interim 1,020/1,035/975/1,055 marked superseded; fix7 result marked superseded; fix14 ship/deep superseded by fix15 | `CHANGELOG.md:30,31,38,53,55,58,59,60,64–66` | line 58: "deep `1029 remain` — interim `1020` / `1035` counts recorded at this phase were superseded by phase3-fix14/16"; line 60: "**interim numbers, superseded:** … re-baseline the raw pass to 785 → 960 pairs (normal), and the final deep result (phase3-fix16) is **1,029** pairs with topology closed"; fix7 line 31 marked superseded (pair check skipped above 50k then); fix15 line 38 final `Repaired` ✓ |
| 18 | "No voxel-fallback note" removal; no `Group/Ungroup` app menu; website URL live | `grep -rn voxel crates \| wc -l`; `grep -n 'Group\|Ungroup' crates/app/src/lib.rs`; `crates/scene/src/script.rs:828,838–845`; `curl -s -o /dev/null -w '%{http_code}' https://sheppe.github.io/Fettle/` | voxel hits **0**; app-lib Group/Ungroup hits **0**, script commands `"group"`/`"ungroup"` exist; site HTTP **200** |

## 7. Findings

**No defects found** in the refresh (0 P0/P1/P2 against `4300342`, `253078d`, `0e50e12`):
docs-only surface, no banned names, draft/version structure preserved, link audit clean
(113 links, 0 broken), 18 claim checks match code/tests/help/status records, checkers green
without weakening (`check_docs` 27/27, SPDX 111/111, website checks 86/86 at `4300342`).

**O-1 (observation, not a finding against the writer; for the coordinator):**
`tools/verify/website_check.py` at the **final docs pin `0e50e12`** reports **85/86** — the
single failing check is `G.no_crates_change`, whose scope baseline is hard-coded to
`e74d2ea` (website-phase baseline) and which therefore sees sibling phase3-fix17 commit
`d2a14d5` (`crates/app/src/lib.rs`, `crates/app/tests/ui_fix16_export_destination.rs` —
test-only, already verified PASS in phase3-fix17). At `4300342` the same checker is 86/86
and the four public docs are byte-identical to `0e50e12`; the writer commits touch none of
the forbidden paths (§2). Suggested follow-up (outside this docs-only phase): re-baseline
`SCOPE_BASE` in `website_check.py` to a pin after `d2a14d5` (or make the scope check
range-bounded) in a later tooling commit — no docs-refresh change needed.

## 8. Verdict and residual notes

**PASS for the release-notes & public-docs refresh at writer commits `4300342`, `253078d`,
`0e50e12` (final docs pin `0e50e12`).** Docs-only diff; naming policy clean (grep empty);
CHANGELOG `[Unreleased]` + `[0.1.0]` structure, draft status, 0.2.0 version and README
checker tokens intact; relative-link audit 113 links / 0 broken; 18 independent claim
spot-checks match their sources (incl. the two R1b/R1c `docs/development.md` fixes and the
`--deep` clean predicate / `stopped` values / 2,000,000-triangle bound); `check_docs` 27/27,
SPDX 111/111, website checker 86/86 at `4300342` (85/86 at `0e50e12` only via O-1, sibling
commit, not the refresh). No edits were made to the four public docs or to code by this
verification; only `docs/release-notes/VERIFICATION.md` and
`tools/verify/results/release-notes/{link_audit.py,link_audit.json}` were added.

Residual notes: the live site was verified in the website phase (tester R2 PASS at
`8345469`, coordinator live check after push per D-WEB-7) and re-probed here (`200`); the
Windows/macOS CI evidence belongs to phase3-fix17; writer R1b/R1c scope is the two
`docs/development.md` lines only (verified by diff); clean worktrees under
`~/.hermes/cache/scratch/fettle-release-notes/` were removed after use.

## 9. O-1 resolution (coordinator ruling GO)

- **Change:** `tools/verify/website_check.py` `SCOPE_BASE` re-baselined from `e74d2ea`
  (website-phase baseline) to **`d2a14d5`** (the phase3-fix17 code pin, CI-WIN-1), with a
  comment recording the reason (fix17 test-only `crates/app` commit landed after the
  website phase). `G.no_crates_change` / `G.crates_tree_clean` logic and all other checks
  are unchanged — the check keeps its meaning ("no `crates` changes since the latest code
  pin") and is not weakened or removed.
- **Verification** at the live tree (HEAD `7139692`, clean, above tester `a918d64`):
  `python3 tools/verify/website_check.py` → `WEBSITE_CHECK PASS — 86/86 checks passed`
  (selftest: `WEBSITE_CHECK SELFTEST OK — 10/10 cases`); `python3
  tools/verify/phase4/check_docs.py` → `DOCS CHECK: PASS — 27/27 checks`; `python3
  scripts/check-license-headers.py` → `RESULT: PASS — 111/111 files with SPDX, 0 missing`.
  The checker run rewrote `tools/verify/results/website/r2/website_check.json`; that file
  was restored (`git restore`) and is not part of this commit.
- **Commit:** `024a7d4` — `test(verify): re-baseline website_check crates scope to fix17 code pin d2a14d5 (O-1)` (paths: `tools/verify/website_check.py`; this O-1 note was added in the follow-up docs commit).
- **O-1 closed:** the website checker is green at HEAD again with the check intact; no
  docs-refresh change was needed.
