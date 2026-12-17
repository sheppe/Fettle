# Fettle v1.0 Release Checklist

Run from the repo root on the release commit. Items marked **[auto]** are covered by `make release-check` / CI; the rest are manual or CI-on-GitHub. Precondition: `docs/phase4/BETA_PLAN.md` exit gate closed (≥95 % crash-free sessions, ≥85 % repair success measured, 0 open P0; P1 notes written).

## 0. Before anything: repository identity

- [ ] Replace the placeholder repository URL `https://github.com/fettle/Fettle` with the real GitHub repository URL everywhere a repo URL appears: `Cargo.toml` (`workspace.package.repository`), `dist-workspace.toml` (if present), `packaging/flatpak/org.fettle.Fettle.metainfo.xml` (`<url type="homepage">`), release workflow/notes references, `README.md` links, `CONTRIBUTING.md`/`SECURITY.md`.
- [ ] Push to GitHub with Actions enabled; secrets for signing are **not** required (macOS is unsigned by policy).

## 1. Code & quality gates

- [ ] **[auto]** `make release-check` exits 0 on the release commit (fmt-check, clippy `-D warnings`, `xtask layers`, SPDX license headers, workspace tests ≥111).
- [ ] CI green on all three OSes (`lint-test` × ubuntu/windows/macos), `bench` job, `fuzz-smoke` job on the release commit — links to the green run recorded in the release notes PR/issue.
- [ ] **[auto local]** `make bench-check` PASS (`fettle-bench all --corpus corpus --jobs 1 --reps 3 --e2e` + `scripts/check-bench-regression.py`); save the JSON under `docs/benchmarks/`.
- [ ] Fuzz: `scripts/fuzz-campaign.sh --minutes 60` (ideally overnight) → 0 crashes; record the summary in `docs/benchmarks/`; `scripts/fuzz-smoke.sh` exit 0. Any crash fixed with a regression test.
- [ ] UI: `make ui-workflow` passes; `fettle-ui-harness` cases `camera_nav`, `nav_presets`, `picking`, `gizmo_drag`, `workflow` pass on the release build.
- [ ] Hostile/robustness: `cargo test -p fettle-io --test mutation_smoke`, `cargo test -p fettle-cli --test corpus_scan` pass.
- [ ] `tools/verify/phase4/check_docs.py` / `check_ci.py` / `check_packaging.py` / `check_spdx.py` all PASS.

## 2. Version & notes

- [ ] Version bump procedure when going 0.1.0 → 1.0.0: `Cargo.toml` `[workspace.package] version`, `docs/phase3/ux.md` About copy (`Version 0.1.0` → `1.0.0`) + widget test, `README`/user guide/`CHANGELOG.md`/`docs/releases/v1.0.0.md`; `cargo test --workspace` re-run. *(For the first beta keep 0.1.0 and label the release "0.1.0 beta (pre-release)".)*
- [ ] `CHANGELOG.md`: move `[Unreleased]` items under `## [1.0.0] - YYYY-MM-DD` (Keep a Changelog format, link refs at the bottom).
- [ ] `docs/releases/v1.0.0.md` finalised: highlights, install per platform, known limits/residuals (unsigned macOS DMG, iGPU clause if still unmeasured, any open P1 notes), checksums pointer.
- [ ] README/docs accurate for the shipped build (screenshots current, navigation presets table matches, links resolve).

## 3. Build artifacts (release workflow on tag, or local for Linux)

- [ ] Tag `v1.0.0` (annotated) pushed → `.github/workflows/release.yml` runs.
- [ ] Linux: `fettle-<ver>-x86_64-unknown-linux-gnu.tar.gz` + `.sha256`; `Fettle-<ver>-x86_64.AppImage` + `.sha256`; Flatpak build (`make package-flatpak`) status recorded (GUI status per the phase-4 report — if still preview, say so in the release notes).
- [ ] Windows: `fettle-<ver>-x86_64-pc-windows-msvc.zip` (+sha256), `fettle-<ver>-x86_64-pc-windows-msvc.msi` (WiX v7, +sha256) — verify on a Windows machine if possible.
- [ ] macOS: `Fettle-<ver>-x86_64.dmg`, `Fettle-<ver>-aarch64.dmg` (+sha256), unsigned; Gatekeeper note in release notes (`xattr -dr com.apple.quarantine /Applications/Fettle.app` after drag-in).
- [ ] `SHA256SUMS` file generated from all artifacts and attached to the release.
- [ ] Local artifact smoke (Linux): tarball extracted → `fettle-app --version`, `fettle --version`; AppImage `--version` + `--smoke-frames 20 --screenshot`; `flatpak run org.fettle.Fettle --version` (and GUI smoke if supported); all exit 0, PNG non-blank.

## 4. Publish

- [ ] GitHub Release `v1.0.0` created from the tag with `docs/releases/v1.0.0.md` body + all artifacts + `SHA256SUMS`; pre-release flag off.
- [ ] Download each attached artifact once from the release page and verify its sha256 matches `SHA256SUMS` (release integrity check).
- [ ] Announcement: beta participants + communities (same channels as recruitment); link to release notes and the issue tracker.

## 5. After publish

- [ ] Close/milestone the beta issues; label anything deferred as `post-v1` (Phase 5 candidates).
- [ ] Watch the first week of crash reports; if a P0 appears, publish `v1.0.1` following §1–§4 (patch release, same checklist minus the beta gate).
- [ ] Archive the beta metrics sheet and triage notes under `docs/phase4/beta-results/` (or a linked doc) so the gate evidence is durable.
