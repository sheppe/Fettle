# v1.0 release-notes & docs refresh (docs-only phase)

> **Origin:** v1.0 readiness, after the website phase (`docs/website/`, live at https://sheppe.github.io/Fettle/). Coordinator audit found the release-notes draft (written around Phase 4) has drifted and that public docs name specific owner models.
> **Owner instruction (2026-12-31):** *"Yes, scope both."* — this phase plus `docs/phase3-fix17/` (Windows CI test portability).
> **Protocol:** `/goal-coding-team` — technical-writer is the sole editor of public docs; application-tester verifies independently; coordinator scopes/rules/gates.

## Baseline audit (coordinator, `8debf7c`)

| Item | Finding |
|---|---|
| Version | `0.2.0` preview; the v1.0.0 tag is gated on the human beta trial (`docs/phase4/BETA_PLAN.md`) — **no version bump in this phase** |
| `docs/releases/v1.0.0.md` (draft, ~50 lines) | Written around Phase 4 and not refreshed for fix1–fix16 / website. Stale items caught: line 45 **"dialog bodies are not scrollable"** — false since phase3-fix11 (`docs/phase3-fix11/CLOSEOUT.md`: dialogs are header → scrollable body → fixed footer; only the body scrolls); line 15 "owlbear-class" naming; "What's fixed since 0.1.0" misses fix13–fix16 + website; "Complex models, all operations" overclaims past the ruled carve-outs |
| `CHANGELOG.md` | `## [Unreleased] — v1.0.0 (draft, unreleased)` must be kept (`check_docs.py` asserts `[Unreleased]` and `[0.1.0]` exist). `[Unreleased]` carries entries from several phases with **interim numbers later superseded** — e.g. fix13/fix14 pair counts (`785 → 1,020` / `785 → 1,035`) vs the fix16 final state (normal: exit 1 `partially_repaired`, 8 found / 5 fixed / 3 remaining, 960 pairs; deep: exit 1 `partially_repaired`, 8 found / 7 fixed / 1 remaining, **1,029 blocking pairs**, 0 NM vertices, strict topology, 1,600,010 tris, 4 shells, sha `d52afb4d…`, ~100–106 s; source `docs/phase3-fix16/STATUS.md`). Naming: 21 owlbear, 3 DnD_-_Ship, 4 dragon head, 1 ship model |
| `docs/user-guide.md` | specific names: 22 owlbear, 4 DnD, 5 dragon head, 4 Owlbear; check for stale claims/labels |
| `README.md` | already generic (0 names); website phase added Homepage/Support lines, Recent updates, website link, Known limits — consistency baseline |
| Checkers | `tools/verify/phase4/check_docs.py` 27/27 PASS; `tools/verify/website_check.py` 86/86 PASS. README assertions include: `**Homepage:** https://sheppe.github.io/Fettle/` and `**Support:** https://ko-fi.com/sheppe` in the first 40 lines; Recent updates tokens (`seam-zone`, `24,858`, `0 intersecting pairs`, `1,029`, `blocking`, `Partially repaired`, `Never called clean`, `2,000,000`, `selection summary`, `issue remaining`); website URL in Documentation; Support before License; "not scrollable" absent; CHANGELOG website bullet containing `site/` + `pages.yml`; `FUNDING.yml` == `{ko_fi: sheppe}`; Pages workflow shape |

## Objective

Make the public release-facing docs accurate, consistent and generic-named for the v1.0.0 draft: `docs/releases/v1.0.0.md`, `CHANGELOG.md`, `docs/user-guide.md`, `README.md` — docs only, version unchanged, release stays a draft until the beta gate closes.

## Rulings (provisional — the owner may flip any)

- **D-RN-1 Docs only.** No code/tests/packaging/site/workflow edits; `Cargo.toml`, `Cargo.lock`, `packaging/**`, `.github/**`, `site/**`, `tools/verify/**` untouched. Diff = the four public docs + this phase dir (optional tester results dir).
- **D-RN-2 Draft stays draft.** Keep `## [Unreleased] — v1.0.0 (draft, unreleased)` and its beta-gate paragraph; no dated `[1.0.0]` heading; no version bump (0.2.0 everywhere); the `[0.1.0]` history section stays.
- **D-RN-3 Public naming policy** (extends the owner's website ruling): no specific model/file names in public docs — `README.md`, `CHANGELOG.md`, `docs/user-guide.md`, `docs/releases/v1.0.0.md`. Replace with generic descriptors (`a 24,918-triangle model`, `a 1.6M-triangle model`, `a 500,037-triangle model`, …), keeping measured numbers, counts and outcomes. Internal records (`docs/phase*/`, `docs/website/`, `docs/benchmarks/`, `docs/ux-review/`) are untouched.
- **D-RN-4 Accuracy over polish.** Every numeric or behavioural claim in the refreshed release notes and `[Unreleased]` changelog must match the current tree/evidence (phase verification files, code, `--help`). Superseded interim numbers are reconciled to the final verified state; citations in the writer's change log. Stale claims fixed: "dialog bodies are not scrollable" (false since fix11), "Complex models, all operations" (state the honest carve-out boundary), missing fix13–fix16/website entries, old labels. The writer reports every correction (file:line, old → new, evidence).
- **D-RN-5 Checker contract.** Keep `check_docs.py` 27/27 and `website_check.py` 86/86 PASS without weakening either script. If a required README token must change, report the equivalent fact to the coordinator before touching the checker (coordinator rules); prefer preserving the token.
- **D-RN-6 Limits parity.** README "Known limits today" is canonical for the limits list; `docs/releases/v1.0.0.md` "Known limits & residuals" and `docs/user-guide.md` limits/troubleshooting must not contradict it: human beta pending; Windows/macOS builds CI-produced and not field-run; macOS DMG unsigned; iGPU 60 fps unvalidated; human usability study deferred; dense-pair models honestly partial (1,029 blocking pairs — generic wording); `--open` opens `.fettle` only; gizmo screen-space rotation 15° steps; STL units separate scale step; vendor navigation extras not shipped; no telemetry.
- **D-RN-7 Structure.** `docs/releases/v1.0.0.md` keeps its sections (Highlights, Install, What's fixed since 0.1.0, Known limits & residuals, Full changelog link) and its title; wording inside sections may change as long as inbound links resolve (`docs/releases/v1.0.0.md` relative links valid).
- **D-RN-8 Out of scope:** no new feature claims or marketing copy; no edits to `docs/RELEASE_CHECKLIST.md`, `docs/phase4/BETA_PLAN.md`, phase reports, screenshots, or the website; no new files beyond this phase dir (and optional tester results).
- **D-RN-9 Independent verification (right-sized):** the tester re-runs `check_docs.py`, `website_check.py`, the license check (unchanged), a relative-link audit, the naming grep proof on the four public docs, a docs-only diff proof on the writer's commit(s), and independently spot-checks **≥12 factual claims** against code/tests/`--help` (commands recorded) → `docs/release-notes/VERIFICATION.md`. Contradictions become numbered findings → writer fix round.

## Tickets

| Ticket | Owner | Deliverable |
|---|---|---|
| RN-T1 | technical-writer | `docs/releases/v1.0.0.md` refreshed: accurate highlights, "What's fixed since 0.1.0" through fix16 + website, limits parity, stale claims fixed, generic names, draft status kept |
| RN-T2 | technical-writer | `CHANGELOG.md`: `[Unreleased]` swept for accuracy/duplicates/superseded numbers; website entry kept; generic names across the public file (naming-only edits in older sections, facts untouched); structure + checker anchors preserved (`[Unreleased]`, `[0.1.0]`, site/ + pages.yml bullet) |
| RN-T3 | technical-writer | `docs/user-guide.md`: generic names (example files become neutral names like `model.stl`); stale labels/limits fixed; links valid |
| RN-T4 | technical-writer | `README.md`: consistency pass only (limits/links/claims vs the release notes); keep all website-checker tokens |
| RN-T5 | application-tester | independent verification (D-RN-9) → `docs/release-notes/VERIFICATION.md` (+ `tools/verify/results/release-notes/**` if useful) |
| RN-T6 | coordinator | final gate + `STATUS.md` |

## Definition of done

1. `python3 tools/verify/phase4/check_docs.py` → `PASS — 27/27 checks`; `python3 tools/verify/website_check.py` → `PASS — 86/86 checks`; `python3 scripts/check-license-headers.py` → `111/111` (unchanged).
2. The writer's commit(s) touch only `README.md`, `CHANGELOG.md`, `docs/user-guide.md`, `docs/releases/v1.0.0.md`, `docs/release-notes/**`; zero changes under `crates/`, `Cargo.toml`, `Cargo.lock`, `packaging/`, `.github/`, `site/`.
3. Naming grep proof: 0 occurrences of `owlbear|ship model|DnD_-_Ship|dragon head|dragon_head|Owlbear_Cub` (case-insensitive) in the four public docs.
4. No dated `[1.0.0]` heading; `## [Unreleased] — v1.0.0 (draft, unreleased)` present; version stays `0.2.0` (`Cargo.toml` untouched); beta-gate wording present.
5. Tester's ≥12 claim spot-checks PASS; relative links resolve; no open P0/P1/P2; writer's change log lists every correction with evidence; `VERIFICATION.md` + `STATUS.md` committed.

## Verification commands

```
cd /home/sheppe/projects/fettle
python3 tools/verify/phase4/check_docs.py
python3 tools/verify/website_check.py
python3 scripts/check-license-headers.py
grep -rniE 'owlbear|ship model|DnD_-_Ship|dragon head|dragon_head|Owlbear_Cub' \
  README.md CHANGELOG.md docs/user-guide.md docs/releases/v1.0.0.md   # expect no output
grep -n '^## \[' CHANGELOG.md                                          # [Unreleased] draft + [0.1.0], no dated [1.0.0]
```
Plus a relative-link audit over the four files (script one-liner recorded in VERIFICATION) and claim spot-checks.

## Owned paths

- Writer: `README.md`, `CHANGELOG.md`, `docs/user-guide.md`, `docs/releases/v1.0.0.md`, `docs/release-notes/WRITER_REPORT.md` (includes the corrections/change log).
- Tester: `docs/release-notes/VERIFICATION.md`, `tools/verify/results/release-notes/**`.
- Coordinator: `docs/release-notes/{PLAN,TEAM_LOG,STATUS}.md`, `docs/release-notes/briefs/**`.

## Rounds

- **R1:** technical-writer — refresh the four docs; commit with explicit paths; report.
- **R2:** application-tester — independent verification at the doc pin; fix round to the writer if findings; coordinator gate; `STATUS.md`.
