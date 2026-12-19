# Phase 3.4 — Round 1 preflight: baseline + drop-injection harness

**Baseline:** `a852239` (clean detached worktree `~/.hermes/cache/scratch/fettle-p34-baseline`; main tree has concurrent engineer WIP `crates/app/src/lib.rs` / `tests/phase34.rs` and UX docs edits; untouched by tester).

## 1. Drop injection mechanism (egui 0.37 / egui_kittest 0.37)

- `Harness::input_mut() -> &mut egui::RawInput`; `Harness::step()`/`run()` consume `self.input.take()` per frame.
- **Dropped files:** `RawInput.dropped_files: Vec<Arc<dyn egui::DroppedFile + Send + Sync>>` (egui 0.37 trait handle, **not** `DroppedFile { path: Option<...> }`; `DroppedFile::path(&self) -> &Path`, `bytes(&self) -> Result<Vec<u8>, String>` on native). Harness defines test handle `struct F4Drop(PathBuf)` implementing `egui::DroppedFile`; set `h.input_mut().dropped_files = vec![Arc::new(F4Drop(path))]; h.step();`.
- **Hovered files:** `RawInput.hovered_files: Vec<egui::HoveredFile>` (`HoveredFile { path: Option<PathBuf>, mime: String }`). Single-frame: set before `h.step()`, then inspect `h.output().shapes` with `h.step()` (do not call `h.run()` — can exceed max_steps while hovered).
- **Overlay observation:** overlay is painted with `painter.text`, not AccessKit; scan `h.output().shapes` recursively for `Shape::Text(TextShape)` galley text (`f4_painted_texts`).
- **Real vs context path:** `Harness::builder().build_eframe(...)` calls `eframe::App::ui` → `FettleApp::show()` (real path). Context entry harness uses `build_ui_state(|ui, app| app.ui(ui.ctx()), app)` → `FettleApp::ui(ctx)`.

## 2. Baseline reproduction — KEY DISCREPANCY

Charter root cause says drops reach only `ui(ctx)` via `smoke_step()` and never `show()`. Empirically at `a852239` (see `cases/drop_repro_baseline.json` + `repro_baseline.log`):
- `FettleApp::show()` ends with `self.probe_step(&ctx); self.smoke_step(&ctx);` (`lib.rs:2612-2613`), and `eframe::App::ui` calls `FettleApp::show` (`lib.rs:5608-5611`). So **show() does process drops on baseline**.
- Dropped STL through show(): `Import STL — units` dialog opens (`units_dialog_open=true`), object count 1→1, digest `ed22ba59c7cf8113` unchanged. Same through context entry.
- Dropped OBJ through show(): object count 1→2, digest `ed22ba59c7cf8113→972d726f1d91c796`, status `Imported "repro_drop" — 12 tris (obj).` Same semantics in both entries (`f4_repro_paths_equivalent` OK).
- Real remaining baseline defects: STL drop opens legacy units dialog instead of direct-mm add-to-scene (D3); overlay keys on `dropped_files` so hover shows nothing (D2); project drop falls into import and errors `unsupported format 'file extension .fettle...'` (D3); unsupported error is IO wording not exact D3 copy; no 32-file cap. Engineer still must implement shared handler semantics + hover overlay; the "show never processes drops" premise should be re-checked by coordinator/engineer.

## 3. Harness cases added (`tools/verify/ui_harness/src/fix4.rs`, registered in CASES/dispatch)

Compile-verified against clean baseline `a852239` worktree. All use real `build_eframe` → `show()` path.

| Case | Checks | Baseline result | Gated on engineer |
|---|---|---|---|
| `drop_repro_baseline` | show STL/OBJ reach handler; ctx-entry STL; path equivalence | 4/4 (records discrepancy) | none |
| `drag_drop_import` | Box 1 + dropped STL+OBJ → 3 objects, digest change, no units dialog, STL extents [10,10,10] mm, status last import, never cleared | 1/3 FAIL (0.5s+10s wait) | D1/D3 shared handler direct-mm STL |
| `drag_drop_overlay` | hover 1 → `Drop to import`; 3 → `Drop 3 files to import` (painted shapes); no post-drop flash; Preferences open suppresses overlay; drop while dialog open ignored | 2/6 FAIL (hover copy absent) | D2 hovered_files overlay + dialog suppression |
| `drag_drop_project_open` | clean `.fettle` opens box+cylinder; dirty → `Save changes?` Save/Discard/Cancel, Cancel unchanged, Discard opens; mixed project+2 models → exact `Project opened — 2 dropped model files skipped.`; two projects opens first | 0/5 FAIL (project import error) | D3 project open/dirty guard/mixed note |
| `drag_drop_unsupported` | `foo.xyz` exact error + unchanged; multi unsupported names first/skips rest; 40 files → 32 imported + exact `8 more files ignored (32-file drop limit).`; 32 → no cap note | 0/4 FAIL (wrong copy; no cap) | D3 exact error + 32 cap |

UX copy source: working-tree `docs/phase3/ux.md` §11 (UX Round-1 edits uncommitted, checks 51–56). Cases use exact strings from §11.

## 4. Baseline suite (`a852239`)

- `cargo test --workspace`: **139 passed / 0 failed / 0 ignored** (expect 139).
- `cargo fmt --all --check` exit 0; `cargo clippy --workspace --all-targets -- -D warnings` exit 0.
- License `74/74`; SPDX `74 rs files / 0 missing`; CI `16 checks / 28 pins`; packaging `32 checks`; docs check `26/27` only because detached worktree lacks untracked `corpus/3mf-samples/MANIFEST.md` (main tree has it; 27/27 at 5129b9a).
- Harness group summary (`group/summary.txt`): 17/20 green; `workflow` 0/1, `deep_repair_offer` 1/3, `stress` 9/11 failed only on corpus files absent from worktree (all three green at 5129b9a Phase 3.3 round2 on main corpus; same code).

## 5. Round 2 checklist

After engineer+UX+researcher land: re-run all four fix4 cases + repro equivalence; verify G1 real-path add (count/digest/status/direct mm), G2 hover overlay exact copy + dialog suppression, G3 project dirty guard/mixed note/unsupported copy/32 cap, G4 researcher memo (`docs/phase3-fix4/research.md` exists now in main tree) + user-guide note; full regression suite; write `round2/VERDICT.md`.
