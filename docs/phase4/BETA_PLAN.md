# Fettle Beta Plan (v1.0 gate)

**Status:** ready to run — human-owned field trial; agents cannot execute it.
**Source of the gate:** `PLAN.md` Phase 4 — "Beta: 50 users from 3D-printing communities. Exit criteria: ≥95% crash-free sessions; repair success rate on real user files reported via issues/bench harness ≥85% (measured, not vibes); no P0 data-loss bugs. Then v1.0 tag + release notes."
**Constraints:** locked decisions — **no telemetry, no accounts, no cloud**. Every beta metric below comes from *voluntary* reports (issue forms / attached files). Nothing in the app phones home.

## 1. What ships to beta

- The `0.1.0` build of the release artifacts (Linux tar.gz + AppImage + Flatpak; Windows MSI + zip; macOS unsigned DMG), published as a GitHub **pre-release** once the release CI has run on the real repository (see `docs/RELEASE_CHECKLIST.md`).
- `docs/user-guide.md` (start here), `README.md`, `CHANGELOG.md`, `docs/releases/v1.0.0.md` draft.
- Issue forms: `.github/ISSUE_TEMPLATE/bug_report.yml` (asks **Did Fettle crash?** yes/no and **Repair outcome** — repaired fully / partially / no issues found / wrong output) and `feature_request.yml`.

## 2. Participants

- **Target:** 50 users across Windows / macOS / Linux who actually print, recruited from 3D-printing communities (r/3Dprinting, r/FixMyPrint, r/functionalprint, r/3Dmodeling, Prusa/Bambu/Orca communities, maker spaces, local clubs). Mix of experience: at least ~half should be non-CAD users (the MS 3D Builder audience).
- **Onboarding note to send:** what Fettle is (Repair. Reshape. Print.), where to download, "try it on a broken or multi-part model; if it crashes or fixes something wrong, open an issue with the attached file — that is the most useful thing you can do"; no account, no telemetry; uninstall = delete the app.
- Track participation in a simple sheet (handle/OS/date joined) — not in the app.

## 3. What counts as a session

A **session** = one participant × one build version × one OS for one calendar week of the beta window, reported in the weekly check-in issue (template: *Beta check-in* — or a comment on the pinned beta thread) with:
- did Fettle crash at least once this week? (yes/no)
- rough number of imports / repairs / exports attempted
- of the repairs attempted, how many ended **repaired fully**, **partially**, or **wrong output**, and how many crashed
- optional: attach the model (or a `.fettle`) and a `fettle run --json` report for any failure

A participant who doesn't check in gets one reminder; two missed weeks = excluded from the denominator (recorded).

## 4. Metric definitions (the gate math)

| Metric | Definition | Gate |
|---|---|---|
| **Crash-free sessions** | sessions with zero crashes ÷ total valid sessions × 100 | **≥ 95 %** |
| **Repair success (user-reported)** | repairs ending "repaired fully" ÷ (repaired fully + partially + wrong output) × 100 (crashes counted as failures in the denominator) | **≥ 85 %** |
| **Repair success (developer-confirmed)** | for every failure/partial/wrong report that includes a file: reproduce headlessly (`fettle repair <file>` / `fettle-bench report <file> --json`, plus `fettle run --json` for scripted runs) and record expected vs actual in the triage sheet. Used to (a) confirm user labels and (b) feed the corpus/fuzz regression set | reported alongside |
| **P0 bugs** | data-loss (project/model corrupted or overwritten, export silently wrong), security, or crash with no recovery | **0 open at tag** |
| **P1 bugs** | wrong output with a workaround, honest-report violations, reproducible crash with workaround | 0 open preferred; each needs an explicit go/no-go call |

Crash = process exit without completing the action (panic, window close on error dialog **not** counted, GPU driver reset counted if Fettle stops responding; user-reported).

## 5. Triage workflow

1. New issue → label: `beta`, plus one of `crash`, `wrong-output`, `usability`, `docs`; priority `P0`/`P1`/`P2`.
2. `crash` → ask for version (`fettle-app --version`), OS/GPU, file; reproduce: `fettle repair <file>` (CLI) and the fuzz target (`cargo +nightly fuzz run fuzz_stl|fuzz_repair <file>`); add a regression test/corpus fixture **before** closing. Every crash that ships a panic becomes a fuzz seed.
3. `wrong-output` → reproduce with `fettle-bench report <file> --json`; compare against ground truth (volume/watertight/expected geometry); if it's a real repair miss, add to the regression list (corpus or a new fixture) and record a row in the triage sheet ("user file → expected vs actual").
4. Weekly: update the metrics sheet; a failure-rate breach (>5 % non-crash-free sessions or <85 % repair success) triggers a beta.2 build before continuing the clock — the window restarts for re-baselining only if the breach is fixed and users update.
5. Exit review (owner = project maintainer): freeze metrics at end of week 4; compute the table; require 0 open P0 and a written note on every P1; then follow `docs/RELEASE_CHECKLIST.md` to tag **v1.0.0**.

## 6. Timeline (4 weeks)

| Week | Activity |
|---|---|
| 0 (now) | Publish pre-release artifacts via release CI; write beta announcement + check-in template; recruit first 20 |
| 1 | Onboarding, first triage; fix P0s → beta.2 if needed; recruit to 50 by end of week 2 |
| 2 | Weekly check-in #1; triage; add regression fixtures |
| 3 | Weekly check-in #2; fixes; P1 burn-down |
| 4 | Final check-in; compute the table; go/no-go; then tag + publish v1.0.0 |

## 7. What the agent team already measured (pre-beta evidence, not a substitute)

- Automated repro/REPAIR evidence: `fettle-bench all` gates — generated corpus repair 310/310 strict watertight; real Thingi10K sample 199/200 INFO; e2e 310/310; pairs 30/30; round-trip 600/600 + 10/10 3MF.
- Stability: fuzz campaign 360,000 execs across 6 targets, 0 crashes after the `fill_loop` fix (`docs/benchmarks/phase4-fuzz-campaign-run1.md`); 111 workspace tests; UI stress 11/11.
- Performance: 2M-tri viewport 0.62 ms/frame (RTX 3060 Ti); real window 199.7 fps @200 Hz / 60.2 fps @60 Hz; 60 fps on integrated graphics **UNVERIFIED** (no iGPU here).
- Human factors: 28 + 12 automated UX checks pass; the "10 non-technical testers, under 5 minutes" study is **UNVERIFIED** — the beta is where that gets measured (ask in the week-1 check-in: "how long until your first successful repair/export? what confused you?").

## 8. Residual risks the beta must watch

- Windows/macOS artifacts produced by CI only (never run on real Windows/macOS hardware here) — first-run issues expected; ask for OS/GPU in every report.
- macOS unsigned DMG → Gatekeeper right-click-open instructions in the release notes; note the `xattr -dr com.apple.quarantine` line.
- Flatpak GUI status: see `docs/phase4/PHASE4_REPORT.md` residuals — AppImage/tarball are the supported Linux beta packages if the Flatpak GUI is still marked preview.
- 3MF files from slicers with production extensions: tolerant import expected; ask users to attach the file when a 3MF fails.
