# Phase 4 bounded fuzz campaign — run 1

- Date: 2026-12-17T15:22:43Z (UTC)
- Command: `scripts/fuzz-campaign.sh --execs 60000 --out target/fuzz-campaign-run1`
- Targets (run in parallel): `fuzz_stl`, `fuzz_obj`, `fuzz_ply`, `fuzz_3mf`, `fuzz_fettle`, `fuzz_repair`
- **Total executions: 360,000**; crashes: 0; errors: 0; artifacts: 0; status: **OK**
- Mode: `--execs 60000` per target (`-runs=60000 -print_final_stats=1`, `-artifact_prefix=target/fuzz-campaign-run1/artifacts/<target>_`); `fuzz_repair` exercises STL parse → `fettle_repair::repair_with_options` → in-memory STL + 3MF export.
- Raw logs: `target/fuzz-campaign-run1/logs/<target>.log` (gitignored); summary JSON: `docs/benchmarks/phase4-fuzz-campaign-run1.json` (copy of `target/fuzz-campaign-run1/summary.json`).

| Target | Status | Executions | Seconds (libFuzzer) | Artifacts | Log sha256 |
|---|---|---:|---:|---|---|
| `fuzz_stl` | OK | 60,000 | 2 | — | `ab46e3493f7171fbdd3300255097c7701f023a59c7cf86a6dd8344b6538f8ca5` |
| `fuzz_obj` | OK | 60,000 | 2 | — | `fa6930774621a954da66052303c1f65129f62c46a4d6c202e3a394e327ae4bc9` |
| `fuzz_ply` | OK | 60,000 | 4 | — | `924860944d2bae0287deda0897434c4755481c8692a5f62857b594d737a249a3` |
| `fuzz_3mf` | OK | 60,000 | 5 | — | `ab0f900eb2cabd88e29b658586a5be880e9428fac8c089c13a109f8f3787da42` |
| `fuzz_fettle` | OK | 60,000 | 1 | — | `c62330acceb4c4dd5466db36ce8e05d9183db3f11a62c5c489d14d29db9f409e` |
| `fuzz_repair` | OK | 60,000 | 68 | — | `fe567c2ac00ce07a68ef6321da45e00f61b68e984aa0dc0ba96d89f5c669ca6e` |

## Crash found and fixed during the campaign

- The **first** campaign run (`fuzz_repair`, mode `--execs 60000`) found a real crash: 684-byte STL artifact `fuzz_repair_crash-0b66593f1bbc332577610153b66df0eabcf9078a` panicked in `spade::delaunay_core::bulk_load` via `crates/repair/src/fill.rs::fill_loop` — a projected boundary loop with intersecting constraint edges made `ConstrainedDelaunayTriangulation::bulk_load_cdt` panic (`Conflicting edge encountered`). The same run's other 5 targets passed 60,000 executions each; `scripts/fuzz-campaign.sh` correctly exited non-zero (1) and recorded `CRASH` with the artifact.
- **Fix:** `fill_loop` now uses `try_bulk_load_cdt` with a conflict flag, rejects any conflicting constraint or duplicate-projected-point collapse (`cdt.num_vertices() != n`), and returns `None` so callers fall back to `fan_fill` (no panic; hole is left for the normal fallback path).
- **Regression test:** `crates/repair/tests/fuzz_regression.rs::fuzz_repair_crash_regression_no_panic` embeds the 684-byte STL and asserts `repair_with_options` completes without panicking (`cargo test -p fettle-repair --test fuzz_regression` → 1 passed).
- **Re-run after fix** (this record): all 6 targets OK, 60,000 executions each = **360,000 total**, 0 artifacts, exit 0. `fuzz_repair` took 68 s for its 60,000 executions.
- `--minutes` mode also verified: `scripts/fuzz-campaign.sh --minutes 1 --targets fuzz_repair --out target/fuzz-campaign-minutestest` → status OK, 46,559 executions in 61 s, exit 0.
- Crash-detection self-test: with a synthetic `fuzz_stl_crash-fake` artifact pre-seeded, `scripts/fuzz-campaign.sh --execs 20 --targets fuzz_stl --out target/fuzz-campaign-crashselftest` exited 1 with status `CRASH`.

## Notes

- All 6 targets built and ran concurrently; the bounded 360k run took ~68 s wall (dominated by `fuzz_repair`).
- `scripts/fuzz-smoke.sh` (`FUZZ_RUNS=2000 FUZZ_MAX_TIME=30`) passes across all six targets including `fuzz_repair` (exit 0).
- Full default campaign: `make fuzz-campaign FUZZ_MINUTES=60` (or `scripts/fuzz-campaign.sh --minutes 60`); default out dir `target/fuzz-campaign-<UTC timestamp>`.
- Logs for the pre-fix crash run were overwritten by the clean re-run in `target/fuzz-campaign-run1/`; the crash artifact hash and stack are recorded above and the regression fixture lives in `crates/repair/tests/fuzz_regression.rs`.
