# Coordinator reproduction — `fettle-bench all` at `11a5b55` (2026-12-31, clean detached worktree)

Commands (exact CI bench steps):
```
cargo build --release --workspace                                    # build_exit=0, 2m08s
scripts/gen-defects.sh                                              # gen_exit=0
./target/release/fettle-bench all --corpus corpus --jobs 1 --reps 3 --e2e --json ci-bench.json
```
Result: **bench_exit=1**, wall 2m02s (18:10:24 → 18:12:26 UTC).

```
fettle-bench all — corpus corpus — 2026-12-31T18:10:24Z — commit 11a5b55
VERDICT: FAIL
GATE CRITERIA
  G1 Repair watertight       PASS  310/310 (100.0%)   threshold >=90%  (generated defect cases only)
     volume error <=1%       PASS  310/310 (100.0%)   ground-truth cases
     real Thingi10K models   INFO  0/0 (n/a)   (report separately; NOT part of G1)
  G2 Perf p50 @ 1M tris     FAIL  5937.7 ms (1002252 tris; 3 reps + 1 warm-up, end-to-end STL read+repair+write)  threshold <= 5000 ms
  G2 Perf p50 @ 2M tris     FAIL  11737.3 ms (1997568 tris; 3 reps + 1 warm-up, end-to-end STL read+repair+write)  threshold <= 10000 ms
  G2 Perf p50 @ 5M tris     PASS  8841.5 ms (4992300 tris; 3 reps + 1 warm-up, end-to-end STL read+repair+write)  threshold <= 30000 ms
  G3 Booleans (30 pairs)     PASS  merge 30/30 (100.0%), subtract 30/30 (100.0%)  threshold >=80% each
  G4 Honesty                 PASS  controls unchanged 30/30 (100.0%) (PASS), detected 310/310 (100.0%) (PASS), wrong scale flagged 5/5 (100.0%) (PASS)
  P1-B End-to-end pipeline   PASS  310/310 (100.0%)  threshold >=90%
```

Perf table (summary lines):
```
  bucket             reps     median        p95 (?)  note
  100k               reps=3      474.1 ms      476.3 ms  median of 3 reps + 1 warm-up
  1M                 reps=3     5937.7 ms     6006.8 ms
  2M                 reps=3    11737.3 ms    11763.5 ms
  5M                 reps=3     8841.5 ms     9443.7 ms
  G2 Perf  ~100k <=5s (3 reps): PASS | ~1M <=5s: FAIL | ~2M <=10s: FAIL | ~5M <=30s: PASS
```

Pre-fix13 reference (`docs/benchmarks/phase3-perf-run1.md`): 1M p50 2117.6 ms; 2M p50 4169.3 ms; 5M p50 10752.2 ms.
Phase 0 run 2 (`docs/benchmarks/phase0-run2.md`): 100k 131.9 ms; 1M 1644.0 ms; 5M 8989.5 ms (5 reps).

Raw logs + `ci-bench.json` (2.0 MB): `~/.hermes/cache/scratch/fettle-bench-flake/` (scratch — re-create with the commands above).
