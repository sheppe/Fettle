# Phase 4 bounded fuzz campaign — run 1

- Date: 2026-12-17T15:07:07Z (UTC)
- Command: `scripts/fuzz-campaign.sh --execs 60000 --out target/fuzz-campaign-run1`
- Targets (run in parallel): `fuzz_stl`, `fuzz_obj`, `fuzz_ply`, `fuzz_3mf`, `fuzz_fettle`, `fuzz_repair`
- **Total executions: 360,000**; crashes: 0; errors: 0; artifacts: 0; status: **OK**
- Mode: `--execs 60000` per target (`-runs=60000 -print_final_stats=1`, `-artifact_prefix=target/fuzz-campaign-run1/artifacts/<target>_`); `fuzz_repair` exercises STL parse → `fettle_repair::repair_with_options` → in-memory STL + 3MF export.
- Raw logs: `target/fuzz-campaign-run1/logs/<target>.log` (gitignored); per-target hashes below; summary JSON: `docs/benchmarks/phase4-fuzz-campaign-run1.json` (copy of `target/fuzz-campaign-run1/summary.json`).

| Target | Status | Executions | Seconds (libFuzzer) | Artifacts | Log sha256 |
|---|---|---:|---:|---|---|
| `fuzz_stl` | OK | 60,000 | 2 | — | `3b5ad3918fc17bb035798afa3c07918ab40c45f77517c2cdb14edb44a82a98ed` |
| `fuzz_obj` | OK | 60,000 | 2 | — | `52476c2a95245816d7d36ff488460e6ad1ec856eed04aaed64c0c01d4e16b7dd` |
| `fuzz_ply` | OK | 60,000 | 4 | — | `db94a60c9a02a3caa238c08251232a730a77d88022863827af285879802e2ba1` |
| `fuzz_3mf` | OK | 60,000 | 5 | — | `eba8bf420cd2cb3c4f5c2a09df31e65ef6574992b30b68bacfc7e3ae06496d8a` |
| `fuzz_fettle` | OK | 60,000 | 2 | — | `8ee93c722b08403c90eb05aea5885c0852247d7e6a6f23bd9e04d593ad31cd99` |
| `fuzz_repair` | OK | 60,000 | 1 | — | `78e6ac855a59efceeafb805adea25019ec4a0f3afcd71df58abb916848a5ece6` |

## Notes

- All 6 targets built and ran concurrently; wall clock for the bounded run was 6.4 s (builds were warm from the fuzz-smoke smoke test).
- No crash/timeout/leak/OOM artifacts were produced; `scripts/fuzz-campaign.sh` exits 0 on this run and was self-tested to exit 1 with a synthetic `fuzz_stl_crash-fake` artifact (`target/fuzz-campaign-crashselftest`, RC=1, status CRASH).
- `scripts/fuzz-smoke.sh` (`FUZZ_RUNS=2000 FUZZ_MAX_TIME=30`) still passes across all six targets including `fuzz_repair` (exit 0).
- Full default campaign: `make fuzz-campaign FUZZ_MINUTES=60` (or `scripts/fuzz-campaign.sh --minutes 60`); default out dir `target/fuzz-campaign-<UTC timestamp>`.
