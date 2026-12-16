# fettle-ui-harness — independent Phase 3 UI automation harness (tester-owned)

Path-dependency crate on `crates/app` + `egui_kittest` 0.37. It drives the
**real `FettleApp` widgets** by AccessKit/label for the P3-A…E gate checks:
imports files via the app's file-dialog seam, reads status/repair-report text,
exports to a temp dir, hands exported STL/3MF to the independent Python
`check_model.py` / `check_3mf.py`, reads the public `scene_digest()`, runs the
P3-C full workflow script (real clicks/keys/typing), and runs the P3-D stress
matrix.

**Status (Round 1):** skeleton only. `crates/app` does not exist yet, so the
crate is intentionally not built; `tools/verify/phase3/ui_harness_selftest.sh`
checks structure and degrades with `Nothing to check yet: crates/app not built`.

**Round 2 reconciliation checklist** (against `docs/phase3/research.md` +
`docs/phase3/ux.md` + `crates/app` public API):
1. Confirm `egui_kittest` version/API (`Harness::new_ui` vs `Harness::builder()`,
   `.get_by_label`, `.click()`, `.type_text()`, `.key_press()`, snapshot).
2. Confirm how to construct `FettleApp` without an eframe window and call
   `app.ui(ctx)` inside kittest; wgpu viewport must work offscreen/headless.
3. Confirm public accessors promised by CHARTER/engineer: `scene_digest()`
   (canonical scene digest excluding selection? see testplan Q2), file-dialog
   seam path queue, scene triangle count, frame counter/async progress,
   optional `pick_at(x, y) -> Option<Id>`; if absent, use kittest-only path or
   request accessor from engineer (record which).
4. Reconcile widget labels/accessibility names with `docs/phase3/ux.md`; the
   labels in `src/*.rs` and `../phase3/workflow_ui.json` are provisional from
   the CHARTER and are marked `LABEL-RECONCILE(R2)`.
5. Confirm app CLI flags (`--smoke-frames N --screenshot <png>`, perf mode,
   adapter selector) and report JSON schema for `phase3_perf_check.py`.

Run once app lands:
```
cd tools/verify/ui_harness
cargo run --release -- --case workflow --out-dir /tmp/ui_wf \
    --fettle-bin ../../../target/release/fettle \
    --report ../../results/phase3-round2/workflow_ui.json
```
