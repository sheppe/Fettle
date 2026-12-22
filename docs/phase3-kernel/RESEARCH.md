# Phase 3.7 Research — P0-C decimation feasibility & A2 chunking probe (2026-12-22)

Probe crate (scratch, not committed): `~/.hermes/cache/scratch/fettle-p37-probe/` — path-deps on repo `fettle-geom`/`fettle-io`/`fettle-repair`, `meshopt = "=0.7.0"`, release build, all numbers below are from actual runs on this machine (12 cores; 15 GiB RAM). Input: `~/.hermes/cache/scratch/fettle-p36/Owlbear_fixed.stl` (sha256 start `ce6ab958…`, 1,680,604 tris, 840,088 welded verts, strict watertight, volume 40,210.7767 mm³).

## A4 — Crate/licence/version verification: PASS

- Chosen crate: **`meshopt` 0.7.0** (published 2026-10-17, crates.io). Repository `github.com/gwihlidal/meshopt-rs` (pushed 2026-12-14, 228 stars, not archived, `actively-developed` badge). Licence **`MIT OR Apache-2.0`** (LICENSE files in crate: LICENSE.MIT, LICENSE.Apache-2.0) — MIT-compatible. MSRV **1.87** (rustc here 1.100.1). 1,547,542 all-time downloads. Feature `generate_bindings` optional (bindgen); default build uses pre-generated bindings.
- It vendors **meshoptimizer v1.3** (`vendor/src/meshoptimizer.h:15` `MESHOPTIMIZER_VERSION 1030`; latest upstream release v1.3, 2026-09-25) and compiles it with `cc` (`build.rs`: 21 C++ files, `-std=c++11`, links `stdc++`). **It is an FFI crate over C++**: our crates still contain no `unsafe` (workspace `unsafe_code = "forbid"` applies to our code only), but it is not pure Rust — flag for the owner's "no unsafe" bar as a dependency-level caveat; the alternative `meshopt-rs` 0.1.2 is a pure-Rust port but last released 2022-11-12 (67k downloads, unmaintained). Third option `meshoptimizer` 0.1.1 (2026-06-26, MIT OR Apache-2.0, MSRV 1.88) is a new high-level binding with only 136 downloads — not recommended. `fast_qec` does **not exist on crates.io** under that name (API query: NOT FOUND) — fallback 1 could not be evaluated within this round's budget.
- Transitive deps: `bitflags 2.13`, `float-cmp 0.10`, `thiserror 2.0` (all compatible with existing lockfile practice).
- Exact API pinned (meshopt-rs 0.7.0, `src/simplify.rs`):
  - `meshopt::simplify(indices: &[u32], vertices: &VertexDataAdapter<'_>, target_count: usize, target_error: f32, options: SimplifyOptions, result_error: Option<&mut f32>) -> Vec<u32>` (src/simplify.rs:83-105).
  - `meshopt::simplify_with_locks(indices, vertices, vertex_lock: &[impl VertexLock], target_count, target_error, options, result_error) -> Vec<u32>` (src/simplify.rs:151-190; implemented via `meshopt_simplifyWithAttributes` with null attributes).
  - `meshopt::simplify_sloppy(indices, vertices, target_count, target_error, result_error) -> Vec<u32>` (src/simplify.rs:410-434; docs: "doesn't preserve mesh topology but is always able to reach target triangle count").
  - `SimplifyOptions` bitflags: `LockBorder, Sparse, ErrorAbsolute, Prune, Regularize, Permissive, RegularizeLight, PreserveFolds, ErrorClamped`; `SimplifyVertex` flags `Lock, Protect, Priority` (u8). `VertexDataAdapter::new(data: &[u8], vertex_stride: usize, position_offset: usize)` (stride 12 for `[f32;3]`, offset 0).
  - **Parameter conventions (verified empirically):** `target_count` is an **index** count = target triangles × 3 (not ×2). With `target_tris = 840,302` and `target_count = 2,520,906`, output was 840,242 tris (50.0 %). Passing target triangles directly (840,302) produced 280,028 tris (16.7 %) — negative control below. `target_error` is **relative to mesh extents** (0.01 = 1 %), unless `ErrorAbsolute` is set; `result_error` returns the achieved relative error.

## A1 — Main probe (owlbear 50 %): FAIL (raw output is NOT strict-watertight)

Protocol: load STL → `weld_exact` (0.49 s incl. parse) → `meshopt::simplify(…, target_count = 2,520,906, target_error = 0.01, SimplifyOptions::None)` → build mesh → `weld_exact` → `strict_watertight(&diagnose(&out))` + volume vs 40,210.7767 mm³.

| Run | out tris | simplify ms | watertight | volume mm³ | vol % | diagnosis |
|---|---|---|---|---|---|---|
| 50 %, error 0.01 | 840,242 | 1481–2982 (varies with load; median ~2.5 s) | **false** | 40,188.2140 | **0.0561 %** (≤1 % ✓) | boundary=0, **nm_edges=387**, **nm_verts=12**, inconsistent=0, degenerate=0, **dup=321**, shells=1 |
| 50 %, error 0.001 | 840,242 | 5285 | false | 40,188.2140 | 0.0561 % | identical output (achieved result_error 0.00012; error limit not binding) |

- Volume is excellent (0.056 % ≪ 1 %) but **strict watertightness fails** because of 387 non-manifold edges + 12 non-manifold vertices + 321 duplicate faces (all boundary=0, degenerate=0, inconsistent=0).
- Root cause verified by structural analysis of the output: 320 of 321 duplicate groups are **opposite-winding coincident face pairs** ("two-sided flaps" created by collapses), 1 same-winding pair, 2 groups of 3. Edge incidence: deg2 = 1,259,588; **deg4 = 386, deg5 = 1**, deg1/deg3 = 0. This is a known upstream limitation, not a config error: meshoptimizer issue **#699 "Simplification produces non manifold edges"** (closed not-planned 2024-06-10) — maintainer zeux: *"there should just not be an assumption that the output of simplification is manifold; the edge collapse algorithms usually don't guarantee this"*. Related open/closed issues #346 (flips), #477, #86. Upstream v1.3 is already the vendored version, so no version bump fixes it.
- **Cleanup attempts (fallback 2) — all FAIL so far:**
  1. Remove one face per duplicate group (naive): leaves boundary=604, nm_edges=370 → worse; repair-from-raw (existing `fettle_repair::cleanup_boolean_output`, 5 rounds, **43.5 s**) ended with nm_edges=11, dup=10, shells=18 — not watertight.
  2. Surgical: drop **both** faces of opposite-winding duplicate pairs (and all faces of groups ≥3): 839,602 tris, volume 40,188.2167 (0.0561 %), **boundary=6, nm_edges=46 (all degree-4, winding-balanced 2+/2−), nm_verts=16, dup=0, shells=2** — not strict watertight. Then `fettle_repair::deep_repair_with_options(validate_with_kernel=false, 5 rounds / 300 s, **26.8 s**)` ended at **nm_edges=11, dup=4, nm_verts=0, shells=13** — still not strict.
  3. Alternative meshopt options on 50 % all leave the same class of defects (raw → after surgical dedupe): `RegularizeLight` 398→50 nm edges; `Regularize` 421→37; `PreserveFolds` 362→47; 3-pass multipass 339→41. None reaches watertight; no option avoids flaps.
- **Secondary fixture (Phase 3.6 guard breaker):** `noisy_grid(18, 0.05, 3)` — `grid_cube(18, 18.0)` with the repo's `hash3` radial perturbation, welded: 3,888 tris, strict watertight, volume 5,845.5023 mm³. meshopt at ratio 0.4 → **watertight=true**, 1,836 tris (stopped at target_error 0.01 before the 1,555 target; 52.8 % reduction), volume 5,850.0720 (**0.078 %**); ratio 0.5 → watertight=true, 1,944 tris, 0.019 %. **meshopt is strictly better than the kernel path on this fixture** (Phase 3.6 kernel broke watertightness at 0.4) — but the owlbear gate fails.

**Controls (all behaved as designed → the probe is not vacuously green):**
- **Control `simplify_sloppy`** (same 50 % target): 836,790 tris, **watertight=false**, nm_edges=31,852, nm_verts=423, dup=16,079, shells=5, 456 ms → probe detects breakage ✓.
- **Negative control A — forgot ×3** (`target_count = 840,302` = target tris): 280,028 tris (16.7 % of input, not 50 %), watertight=false, vol 0.1459 % → obviously wrong result ✓.
- **Negative control B — swapped target/error** (`target_count = 840,302`, `target_error = 2,520,906.0`): identical wrong result (280,028 tris) → ✓.
- **Negative control C — `target_error = 0.5`** (100 % of extents, error limit inactive): identical to the normal 50 % output (840,242 tris, 0.0561 %) — confirms `target_error` only *caps* error and does not change topology quality when slack ✓ (also warns: error is relative, not mm).
- **Negative control D — `target_error = 1e-6`** (0.0001 % of extents): stops early at **1,350,028 tris** (error 6.1e-7) instead of 840,302 → proves error units are relative/extent-scaled and a too-small value silently misses the target ✓.

## A2 — Chunked locked decimation: timing PASS; quality parity equal; strict-watertight FAIL (same as single-shot)

Prototype: spatial partition into K slabs along the longest axis (Y, 64.57 mm) by triangle centroid; each chunk simplifies **only its slab's submesh** with `simplify_with_locks`, with a `Vec<bool>` vertex_lock (`true` = every vertex shared with a triangle outside the slab) so slab boundaries are preserved; chunks are spliced back into one index buffer; 50 % target per slab; `AtomicBool` would be checked between chunk calls.

| K | per-chunk ms | total ms | single-shot ms | ratio | chunked tris / vol % / diag | single-shot tris / vol % / diag |
|---|---|---|---|---|---|---|
| 12 | **57–162** (mean 124.6) | 1535 | 1481 | 1.04× | 840,228 / 0.0557 % / nm_edges=377, nm_verts=12, dup=313 | 840,242 / 0.0561 % / nm_edges=387, nm_verts=12, dup=321 |
| 8 | 173–351 | 2172 | 1543 | 1.41× | 840,230 / 0.0560 % / nm_edges=385, nm_verts=12, dup=319 | 840,242 / 0.0561 % / nm_edges=387, nm_verts=12, dup=321 |

- **Per-chunk cost ceiling:** 0.16 s (K=12) / 0.35 s (K=8) — far under the ~2 s target. An `AtomicBool::load` between chunks gives **cancel latency ≤ one chunk ≈ 0.16 s** (K=12) plus a trivial splice, in principle well under 2 s. Total time is within 1.04× of single-shot at K=12 (1.41× at K=8) — chunking is essentially free here because each slab submesh is ~1/12 of the index buffer (locking border vertices keeps seams watertight by construction).
- **Quality parity:** chunked and single-shot are statistically identical (tris within 14; volume 0.0557 vs 0.0561 %; same defect class: ~377 vs ~387 nm edges, 12 nm verts, ~313 vs 321 dup). **But both fail strict watertightness for the same reason** — chunking with locks does not remove meshopt's flap artifacts; they occur inside slabs too.
- Note: the timing numbers are single-run measurements on a busy 12-core box; repeat for the record. Reproduce with `fettle-p37-probe chunks 12`.

## Verdict

- **A4 PASS** (`meshopt` 0.7.0, MIT OR Apache-2.0, MSRV 1.87, maintained, FFI-over-C++ caveat; pin `=0.7.0`).
- **A1 FAIL** as specified: raw meshopt 50 % is **not strict watertight** (387 nm edges / 12 nm verts / 321 dup faces; volume is fine at 0.056 %, time ~1.5–3 s vs ~250 s old path). Failure is inherent to meshopt's best-effort topology (upstream #699) and affects all tested options and multipass variants.
- **Fallback 1 (fast_qec):** crate not found on crates.io; not probed (budget).
- **Fallback 2 (meshopt + bounded cleanup):** `cleanup_boolean_output` (43.5 s) and surgical dedupe + `deep_repair` (26.8 s) both leave residual non-manifold edges (11 each) / duplicate faces — **not watertight**.
- **Consequence (plainly):** under the P0-C gate the verdict is **FAIL → descope**: Phase 3.7 proceeds with per-op robustness only; **Simplify keeps its honest failure** on the owlbear. Do **not** ship meshopt as the simplify path in this phase: it would either fail the strict guard (same honest error, no gain) or, if the guard were relaxed, return a non-watertight mesh — unacceptable per owner quality bar.
- **Salvage option worth one bounded follow-up probe** (not proven): meshopt is close — after surgical dedupe only 6 boundary edges + 46 degree-4 winding-balanced pinch edges + 16 nm vertices remain on 839,602 tris (~0.006 %). A **targeted pinch-edge repair** (separate the two sheets along each degree-4 edge in a way that survives `diagnose`'s exact weld, or locally delete + fill the 46 pinch neighbourhoods) plus a small boundary fill could plausibly pass strict watertight + ≤1 % volume within ~15 s; needs its own prototype + controls before Phase 1 could rely on it. Until then the honest failure stands.
- **A2 PASS on timing/cancel design** (per-chunk 57–162 ms at K=12, 1.04× total, parity) — reusable if/when a decimator that passes A1 exists (chunking via locked slab submeshes is sound and gives sub-0.2 s cancel latency); not sufficient for quality on its own.

## Phase 1 integration notes (if/when decimation is unblocked)

- Target API wrapper: `Decimator::decimate(&Mesh, target_tris: usize, progress: &dyn Fn(f64), cancel: &AtomicBool) -> Result<Mesh, KernelError>`; inside: build `Vec<u8>` of `[f32;3]` LE bytes + `VertexDataAdapter::new(&bytes, 12, 0)`, indices from `mesh.tris`, `target_index_count = target_tris * 3`, `target_error = 0.01` (relative to extents), `SimplifyOptions::None`, ignore returned indices' unreferenced vertices via `weld_exact`, always `diagnose`/`strict_watertight` + volume ≤1 %, and return honest `Err` otherwise (matches existing `simplify.rs` guard).
- Chunked variant: per-slab submesh + `Vec<bool>` locks (true for vertices shared outside the slab) + `simplify_with_locks`; progress = chunks done / K; check `cancel` between chunks; splice outputs in original vertex index space.
- Do not use `simplify_sloppy` in production; do not pass `target_error` in mm without `SimplifyOptions::ErrorAbsolute`.

## Sources

- crates.io API: `meshopt` 0.7.0 (license MIT OR Apache-2.0, rust_version 1.87, repo gwihlidal/meshopt-rs), `meshopt-rs` 0.1.2, `meshoptimizer` 0.1.1; `fast_qec` NOT FOUND. GitHub API: gwihlidal/meshopt-rs metadata (pushed 2026-12-14, 228 stars); zeux/meshoptimizer latest release v1.3 (2026-09-25); issue #699 + comments (maintainer: "there should just not be an assumption that the output of simplification is manifold", closed not-planned 2024-06-10), issues #346/#477/#86.
- Crate source (unpacked from crates.io): `meshopt-0.7.0/src/simplify.rs` (simplify/simplify_with_locks/simplify_sloppy signatures, SimplifyOptions/SimplifyVertex), `src/utilities.rs:166-229` (VertexDataAdapter), `build.rs`, `Cargo.toml`, `vendor/src/meshoptimizer.h:495-520,580` (docs: topology best-effort, target_index_count, target_error relative; `MESHOPTIMIZER_VERSION 1030`).
- Probe outputs: `~/.hermes/cache/scratch/fettle-p37-probe/target/release/fettle-p37-probe` modes `a1`, `control`, `neg`, `secondary`, `chunks 12|8`, `analyze`, `analyze2`, `variants`, `dedupe_pairs`, `cleanup`, `deepclean 5` (quoted inline above); repo code: `crates/repair/src/simplify.rs` (hash3/noisy_grid lines 158-178; simplify_ratio), `crates/geom/src/diagnose.rs` (strict_watertight lines 63-72), `crates/repair/src/lib.rs:257-270` (cleanup_boolean_output), `crates/repair/src/deep.rs:282-287`.
