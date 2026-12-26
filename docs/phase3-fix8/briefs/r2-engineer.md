# R2 brief — @software-engineer — fix UX R2 note N1 (thin-wall status-line formatting, D-F8-13)

Repo `/home/sheppe/projects/fettle`, HEAD `6df7c1d`+ (docs; code still `64be05d`). UX R2 passed (`docs/phase3-fix8/UX_R2_REVIEW.md`, verdict PASS, 0 open P0/P1) with one P2 note to fix now:

## N1 — status-bar thin-wall suffix rounds 0.01 mm to 0 mm
- The status-bar sentence built in `crates/scene/src/engine.rs` uses `fmt_len` (1 decimal → `0.0` → `"0"`) in all three thin-wall suffix sites: **`engine.rs:1137–1139`, `1203–1205`, `1346–1348`** (`" Warning: thin walls — thinnest {} mm < {} mm."`).
- The dialog/CLI result sentence (`crates/repair/src/lib.rs:451–453`) uses `fmt_mm_short` (`repair/lib.rs:370–381`) → `0.01 mm`. So after closing the dragon report the status bar reads `thinnest 0 mm < 0.8 mm` while the dialog/CLI say `0.01 mm`.
- **Fix (D-F8-13):** one shared short-mm formatter for all thin-wall sentences — expose `fmt_mm_short` from `crates/repair` (e.g. `pub fn fmt_mm_short`) or move the helper to a shared crate both `repair` and `scene` already depend on, and use it at the three `engine.rs` sites so **status == dialog == CLI digits**. Check any other engine status/report sentence that prints thin-wall millimetres with `fmt_len`. No other behaviour changes; keep the diff minimal.
- **Test:** add/extend a unit test in `crates/scene` (or existing test module) that builds the thin-wall status sentence for `min_thickness_mm = 0.01`, `threshold = 0.8` and asserts it contains `thinnest 0.01 mm < 0.8 mm` (and same digits as the repair result sentence). Update any existing test that pinned `0 mm`.

## Gates (run and quote)
`cargo fmt --all --check` · `cargo clippy --workspace --all-targets -- -D warnings` · `cargo test --workspace` · `python3 scripts/check-license-headers.py` · `cargo xtask layers` · `python3 tools/verify/phase4/check_docs.py` (27/27). Also rebuild release: `cargo build --release -p fettle-cli -p fettle-app` and show `fettle repair <dragon copy>` + the status suffix is consistent — e.g. CLI result line still `… thinnest 0.01 mm < 0.8 mm.` (CLI unaffected). Dragon copy: `/home/sheppe/.hermes/cache/scratch/fettle-dragon/dragon_head_1.stl`.

## Rules
- Owned paths: `crates/scene/**`, `crates/repair/**`, `crates/cli/**`, `crates/app/**` (minimal). Do not touch `tools/verify/**`, `docs/**`.
- One commit: `fix(scene): use shared short-mm formatter in repair status thin-wall suffix (D-F8-13)` (explicit paths, no push). If your commit is interrupted by a coordinator docs commit, just stack yours.
- Scratch probes under `/home/sheppe/.hermes/cache/scratch/fettle-dragon/engineer/`. Kill the test app only by exact name (`pkill -x fettle-app`); no recursive deletes.
- Standing orders: well-written, robust, secure; iterate on your own diff before reporting.

## Report
```
STATUS: DONE | PARTIAL | BLOCKED
SUMMARY: <what changed + exact digits now shown>
FILES: <commit hash + subject, files>
EVIDENCE: <gates, test output, dragon CLI line>
QUESTIONS: <if any, with default>
NEXT: <what tester should re-check>
```
