# Phase 4 — Hardening & release: Independent Verification Findings

**Verifier:** @application-tester · **Build verified:** HEAD `993721f`
(`23b501e` fuzz/SPDX · `e3442ea` CI/packaging/community · `9d751cd` fill_loop
crash fix · `5f67cf1` macOS workflow fix · `6f42f64` Flatpak 26.08 · UX docs
`e217d7e`/`ff60932` · coordinator docs `586d879`/`993721f`).
**Evidence:** `tools/verify/results/phase4/` (Round 1) and
`tools/verify/results/phase4/round2/` (final re-run). **Independent tools:**
`tools/verify/phase4/{check_spdx,check_ci,check_packaging,check_docs}.py`
(own implementations; exit 0 pass/1 fail; JSON outputs).

## Gate verdicts (tester)

| Gate | Verdict |
|---|---|
| **P4-A Fuzzing & stability** | **PASS** |
| **P4-B CI & packaging** | **PASS** (local re-derivation; Windows/macOS/GitHub-Actions artifacts remain UNVERIFIED residuals by design) |
| **P4-C Docs & community** | **PASS** (all automated checks 27/27 + cold CLI walkthrough; 3 minor non-blocking doc nits listed below) |
| **P4-D Beta & release kit** | **PASS** (kit complete; beta field gate remains OPEN / human-owned) |

**Overall Phase 4 statement:** all agent-verifiable gates P4-A…D pass on
independent re-derivation at `993721f`; the **human beta field gate remains
OPEN** (50 users, ≥95% crash-free sessions, ≥85% measured repair success,
0 P0 data-loss bugs) and v1.0 tag/publish is human-owned. Windows/macOS builds
and GitHub Actions runs are UNVERIFIED here by design.

---

## P4-A — Fuzzing & stability (PASS)

| Item | Result | Evidence |
|---|---|---|
| `fuzz_repair` exercises STL parse → repair → export | PASS — `fettle_io::stl::read_ex(data)` → `fettle_repair::repair_with_options(&mesh, &opts)` → `fettle_io::stl::write_binary` + `fettle_io::threemf::write` (no-op check: real API calls, size cap 256 KiB / 20k tris) | `fuzz/fuzz_targets/fuzz_repair.rs` |
| Crash found in Round 1 fixed | PASS — `fill_loop` now uses non-panicking `try_bulk_load_cdt` with conflict flag + `cdt.num_vertices() != n` rejection → `fan_fill` fallback (`crates/repair/src/fill.rs`, commit `9d751cd`); artifact re-run `cargo +nightly fuzz run fuzz_repair tools/verify/results/phase4/fuzz_repair_crash.input -- -runs=1` → **exit 0, "Executed … in 6 ms", no panic** | `round2/fuzz_crash_artifact_rerun.log`; artifact sha256 `4c9e3147…` |
| Regression test embeds crash STL | PASS — `crates/repair/tests/fuzz_regression.rs` embeds 684-byte crash STL hex, decodes, parses, runs repair, asserts non-empty mesh; `cargo test -p fettle-repair --test fuzz_regression` → **1 passed** | `round2/fuzz_regression_test.log` |
| `fuzz-smoke.sh` (6 targets, 2000 runs / 30 s) | PASS — **exit 0**, all 6 targets done: stl 2000, obj 2000, ply 2152, 3mf 2000, fettle 2000, repair 2196 execs, no crash/FAIL lines | `round2/fuzz_smoke.txt` |
| Independent campaign (tester) | PASS — `scripts/fuzz-campaign.sh --execs 30000 --out round2/fuzz_campaign` → **exit 0, 180,000 total execs, 6/6 OK, 0 artifacts**, summary.md/json + per-target logs/meta present (`fuzz_repair` 46 s) | `round2/fuzz_campaign.log`, `round2/fuzz_campaign/{summary.json,summary.md,logs,meta,artifacts}` |
| Engineer campaign record | PASS — `docs/benchmarks/phase4-fuzz-campaign-run1.{md,json}` totals **360,000 execs, 0 crashes/errors/artifacts, status OK**, per-target 60,000 each; 6/6 logs exist at recorded `target/fuzz-campaign-run1/logs/<t>.log` and **all log sha256 match** the record; record honestly documents the first-run `fuzz_repair` crash + fix + regression + clean re-run | record JSON + Round-2 hash check |
| `mutation_smoke` | PASS — `cargo test -p fettle-io --test mutation_smoke` → 1 passed (`parsers_survive_deterministic_mutations`), exit 0 | `round2/mutation_smoke.log` |
| Workspace tests | PASS — `cargo test --workspace` via `make release-check` exit 0; **111 tests** (`cargo test --workspace -- --list` count) | `round2/release_check.log` |

**Defect found & closed:** Round-1 independent `fuzz-smoke.sh` triggered
`fuzz_repair` panic `spade … bulk_load.rs:201 Conflicting edge encountered:
[0, 0]` from `fill_loop` after 1,436 execs (artifact saved at
`results/phase4/fuzz_repair_crash.input`). Fixed at `9d751cd`; independent
artifact re-run and regression test now clean.

---

## P4-B — CI & packaging (PASS, local scope)

| Item | Result | Evidence |
|---|---|---|
| CI checker (`check_ci.py`) | **PASS 16/16** (PyYAML): `ci.yml` 3-OS matrix (`ubuntu-latest`, `windows-latest`, `macos-latest`), fmt-check, clippy `-D warnings`, `cargo test`, `xtask layers`, license check; bench job runs `fettle-bench all` + `check-bench-regression.py` + corpus_scan + mutation_smoke; fuzz-smoke job runs `fuzz-smoke.sh`; `release.yml` exists and triggers on `v*` tags; **28 action pins**, all pinned (checkout v4, dtolnay rust-toolchain stable/nightly, Swatinem/rust-cache v2, upload-artifact v4, cache v4; no @master/unpinned) | `round2/ci.json`, `round2/ci.log` |
| `make release-check` | **PASS exit 0** — fmt-check, clippy, layers, license, tests (111); log ends doc-tests ok | `round2/release_check.log` |
| Extra CI-equivalents | PASS — `cargo test -p fettle-cli --test corpus_scan` (1 test passed, 21.0 s); `scripts/check-license-headers.py` → 68/68 files, license Cargo MIT, LICENSE MIT | `round2/corpus_scan.log`, `round2/license_check.log` |
| SPDX checker (`check_spdx.py`) | **PASS** — 68 `.rs` files under crates/xtask/fuzz (target excluded) all have `// SPDX-License-Identifier: MIT` in first 2 lines; workspace license MIT; LICENSE MIT; 0 missing | `round2/spdx.json` |
| Packaging checker (`check_packaging.py`) | **PASS 32/32** — `dist-workspace.toml` parses (targets x86_64-unknown-linux-gnu, x86_64-pc-windows-msvc, x86_64-apple-darwin, aarch64-apple-darwin); Linux desktop file keys valid (`Type=Application`, `Name`, `Exec=fettle-app` no `%F/%U`, `Icon=org.fettle.Fettle`, `Categories`, `Terminal=false`); Flatpak YAML parses id `org.fettle.Fettle`, runtime/SDK present, finish-args `--socket=wayland` + `--device=dri`; module installs `fettle-app`; metainfo XML well-formed id/name/summary/launchable desktop-id; icons svg + 256/512/1024 square ≥ sizes; Windows WiX file exists; macOS Info.plist parses CFBundleIdentifier org.fettle.Fettle + CFBundleExecutable; `bash -n` all scripts/packaging sh | `round2/packaging.json` |
| `cargo dist plan --tag v0.1.0` | **PASS exit 0** — `target/tools/cargo-dist/dist plan` announces v0.1.0, lists fettle-app/fettle-cli packages, tar.xz/zip installers, checksums, installer sh/ps1, source tar.gz | `round2/dist_plan.txt` |
| Desktop / AppStream validation | PASS — `desktop-file-validate packaging/linux/org.fettle.Fettle.desktop` exit 0; `appstreamcli validate --no-net packaging/flatpak/org.fettle.Fettle.metainfo.xml` exit 0 “Validation was successful: infos: 1, pedantic: 1” | `round2/desktop_validate.txt`, `round2/appstream_validate.txt` |
| Tarball | PASS — `dist/fettle-0.1.0-x86_64-unknown-linux-gnu.tar.gz` (80,922,079 B) + `.tar.gz.sha256` `sha256sum -c` **OK** (sha256 `4b0a5acb7b868544dcb27bf2c34d120eff45e3d17b594d0c9df4c891acbf191a`); extracted binaries report `fettle 0.1.0`, `fettle-app 0.1.0`; `make dist DIST_DIR=target/p4_test_dist` also verified (creates valid checksum) | `round2/artifacts.txt` |
| AppImage | PASS — `dist/Fettle-0.1.0-x86_64.AppImage` (59,755,000 B) matches `.sha256` (`867a0ded…`, `sha256sum -c` OK); `--appimage-extract-and-run --version` → exit 0 `fettle-app 0.1.0`; `--smoke-frames 20 --screenshot` → **exit 0**, PNG 1280×800, luma variance **198.33**, 164 sampled colours (channel mean/std RGB [24.99,26.97,30.34]/[14.29,14.09,14.62]) | `round2/appimage.png`, `round2/appimage_version.txt`, `round2/appimage_smoke.log`, `round2/artifact_png_stats.json`, `round2/artifact_screenshots.json` |
| Flatpak | PASS — installed `org.fettle.Fettle` Version **0.1.0**, Runtime **org.freedesktop.Platform/x86_64/26.08**, Sdk 26.08; `flatpak run org.fettle.Fettle --version` → **exit 0 `fettle-app 0.1.0`**; `flatpak run --command=fettle org.fettle.Fettle --version` → **exit 0 `fettle 0.1.0`**; GUI smoke `--open boxcyl.fettle --smoke-frames 20 --screenshot` → **exit 0** (`SMOKE closing after 20 requested frames`), PNG 1280×800 non-blank luma variance **467.64**, 186 colours (RGB std [21.08,21.55,22.87]) | `round2/flatpak_version.txt`, `round2/flatpak_cli_version.txt`, `round2/flatpak_smoke.log`, `round2/flatpak.png` |
| Bench regression gate | PASS (fresh Round 2) — `fettle-bench all --corpus corpus --jobs 1 --reps 3 --e2e` gates all true; `check-bench-regression.py` **RESULT: PASS**: G1 310/310, real 200/200, controls 30/30, detection 310/310, wrong-unit 5/5, pairs 30/30, e2e 310/310; p50 100k? 1M **1666.2**, 2M **3219.7**, 5M **8815.6** ms | `round2/bench.json`, `round2/bench_regression.txt` |

**UNVERIFIED residuals (by design):** Windows MSI/zip build and runtime test,
macOS unsigned DMG build/run, actual GitHub Actions runs on GitHub-hosted
runners (no remote/runners here) — configs/scripts exist, parse, and checkers
pass; only local Linux artifacts are executed here.

---

## P4-C — Docs & community (PASS; minor doc nits)

| Item | Result | Evidence |
|---|---|---|
| Docs checker (`check_docs.py`) | **PASS 27/27** — required docs exist (README, user-guide, development, CHANGELOG, release notes); all relative markdown links resolve (`83` checked); every `make <target>` in README/UG/dev exists; referenced files exist; no TODO/TBD/FIXME; community files CONTRIBUTING, CODE_OF_CONDUCT (Contributor Covenant), SECURITY, PR template, bug/feature/config issue templates present; bug YAML parses with crash `Did Fettle crash?` Yes/No dropdown + `Repair outcome` dropdown; CHANGELOG `[Unreleased]` + `[0.1.0]`; README hero image exists; BETA_PLAN states ≥95% crash-free, ≥85% repair success, P0 data-loss, no telemetry; RELEASE_CHECKLIST + release notes exist | `round2/docs.json`, `round2/docs.log` |
| Cold CLI walkthrough | PASS — `fettle repair broken.stl -o fixed.stl --json report.json` exit 0 (`Result: Repaired — 2 found, 2 fixed, 0 remaining. Mesh is watertight.`); `fettle combine body.stl hole.stl --op subtract -o cut.stl` exit 0; `fettle convert broken.stl -o model.3mf` exit 0; `fettle run tools/verify/phase2/scripts/full_workflow.json -o out --font-dir /usr/share/fonts/TTF` exit 0 (`12 commands, 0 errors`); `make help`/`make release-check` exit 0; `fettle-app --open boxcyl.fettle --fps-probe 20 --stats …` exit 0 (`framestats: adapter="NVIDIA GeForce RTX 3060 Ti" backend=Vulkan 20 frames 0.1s 168.1 fps \| interval p50 5.1 p95 30.1 max 30.1 ms \| ui p50 0.38 ms \| submit p50 0.15 ms`) | `round2/docs_qa_cli.txt` |
| UI labels vs `docs/phase3/ux.md` | PASS — README quick-start/worked-example/user-guide labels (`Import`, `Import STL — units`, `Repair now`, `Repair report — "{name}"`, `Close`, `Add Cylinder`, `Combine ▸ Subtract`, `File ▸ Export…`, `Export`, `Warning: the model is not watertight — slicers may fail or produce bad prints.`, `Repair first`/`Export anyway`/`Cancel`, Preferences presets/hints, Workspace labels, hover hints) match ux.md; no broken UI labels found in walkthrough | `docs/user-guide.md`, `docs/phase3/ux.md` |

**Docs QA mismatches found (minor, non-gate; fix before v1.0 publish):**
1. `.github/ISSUE_TEMPLATE/bug_report.yml:76` says `repair-report JSON (fettle report --json)` — CLI has no `report` subcommand (`fettle report` → `error: unknown command 'report'`; use `fettle repair <file> --json report.json`).
2. `docs/user-guide.md:216` describes `fettle.repair-report/1` with top-level `status`/counts and `result.issues`; actual JSON has `result.status`, `result.issues_found/…_fixed/…_remaining/warnings` and a top-level `issues` list.
3. `docs/releases/v1.0.0.md:22` says the Flatpak manifest uses freedesktop runtime **24.08** and is a preview; actual manifest/installed runtime is **org.freedesktop.Platform/x86_64/26.08** and Flatpak `--version` + GUI smoke pass. `README.md:32` and `docs/user-guide.md:11` still call Flatpak “preview” (status wording only).

---

## P4-D — Beta & release kit (PASS; beta gate human-owned OPEN)

| Item | Result | Evidence |
|---|---|---|
| `docs/phase4/BETA_PLAN.md` | PASS — 50 users recruited from 3D-printing communities; session definition (participant × build × OS × calendar week; weekly check-in); metrics match PLAN: crash-free sessions **≥95%** (zero-crash sessions ÷ valid sessions), repair success **≥85%** measured (developer-confirmed with attached file, not vibes), **0 open P0** (data-loss/security/unrecoverable crash) at tag; voluntary issue-form reports only; **no telemetry/accounts/cloud**; triage labels/priorities, 4-week timeline, exit review owner | `docs/phase4/BETA_PLAN.md` |
| `docs/RELEASE_CHECKLIST.md` | PASS — §0 repository URL replacement (placeholder `fettle/Fettle` at verification; now `https://github.com/sheppe/Fettle`) (Cargo.toml/dist-workspace/metainfo/release/README/CONTRIBUTING/SECURITY), quality gates (release-check, 3-OS CI, bench, fuzz campaign, UI workflow, mutation/corpus, my 4 checkers), version/notes procedure, artifacts/checksums/SHA256SUMS, tag `v1.0.0`, publish + post-publish checks | `docs/RELEASE_CHECKLIST.md` |
| `docs/releases/v1.0.0.md` + `CHANGELOG.md` | PASS — draft v1.0.0 notes with status draft, install per platform, fixed list, known limits/residuals; CHANGELOG `[Unreleased]` + `[0.1.0]` (2026-12-17); note Flatpak runtime line stale (see P4-C mismatch 3) | files + `round2/docs.json` |
| Issue templates | PASS — bug form parses YAML, fields include crash Yes/No dropdown (`id: crashed`) and repair-outcome dropdown (`id: repair-outcome`: Repaired fully / partially / No issues found / Wrong output / Not applicable); config.yml and feature_request.yml parse | `round2/docs.json` |
| No telemetry | PASS — `grep -rn "analytics\|telemetry" crates/app/src crates/cli/src` → **no matches** (exit 0 empty); D5 sustained | command output in Round-2 log / `release_check` context |
| `make release-check` | PASS — exit 0 (fmt-check, lint, layers, license, 111 tests) | `round2/release_check.log` |
| Beta/release dry-run on built artifacts | PASS — tarball extracted binaries `--version` 0.1.0; AppImage `--version` + smoke exit 0 non-blank PNG; Flatpak app+CLI `--version` 0.1.0 + GUI smoke exit 0 non-blank PNG; CLI repair/combine/convert/run commands from docs exit 0; bench regression gate PASS; no P0/P1 defects remain from Round 1 (fuzz crash + Flatpak failure fixed and re-verified) | `round2/artifacts.txt`, `round2/docs_qa_cli.txt`, `round2/bench_regression.txt` |

**Residuals / UNVERIFIED (by design, not gate claims):**
- Windows MSI/zip build and macOS unsigned DMG build/run — configs/scripts exist (`packaging/windows/wix/main.wxs`, `packaging/macos/Info.plist`, `scripts/build-dmg.sh`, release workflow) and pass static checks, but not buildable/testable on this Linux box.
- GitHub Actions workflow runs on ubuntu/windows/macos runners — no GitHub remote/runners/credentials here; local CI-equivalence is green.
- Human beta field trial (50 users, ≥95% crash-free sessions, ≥85% measured repair success, 0 P0) — **OPEN / human-owned**; v1.0 tag and publish are deferred until the beta gate closes (version stays 0.1.0).
- iGPU 60 fps clause and human usability study (Phase 3 residuals) remain UNVERIFIED.
- Flatpak build requires `org.freedesktop.Sdk/x86_64/26.08` on a fresh builder (host has it installed; runtime 26.08 glibc 2.44 matches host-built binaries).
- Placeholder repository URL (`fettle/Fettle`) remained in configs at verification time; resolved before publication — repository URL is now `https://github.com/sheppe/Fettle` (checklist §0 marked done).
- Minor docs copy nits in P4-C above; three Flatpak “preview/24.08” references should be updated to 26.08 in a follow-up.

## Discrepancies vs engineer/UX/coordinator claims

| Item | Claim | Independent result | Status |
|---|---|---|---|
| `fuzz_repair` crash | Round-1 engineer campaign initially 0 crashes | Tester Round 1 found real crash (artifact saved); engineer fixed `fill_loop` (`9d751cd`) + regression test; Round 2 clean | **Resolved** |
| Campaign totals | 360,000 execs / 0 crashes, logs exist | JSON totals 360,000, 0 artifacts, logs present + sha256 match; own independent campaign 180,000 / 0 artifacts | **Verified** |
| Flatpak | Engineer reported GUI smoke exit 0 on 26.08 | Verified: runtime 26.08, app `fettle-app 0.1.0` exit 0, CLI `fettle 0.1.0` exit 0, GUI smoke exit 0 + 1280×800 luma variance 467.64 | **Verified** (Round-1 glibc 24.08 failure fixed) |
| Tarball checksum | Make dist creates `.sha256` | `dist/*.tar.gz.sha256` exists and `sha256sum -c` OK; `make dist` into temp dir also OK | **Verified** (Round-1 missing checksum fixed) |
| Docs checker | links/community/BETA/RELEASE all resolve | 27/27 PASS incl. new BETA_PLAN/RELEASE_CHECKLIST/community links | **Verified** |
| `camera_nav` count | Engineer earlier reported 25/25 | Our harness has 26 checks (added active-Diagnostics check); all 26 pass | Matches (superset) |
| Copy nits | Docs guide claims clean walkthrough | 3 minor docs mismatches listed in P4-C (`fettle report` template command, repair JSON field prose, Flatpak 24.08/preview line) | **Open P2 doc nits** |

## Final verdicts

- **P4-A: PASS** — fuzz crash fixed + regression test, fuzz-smoke exit 0, 360k engineer campaign + 180k tester campaign 0 artifacts, mutation smoke, 111 tests.
- **P4-B: PASS** (local) — CI + packaging checkers pass, release-check 111 tests, bench gate PASS, tarball/AppImage/Flatpak built, checksummed, versioned and smoke-tested locally; Windows/macOS/GitHub Actions residual UNVERIFIED by design.
- **P4-C: PASS** — docs/community/checkers 27/27, cold CLI/UI label walkthrough clean; 3 minor P2 doc copy nits listed for follow-up.
- **P4-D: PASS** — BETA_PLAN, RELEASE_CHECKLIST, release notes, issue templates, no-telemetry, release-check, artifact dry-run verified; beta field gate stays **OPEN (human-owned)**.

**Phase 4 state: AGENT-VERIFIED PASS (P4-A…D) at `993721f`; human beta gate OPEN; v1.0 tag/publish not done and not claimed.**
