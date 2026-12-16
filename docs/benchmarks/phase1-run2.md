# Phase 1 benchmark — run 2 (fix round)

**Date:** 2026-12-16 (UTC)
**Machine:** CachyOS Linux 7.3.8-1-cachyos, x86_64, Intel Core i7-8700K @ 3.70 GHz
(6C/12T), 15.33 GiB RAM, rustc 1.100.1
**JSON:** `docs/benchmarks/phase1-run2.json` (schema `fettle.bench-report/1`)
**Verdict:** PASS — all Phase 0 and Phase 1 gates green after the Round 3 fixes.
**Supersedes:** `phase1-run1.md` / `phase1-run1.json` (run 1 reported the
pre-D9/D10/D11 wording and `post` diagnostics; its numbers are otherwise
unchanged and within noise of run 2).

> The JSON was captured before the fix-round commit, so its `commit` field is
> `c1a85a9` (the Round 2 verification HEAD).

## Round 3 fixes verified in this run

| Item | Change | Evidence |
|---|---|---|
| 1. Zero-count Fixed clauses | Parenthetical sub-clauses (`removed 0 fin/excess triangles`, filled 0 holes) are dropped when zero; partial messages likewise | `cargo test -p fettle-cli --test corpus_scan`: **540 files, 395 Fixed lines, 0 zero-count clauses**; duplicate_shell_001 now `Fixed: resolved 18 non-manifold edges.` |
| 2. D9 advisory counting | `unchanged` entries (thin_walls, disconnected pieces) stay in `issues[]` but are warnings: `result.warnings`; excluded from `issues_found/fixed/remaining`; `issues_found = fixed + partial + unfixed + flagged` | 540/540 arithmetic checks pass; thin plate: `Result: Checked — 1 warning, 0 issues to fix. Mesh is watertight.` (JSON warnings=1, issues_found=0, status checked, exit 0); two disjoint boxes same; bench JSON 0 mismatches across 540 files |
| 3. D10 Result copy | `Partially repaired`/`Could not repair` name remaining categories and drive the watertight clause from the strict `watertight` flag | `real/39160`: `Result: Partially repaired — 4 found, 3 fixed, 1 remaining (self-intersection). Mesh is watertight but not cleanly printable.` `Mesh is NOT watertight.` only when `watertight == false` |
| 4. 39160 JSON honesty | `post` diagnostics are taken from the re-read exported artifact | `real_39160` JSON: `post.self_intersections = 1`, `self_intersections_checked = true`, `result.watertight = true`, `issues_remaining = 1`, `status = partially_repaired` |
| 5. D11 flipped normals | One unit (faces) across FOUND/FIXED/Result; label "flipped face(s)" | `flipped_face_001`: `Found 1 flipped face (warning)` / `Fixed: reoriented 1 face.` / `Result: Repaired — 1 found, 1 fixed, 0 remaining.`; JSON `count=1`, `detail.inconsistent_edges=3` kept; synthetic flipped-face test passes |
| 6. D12 IO error copy | Plain sentences + fix hints; no raw `io error:` / `(os error N)`; corrupt STL says truncated or corrupt | `cannot read /nonexistent/nope.stl: no such file. Check the path and try again.`; `cannot write ...: the folder does not exist. Create it or choose another -o <out>.`; `permission denied. Choose a writable path with -o <out>.`; corrupt STL: `the file is not a valid STL (truncated or corrupt).` (unit + CLI tests) |
| 7. Singular colour | `1 colour` singular in convert and 3MF notes | PLY/3MF with one palette entry: `Colours imported: 1 colour.` and `colours preserved (1 colour)`; 3 colours still plural |
| 8. Simplify failure order | Repair `Result:` prints before `Could not simplify:`; human volume-change rounding documented (1 decimal vs JSON 2) | CLI test asserts `Result:` index < `Could not simplify:` index; README notes rounding |
| 9. D13 3MF tolerance | Missing `[Content_Types].xml` or `_rels/.rels` still imported, with note code `3mf_package_incomplete` and note line; writer still emits valid OPC | Incomplete-zip fixture: stdout `Note: 3MF package is missing [Content_Types].xml or _rels/.rels — imported tolerantly.`; JSON note code present; 3MF sample writer validation unchanged (10/10) |
| 10. README | Notes on stdout; `Checked` documented; repair `-o` does not carry 3MF colours; sample report block; `--json` without `-o` and on failure paths; round-trip denominator 600; CLI vs library perf difference | `README.md` updated |
| 11. Re-run | fmt/clippy/tests/xtask, full bench, e2e, roundtrip, regression | This document |

## Exact commands run

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo xtask layers
cargo build --release --workspace
./target/release/fettle-bench all --corpus corpus --jobs 1 --reps 5 --e2e \
    --json docs/benchmarks/phase1-run2.json
./target/release/fettle-bench roundtrip --corpus corpus --samples corpus/3mf-samples \
    --json docs/benchmarks/phase1-roundtrip-run2.json
python3 scripts/check-bench-regression.py docs/benchmarks/phase1-run2.json docs/benchmarks/phase0-run2.json
```

## Gates

| Gate | Run 2 measured | Run 1 | Baseline run 0 | Threshold | Result |
|---|---|---|---|---|---|
| G1 generated repair (strict exported STL) | **310/310 (100.0%)** | 310/310 | 310/310 | ≥90% | PASS |
| G1 volume error ≤1% | **310/310 (100.0%)** | 310/310 | 310/310 | ≥90% | PASS |
| G1 real Thingi10K (INFO) | **200/200 (100.0%)** | 200/200 | 199/200 | informational | INFO |
| G2 p50 @ ~1M tris end-to-end | **1654.8 ms** (1,002,252 tris) | 1638.5 ms | 1644.0 ms | ≤5000 ms | PASS |
| G2 p50 @ ~2M tris end-to-end | **3373.4 ms** (1,997,568 tris) | 3549.7 ms | — | ≤10000 ms | PASS |
| G2 p50 @ ~5M tris end-to-end | **9081.4 ms** (4,992,300 tris) | 9057.1 ms | 8989.5 ms | ≤30000 ms | PASS |
| G2 p50 @ ~100k tris end-to-end | **130.5 ms** (99,372 tris) | 127.1 ms | — | ≤5000 ms | PASS |
| G3 Merge / Subtract (30 pairs) | **30/30 / 30/30 (100.0%)** | 30/30 / 30/30 | 30/30 / 30/30 | ≥80% each | PASS |
| G4 controls unchanged | **30/30 (100.0%)** | 30/30 | 30/30 | 100% | PASS |
| G4 defects detected pre-repair | **310/310 (100.0%)** | 310/310 | 310/310 | ≥95% | PASS |
| G4 wrong-unit scale flagged | **5/5 (100.0%)** | 5/5 | 5/5 | 100% | PASS |
| P1-B end-to-end CLI pipeline | **310/310 (100.0%)** | 310/310 | — | ≥90% | PASS |
| P1-A round-trip | **600/600 corpus+pair inputs + 10/10 3MF samples** | 540/540 + 10/10 | — | 100% | PASS |

Perf details (D7: STL read + library repair + STL write, jobs=1, 1 warm-up +
5 reps, median; environment recorded in JSON):
- 100k: 130.5 ms (p95 133.1); 1M: 1654.8 ms (p95 1689.7); 2M: 3373.4 ms
  (p95 3555.3, warm-up 3421.5, range 3318.9–3555.3); 5M: 9081.4 ms
  (p95 9423.0). All strictly watertight after round-trip, kernel-valid,
  volume error 1e-9% or better.
- **Perf method note:** `fettle-bench perf` measures the library repair path
  (no default thin-wall check or CLI report). Independent external
  `fettle repair` CLI timing (which includes the default 0.8 mm wall-thickness
  check and full report) was 2M 5346.7 ms / 1M 2507.1 ms / 5M 14317.6 ms in
  Round 2 verification — ~50–58% slower, still 1.9×+ inside the gate
  thresholds (2M ≤10 s, 1M ≤5 s, 5M ≤30 s). Both numbers are honest; the CLI
  path is the user-facing one and passes.

## P1-A — IO

- `fettle-bench roundtrip`: **600/600 (100%)** rewrite/re-read in own format
  (310 generated cases + 30 controls + 200 real + 60 pair inputs), triangle
  equality 600/600, volume delta ≤1e-4 600/600, max relative delta 5.40e-7.
- 10/10 real 3MF samples: triangle counts match expected instanced XML counts
  (6,920 / 5,596 / 192 / 816 / 27,976 / 72,586 / 256,568 / 72 / 12 / 225,154),
  write→read triangle-equal, volume delta ≤1.23e-11, colours preserved 10/10.
- D13: OPC-incomplete packages are tolerated with note code
  `3mf_package_incomplete`; Fettle-written packages always include
  `[Content_Types].xml` and `_rels/.rels` (validated by tester 10/10 strict
  OPC in Round 2).

## P1-B — CLI end-to-end

310/310 (100.0%): repair STL + 3MF, merge with anchor STL + 3MF, subtract
(a − b) STL + 3MF all strict watertight with volume error ≤1%, report JSON
consistent with exported artifacts 310/310. e2e exit 0.

## P1-D — CLI corpus scan (Round 3)

- `cargo test -p fettle-cli --test corpus_scan` (uses `target/release/fettle`,
  scans all 540 local corpus files): **0 zero-count Fixed clauses**, arithmetic
  540/540, Result-line/JSON consistency 540/540, 39160 and flipped_face_001
  spotlight assertions pass. Run time ~20 s.
- Status distribution: generated 265 repaired + 25 flagged + 20 checked
  (disconnected advisory); controls 30 clean; real 163 clean + 11 repaired +
  1 partially_repaired + 25 checked (disconnected advisory).
- Bench-side arithmetic: 0 mismatches across 540 repair records; 47 advisory
  entries excluded from issue counts; 39160 `post.self_intersections=1`.
- Thin walls: thin plate (20×20×0.4 mm) `Found 2 thin-wall areas (warning)…
  Result: Checked — 1 warning, 0 issues to fix. Mesh is watertight. Warning:
  thin walls — thinnest 0.4 mm < 0.8 mm.` exit 0, JSON warnings=1,
  issues_found=0, issues_remaining=0, thin_walls outcome unchanged; 0/30
  control false warnings; `--thickness 0.2` silent.
- Simplify: 5,120-tri icosphere ≥50% reduction, volume ≤1%, strict
  watertight (tests pass); 128-tri `--simplify 0.5` rejected (3.22% volume
  change > 1%), exit 1, repair Result printed before `Could not simplify:`.

## P1-E — Hardening/CI

- fmt check 0; clippy `-D warnings` 0; `cargo test --workspace` all green
  (49 tests incl. 20 s corpus scan); `cargo xtask layers` 8 core crates OK.
- Fuzz smoke unchanged: 4 targets × 20,000 execs, 0 crashes
  (`phase1-fuzz-run1.txt`).
- CI workflow adds `cargo test -p fettle-cli --test corpus_scan` after
  `gen-defects.sh` in the bench job; regression script:
  `check-bench-regression.py phase1-run2.json phase0-run2.json` → PASS
  (0 consistency mismatches, quality counts equal baseline, perf within
  tolerance, e2e 310/310).

## Honesty controls / remaining limits

- JSON `commit` field is `c1a85a9` (pre-commit snapshot); the fix commit
  follows immediately.
- Run 1 claims are superseded by this run for wording/JSON fields; geometry
  numbers are stable within ~1–4% run-to-run variance.
- `fettle repair -o` still drops source colours (only `convert` preserves
  3MF/PLY colours); documented in README.
- PLY has unit tests but no real-corpus independent spot-check (corpus has
  STL/OBJ; tester's Round 2 covered PLY round-trips independently 30/30).
- 3MF incomplete-package tolerance emits a note (not an error) by coordinator
  ruling D13; strict validator still rejects incomplete packages for outputs.
- Fuzz smoke remains a short 20k-exec campaign per parser.
