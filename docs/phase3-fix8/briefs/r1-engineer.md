# R1 brief — @software-engineer — DR8-T2 (repair integrity) + DR8-T3 (deep offer + error path)

Repo: `/home/sheppe/projects/fettle` (branch `main`, HEAD `362807b`, code identical to `c0cdb1f`). Read `docs/phase3-fix8/PLAN.md` and `docs/phase3-fix8/TEAM_LOG.md` first. The researcher is writing `docs/phase3-fix8/RESEARCH.md` in parallel — read it when it exists; it is authoritative for the mechanism.

## The owner report (2026-12-26)
"The deep repair buttons are gone from the UI, and the normal repair on this file fails in like 2 seconds." File: `dragon head 1.stl`. **Scratch copy:** `/home/sheppe/.hermes/cache/scratch/fettle-dragon/dragon_head_1.stl` (25,001,934 B, **500,037 tris**, sha256 `16f71859270dcfb87d82ef3e49bfe604fd0b1e639f0263f55801a115f2fcb253`). Never commit it; never write to `/run/media/...` or `~/.hermes/attachments/`; scratch is pruned after 24 h idle (re-copy from `/run/media/sheppe/Sheppe Storage/3D Objects/dragon head 1.stl` if gone).

## Coordinator baseline (release CLI at `362807b`, current binaries)
- `fettle repair <copy> --json` → **exit 1, 2.09 s**. Fixes: 7 holes filled (13 tris), 3 dup faces removed, 7 non-manifold edges (7 fins removed + 7 holes filled), 7 bowtie vertices separated. `Warning: Kernel rejected repaired mesh: mesh is not closed and manifold`; `Result: Partially repaired — 4 found, 4 fixed, 0 remaining (issues). Mesh is NOT watertight.` JSON: `status=partially_repaired`, `issues_found=4, issues_fixed=4, issues_remaining=0`, `watertight=false`, `kernel_valid=false`, `kernel_status="mesh is not closed and manifold; mesh is edge-watertight but kernel-invalid"`, `post.boundary_edges=0, non_manifold_edges=0, non_manifold_vertices=0, duplicate_faces=0`, **`post.inconsistent_edges=6`**, `inverted_shells=0`; pre `inconsistent_edges=0`. `result.warnings=0` (kernel warning only in top-level `warnings`).
- `fettle repair <copy> --deep --json` → **exit 0, 5.51 s**, `deep={rounds: 2, watertight: true, elapsed_s: 3.465}`, `status=repaired`, `kernel_status="NoError (volume 352046.595020)"`, `post.inconsistent_edges=0`; 1 thin-wall warning (19 areas, 0.01 mm).

## Why it happens (already located — verify, don't assume)
- The normal repair passes introduce winding inconsistency; `flipped_normals` issues are only created when **pre** had `inconsistent_edges/inverted_shells` (`crates/repair/src/lib.rs:941`), so the 6 introduced edges are neither reported nor counted → `remaining=0`, yet `strict_post` false → `status=partially_repaired` (`lib.rs:1460–1490`). Deep round 2 repairs them because round 2's `pre.inconsistent_edges>0` arms the orientation pass (`lib.rs:602, 941`).
- UI: `report_dialog()` → `deep_offer: meta.remaining > 0` (`crates/app/src/lib.rs:2601`); dialog renders `Try deep repair (slower)` only `if d.deep_offer` (`lib.rs:8875–8890`). With `remaining==0` the button vanishes. 500,037 tris > 50,000 → async worker path (`start_async_repair`, report opened when `meta.found > 0`, `lib.rs:3246–3260`).
- `Err`: sync `act_repair` (`lib.rs:2558–2561`) and async worker `Err(raw)` (`lib.rs:3342–3355`) only call `set_status(msg, true)` → no dialog, no deep offer. `RepairMeta` is at `crates/scene/src/engine.rs:87–102`; there is also a status recompute at `engine.rs:320–340` (sets `repaired` when `remaining==0` — check this cannot contradict `partially_repaired`).

## Tickets
### DR8-T2 — Repair integrity (general fix)
- `fettle repair <dragon head> --json` (no `--deep`) → **exit 0, `status=repaired`, `result.watertight=true`, `kernel_valid=true` (`NoError`), `issues_remaining=0`**, about as fast as today (target ≤ 6 s).
- **General, no file special-casing:** after passes that change topology (bowtie split, fin removal, hole fill, dedupe), restore winding consistency (orientation repair) before computing the final diagnostics — whatever the researcher's memo says the mechanism is (patch winding direction; split offset copying faces; propagation). If inconsistency *still* remains after the fix, count it honestly per **D-F8-3**: `flipped_normals` issue (blocking, outcome partial/unfixed) must be present when post `inconsistent_edges>0 || inverted_shells>0`, `issues_found = fixed + partial + unfixed + flagged`, and `status` must not claim `repaired`. Never `issues_remaining: 0` with `watertight: false`.
- Unit tests that would fail on regression: at least one synthetic mesh that today ends `partially_repaired` with `remaining=0` + introduced inconsistent edges (or directly covers the mechanism) → repaired; plus the accounting rule.
- Check no regression on the owner owlbear file: copy `~/.hermes/attachments/Owlbear_Cub_01_32mm.stl` to your scratch BEFORE touching it (never write to attachments); `fettle repair --json` and `--deep --json` → still exit 0/`repaired`/0 remaining with same tri count/volume (1,600,010 tris, volume 4378.0515, deep 3 rounds ~20–26 s section-level timings as before); quick sanity on `corpus/` fixtures via existing tests.

### DR8-T3 — Deep offer + error path (UI)
- **(a) Deep offer (D-F8-1):** `deep_offer = true` whenever the repair did not reach a clean, watertight, kernel-valid result: `remaining > 0` **OR** `!after_watertight` **OR** `status ∈ {partially_repaired, could_not_repair}` **OR** kernel rejected. Implement from `RepairMeta` (add fields if needed, e.g. `kernel_ok`/strict watertight; `report.warnings` carries the kernel rejection text today). Must hold on the sync (≤50k) path (`act_repair` → `report_dialog`), the async path (worker outcome → `report_dialog`: both `open_report` creation condition and the dialog itself), and the deep-report dialog if applicable. Keep: `Try deep repair (slower)` disabled while busy (D-DR-1), busy card above the modal every frame, `Close` does not cancel the job.
- **(b) Error path (D-F8-2):** a repair `Err` on either path must open the repair report dialog for that object: item line = the plain error sentence (capitalized house style — reuse `capitalize(&sentence(e.message))`), `result = "Result: Could not repair — {sentence}"`, **deep offer enabled**, `target_name` set so `Try deep repair (slower)` works from the error state. Omit `Before:`/`After:` lines when metrics are unknown (do NOT show zeros/placeholders). The red status line may also remain. The dialog carries `title = "Repair report — \"{name}\""`. UX is defining exact copy in `docs/phase3-fix8/UX_DELTA.md` in parallel — if it lands before you finish, follow its strings; otherwise use these and note in your report that UX R1 may tune copy.
- Widget/unit tests (`crates/app/tests/`, `crates/scene/tests/` as fits): offer present for partial (dragon-head-like state), could-not, and error states; absent for clean/repaired with no warnings; error path opens the dialog (sync + a worker-path test) and deep can be started from it; existing tests stay green.

## Gates (run yourself, quote output)
`cargo fmt --all --check` · `cargo clippy --workspace --all-targets -- -D warnings` · `cargo test --workspace` · `python3 scripts/check-license-headers.py` · `cargo xtask layers` · `python3 tools/verify/phase4/check_docs.py` (27/27). Build release for your own CLI checks: `cargo build --release -p fettle-cli -p fettle-app` (do not overwrite `tools/verify/**`).

## UI repro on the virtual screen (if you run the app)
`. /home/sheppe/.hermes/cache/scratch/fettle-dragon/desk.sh` → `DISPLAY=:20` (1440×900 XFCE); `./target/release/fettle-app --open /home/sheppe/.hermes/cache/scratch/fettle-dragon/dragon_head_1.stl`. Kill only by exact name: `pkill -x fettle-app` — **never** `pkill -f`.

## Standing orders
**Produce well-written, robust, and SECURE code.** Well-written: idiomatic, consistent with the repo, names say what things are, small cohesive units, no dead code, comments explain why. Robust: validate inputs, handle errors/edge cases/partial failure, no silent failures, clean up, include a test that would fail if the change regressed. SECURE: treat input as hostile, no string-built shell/SQL/HTML, no secrets in code/logs/commits, least privilege, safe defaults, OWASP Top 10, minimal deps.
**Iterate on the code to produce the best possible result.** The first working version is a draft: review your own diff as a hostile reviewer, fix every weakness, re-run tests, review again — repeat until a full pass finds nothing material. Report what each pass changed.

## Rules
- Owned paths: `crates/repair/**`, `crates/scene/**`, `crates/app/**`, `crates/cli/**` (with their tests). Do NOT touch `tools/verify/**` or `docs/**` (tester/UX/writer own them). Commit incrementally with explicit paths; no push. Expected subjects: `fix(repair): …` and `fix(app): …`. An intervening coordinator docs commit is expected; just stack yours.
- Scratch probes go under `/home/sheppe/.hermes/cache/scratch/fettle-dragon/engineer/` (never committed).
- End with:

```
STATUS: DONE | PARTIAL | BLOCKED
SUMMARY: <what changed, root cause in one line, offer predicate as implemented, error-dialog shape>
FILES: <commits (hash + subject), files>
EVIDENCE: <commands + quoted output: dragon CLI before/after, owlbear check, tests, gates>
QUESTIONS: <numbered, with default>
NEXT: <what tester/UX should verify>
```
