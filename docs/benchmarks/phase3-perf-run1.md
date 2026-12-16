# Phase 3 Round 1 — perf, smoke and UI checks

Date: 2026-12-16. Machine: i7-8700K, 15 GiB, KDE KWin Wayland live session.
Build: `cargo build --release -p fettle-app` (`b63d25a` + evidence commit).

## P3-B viewport performance

Command: `./target/release/fettle-app --perf --tris 2000000 --frames 600 --json docs/benchmarks/phase3-perf-run1.json`

- Protocol: offscreen wgpu, no surface/vsync; 2,000,000-triangle UV sphere
  (1,002,001 verts) + grid/bed; one full scene render pass + `queue.submit` +
  `device.poll(wait)` per frame; 1 warm-up frame; 1280×800, `Rgba8Unorm` +
  `Depth32Float`.
- Adapter: **NVIDIA GeForce RTX 3060 Ti**, backend Vulkan, DiscreteGpu, driver
  NVIDIA.
- Result: 600 samples, mean **0.997 ms**, p50 **0.598 ms**, p95 **1.898 ms**,
  max 2.937 ms. Gate mean ≤16.6 ms, p95 ≤20 ms, ≥600 frames → PASS.
  Raw samples in `phase3-perf-run1.json`.
- Independent validator:
  `python3 tools/verify/phase3_perf_check.py --report docs/benchmarks/phase3-perf-run1.json --baseline docs/benchmarks/phase3-perf-llvmpipe-run1.json --json`
  → exit 0 (recomputes stats from raw samples, checks adapter against
  `vulkaninfo`, gates the Vulkan discrete run, records llvmpipe separately).

### llvmpipe CPU baseline (not gated)

Command: `./target/release/fettle-app --perf --tris 2000000 --frames 30 --adapter llvmpipe --json docs/benchmarks/phase3-perf-llvmpipe-run1.json`

- Adapter: **llvmpipe (LLVM 23.1.7, 256 bits)**, Vulkan, Cpu.
- 30 samples: mean **259.546 ms**, p50 258.021 ms, p95 **278.636 ms**, max
  291.719 ms (~3.9 fps). `--adapter llvmpipe` works.

## P3-D real-window smoke (KDE Wayland)

`./target/release/fettle-app --smoke-frames 60 --screenshot <png>`:
3 runs, each exit 0 in ~1–2 s (self-closing), 1280×800 PNG:

| Run | Command | Result |
|---|---|---|
| 1 | `--smoke-frames 60 --screenshot /tmp/fettle-smoke.png` | exit 0, `SMOKE closing after 60 requested frames`, 343,431 bytes; viewport crop 528 colours, luma std 14.4 |
| 2 | `--smoke-frames 60 --screenshot /tmp/fettle-smoke2.png` | exit 0, 343,431 bytes |
| 3 | `--open /tmp/smoke-model.fettle --smoke-frames 60 --screenshot /tmp/fettle-smoke-open.png` | exit 0, 310,395 bytes; box+cylinder visible on grid/bed (screenshot `phase3-smoke-open.png`; viewport crop 257 colours, luma std 28.1) |

The in-app viewport renderer really draws: the `--open` screenshot shows the
20-triangle box and 124-triangle cylinder shaded on the wgpu grid/bed with
origin axes, plus Objects/Properties/status panels and diagnostics
`200 fps | 136 tris | 2 objects`.

## P3-A/C/E checks (Round 1)

- `cargo fmt --all --check`: PASS.
- `cargo clippy --workspace --all-targets -- -D warnings`: PASS (0 warnings).
- `cargo test --workspace`: PASS — 73 Phase 1/2 tests + 21 app tests
  (`ui_basic` 4, `ui_dialogs` 7, `ui_flow` 5, `ui_picking` 4, `ui_workflow` 1).
- `cargo xtask layers`: PASS — `10 core crate(s) checked, no UI dependencies
  (fettle-bench, fettle-cli, fettle-corpusgen, fettle-geom, fettle-io,
  fettle-kernel, fettle-ops, fettle-repair, fettle-scene, xtask)`;
  `fettle-app` is the only UI shell crate and is exempt.
- Phase 2 script battery:
  `python3 tools/verify/phase2_gate_runner.py scripts --cli target/release/fettle`
  → `13/13 scripts OK; checks 289/289; negatives 10/10`.
- Phase 1/2 bench regression (fresh release bench, offline corpus):
  `VERDICT: PASS` (G1 310/310, G2 p50 1M 2117.6 ms / 2M 4169.3 ms / 5M
  10752.2 ms, G3 30/30 + 30/30, G4 30/30 + 310/310 + 5/5, P1-B e2e 310/310);
  `check-bench-regression.py` → `RESULT: PASS`; `fettle-bench roundtrip` →
  600/600 corpus + 10/10 3MF samples.
- Widget workflow test (`ui_workflow`): two broken STLs via dialog seam →
  Repair all → report Close → Merge → Add Cylinder → Subtract → Emboss Fettle →
  Cut z=10 → Export STL + 3MF (both strict) → Save `.fettle`; saved/UI digest
  equals headless `Engine` command sequence; Ctrl+Z undo-all to empty digest,
  Ctrl+Y redo-all to final digest.

## Notes / not yet verified in Round 1

- Integrated-graphics 60 fps clause: UNVERIFIED (no iGPU Vulkan device here).
- Human 10-tester study: not run (deferred to Phase 4 beta, per charter).
- 1M-triangle async boolean UI frame-time (p95 ≤33 ms while running) and
  small-boolean ≤50 ms timing were not measured in this round; the async
  worker/progress/cancel path is implemented (threshold >20,000 tris) and the
  sync path is exercised by tests.
- Gizmo drag is implemented and rendered but only numeric-field transforms and
  grid snap are covered by automated tests this round.
