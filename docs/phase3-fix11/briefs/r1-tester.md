# R1 brief — @application-tester — DR11-T3 independent verification (dialog buttons never clipped)

Repo `/home/sheppe/projects/fettle`, branch `main`, **HEAD `40e4a01`** (confirm). Read `docs/phase3-fix11/PLAN.md` + `TEAM_LOG.md` (rulings **D-F11-1…5**, DoD). Deliverables: **`docs/phase3-fix11/VERIFICATION.md`** (skeleton first, patch as you go — no PENDING cells at the end) + evidence under **`tools/verify/results/phase3-fix11/{baseline,after}/`**. You own `tools/verify/**`. @software-engineer implements DR11-T2 in `crates/app/**` in parallel; @ux-designer writes `docs/phase3-fix11/UX_DELTA.md` (normative numbers — read it before finalising after-fix assertions; baseline doesn't depend on it).

## Owner report (screenshot `gate-garden-shell.png`, Import STL — units)
"Dialogue boxes aren't quite big enough to fit the buttons in some cases and it cuts off the buttons."

## Coordinator read at `40e4a01` (`crates/app/src/lib.rs`)
- `show_dialog` (`7978–9235`): `ScrollArea::vertical().max_height(max_h.max(120))` (`8047–8057`) wraps the body **including the action row** for every dialog except Keyboard shortcuts and Repair report (footers outside scroll `9186–9232`). `max_h = (content_h*0.7).clamp(200,520)` (`8007`); `modal.area.default_size((width, max_h+96)).sizing_pass(layout_changed)` (`8030–8034`); `dialog_layout_key` (`1712–1746`) ignores viewport width; window default 1280×800, **min 960×600** (`crates/app/src/main.rs:212–213`); dialog widths 480/520/560 (`1748–1762`).
- Expect clipped/scrolled-away buttons when content exceeds `max_h` (tall dialogs: Emboss, Lithophane, Cut-Custom, Preferences, Export in warning state, any dialog with an inline error line), when the window is 960×600 (`max_h=420`), when a resize re-wraps content, or on the first sizing-pass frame.

## What to do
1. **Baseline at `40e4a01`** (pin commit + release binary sha256; `cargo build --release -p fettle-cli -p fettle-app`):
   - **Real pointer on `:20`** (`. /home/sheppe/.hermes/cache/scratch/fettle-fix11/desk.sh` → `DISPLAY=:20`, 1440×900; window default 1280×800; resize to 960×600 with your WM tool, e.g. `xdotool windowsize`; app `./target/release/fettle-app`; kill only `pkill -x fettle-app`): build a synthetic scene (Add ▸ Box / tiny STL) and open each reachable dialog — Import STL (via a tiny STL import), Export (normal; warning state with a non-watertight object if reachable; empty-scope), Cut (axis + Custom), Hollow, Simplify, Emboss (also with an inline error line), Image to Lithophane, About Fettle, Preferences, Keyboard shortcuts, Repair report (if reachable cheaply, e.g. repair a dirty synthetic mesh), Save changes. For each at **1280×800** and **960×600**: record a11y extents of every action button vs the modal's visible rect; flag any button rect not fully inside the modal/window or only reachable after scrolling the body. Save crops + a machine-readable table under `tools/verify/results/phase3-fix11/baseline/ui/`.
   - **Harness baseline**: new cases must fail at baseline (design below); prove with a pinned `40e4a01` baseline-src build as before (negative self-test).
2. **Harness cases `ui_fix17_*`** (`tools/verify/ui_harness/src/fix17.rs` + register in `main.rs`, following `fix16.rs`; the `crates/app` widget tests and `FettleApp` harness APIs are available — inspect how existing cases open dialogs/measure rects):
   - `ui_fix17_dialog_footer_inside_modal` — for each dialog reachable by scene/state (at least Import, Export normal, Export warning, Cut, Hollow, Simplify, Emboss, Lithophane, About, Preferences, Keyboard shortcuts, Repair report, Save changes): open at 1280×800 → every action button rect fully inside the modal rect and window; repeat at 960×600.
   - `ui_fix17_dialog_tall_body_scrolls` — a tall-body dialog at 960×600 (e.g. Emboss/Lithophane/Preferences): body scrolls while the footer stays fixed and its buttons remain fully visible (and clickable: e.g. click Cancel).
   - `ui_fix17_dialog_error_line_keeps_footer` — trigger an inline error (e.g. Emboss empty text / bad size; Cut/Hollow invalid value) → footer stays inside the modal.
   - `ui_fix17_dialog_resize_relayout` — dialog open at 1280×800 → resize 960×600 → 1280×800: footer buttons inside the modal after each resize (no stale height).
   - `ui_fix17_dialog_first_frame_geometry` — on the first rendered frame the dialog is visible, the action button rects are already inside the modal rect (no clipped frame).
   - Keep cases deterministic; small synthetic scenes; no owner files.
3. **Gate `tools/verify/phase3_fix11_gate.py`** (model on `phase3_fix10_gate.py`): harness `ui_fix17_*` + full harness, workspace tests, docs 27/27, SPDX, fmt/clippy as the sibling gate does; **negative self-test** against the `40e4a01` baseline-src (records the F17 checks failing at baseline). Update `phase3_fix8_gate.py`/`phase3_fix9_gate.py`/`phase3_fix10_gate.py` expected harness case count only (80 → new total) if they pin it.
4. **After the engineer's code commit(s)** (watch `git log --oneline 40e4a01..HEAD` for `fix(app)` commits; record the code pin; rebuild release at it):
   - run fix11 gate, full harness (all cases, 0 skipped), `cargo test --workspace`, fmt/clippy/SPDX/layers/docs (quote);
   - re-run **fix10, fix9, fix8, fix7 gates** at the pin (expect PASS; note if any expectation legitimately changes because dialog geometry moved — e.g. prior mouse-rect captures; report what changed and why);
   - real-pointer `:20` after capture: at 1280×800 and 960×600 all dialogs' footers visible; tall body scroll + footer; error line; resize; save under `after/ui/`.
5. **`docs/phase3-fix11/VERIFICATION.md`**: baseline table, acceptance matrix, after-fix numbers, findings (ID, severity, symptom, repro, status), verdict. Commit incrementally (`test(verify): …`, `docs(phase3-fix11): VERIFICATION …`), explicit paths, no push.

## Rules
- Independent verification from the owner's complaint + UX contract, not from the engineer's diff wording. A passing harness counts only if it fails at baseline — prove it. 0 skipped; `NOT RUN` is not a pass.
- Probe scripts small; results patched in as each finishes; scratch under `/home/sheppe/.hermes/cache/scratch/fettle-fix11/tester/`.
- Standing orders: well-written, robust, SECURE test code; iterate (hostile review of your own checks). Report `STATUS/SUMMARY/FILES/EVIDENCE/FINDINGS/QUESTIONS/NEXT`.
