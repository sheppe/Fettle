# R1 brief — @software-engineer — DR11-T2 dialog footers never clip

Repo `/home/sheppe/projects/fettle`, branch `main`, **HEAD `40e4a01`** (confirm with `git log --oneline -1`). Read `docs/phase3-fix11/PLAN.md` + `TEAM_LOG.md` (rulings **D-F11-1…5**). The @ux-designer is writing `docs/phase3-fix11/UX_DELTA.md` in parallel — **when it exists its numbers/rules are normative** (read it before finalising; otherwise use this brief's defaults and list every assumption). @application-tester is building baseline harness cases in parallel — don't edit `tools/verify/**` or `docs/**`.

## Owner report (screenshot `gate-garden-shell.png`, Import STL — units)
"Dialogue boxes aren't quite big enough to fit the buttons in some cases and it cuts off the buttons."

## Coordinator code read at `40e4a01` (`crates/app/src/lib.rs`)
- `show_dialog` (`7978–9235`): modal with 16 px inner margin; `ScrollArea::vertical().max_height(max_h.max(120.0))` (`8047–8057`) wraps the **entire body including the action rows** for every dialog **except** Keyboard shortcuts (`9186–9196`) and Repair report (`9198–9232`), whose footers are outside the scroll. So any dialog whose content exceeds `max_h` pushes its buttons out of the visible area / behind the scroll.
- `max_h = (ctx.content_rect().height()*0.7).clamp(200.0, 520.0)` (`8007`); `modal.area.default_size((width, max_h+96.0)).sizing_pass(layout_changed)` (`8030–8034`); comment at `8131–8136` about a short first-pass row measure clipping footer buttons; `dialog_layout_key` (`1712–1746`) = dialog state + rounded viewport height only (not width); `dialog_width` 480–560 (`1748–1762`); window default 1280×800, min 960×600 (`crates/app/src/main.rs:212–213`).
- Dialog bodies: Import `8066`, RepairReport `8082`, Export ~`8110–8400` (normal / warning with 3 buttons / empty-scope), Cut, Hollow, Simplify, Emboss, Lithophane, About, Preferences, KeyboardShortcuts, SaveChanges — each ends with `dialog_row(ui, …)` (right-aligned buttons).

## Deliver (DR11-T2)
1. **Every dialog's action row(s) live in a fixed footer outside the ScrollArea** (D-F11-1) — body scrolls, header + footer stay. Include: Import (Import/Cancel), Export (normal Export/Cancel; warning `Repair first`/`Export anyway`/`Cancel`; empty-scope Export(disabled)/Cancel), Cut, Hollow, Simplify, Emboss, Lithophane, About, Preferences, Save changes, and keep Keyboard shortcuts + Repair report footers as they are (or unify through the same footer helper). Footer right-aligned via the existing `dialog_row`, same button styling/labels/order.
2. **Modal height policy (D-F11-2, per UX_DELTA numbers; defaults if absent):** modal height = header + body + footer + margins, capped so the whole modal stays inside the viewport with a small top/bottom margin at the minimum window 960×600 (e.g. modal ≤ viewport_h − 2×12 px); the body ScrollArea takes the remaining height and scrolls when content exceeds it. Inline `dialog_error_label` lines and warning banners remain body content — they must never push the footer out.
3. **No stale / first-frame clipping (D-F11-3):** geometry correct from the first rendered frame the dialog appears (no clipped button frame) and after any content-height change — inline error appears, warning banner appears, Preferences tab change, data changes, **window resize incl. width-driven re-wrap** (fix `dialog_layout_key` / sizing-pass strategy; the Export `Save to` min-height workaround comment at `8131–8136` should become unnecessary or stay consistent — report which).
4. **Tests (`crates/app/tests/**`):** widget tests (existing harness in `crates/app/tests/ui_*.rs`; use the same style as `ui_fix16_export_destination.rs`) covering: for **each** dialog, after opening at 1280×800 and at 960×600, every action button's rect is fully inside the modal rect and inside the window; Export warning state + error line state; Emboss/Lithophane/Cut-Custom/Preferences tall bodies (if content exceeds the body space the ScrollArea scrolls while the footer rect stays fixed and visible); resize 1280×800 ↔ 960×600 with the dialog open → buttons stay inside; first rendered frame check (button rects inside modal on frame 1). Add small unit tests for any new helper (e.g. modal/body height computation).
5. **Gates you run (quote output):** `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `python3 scripts/check-license-headers.py`, `cargo xtask layers`, `python3 tools/verify/phase4/check_docs.py` (27/27), `cargo build --release -p fettle-cli -p fettle-app`.

## Standing orders
**Produce well-written, robust, and SECURE code.** Well-written: idiomatic, consistent with the repo, names say what things are, small cohesive units (a shared dialog shell/footer helper rather than 12 copies if clean), no dead code, comments explain why. Robust: edge cases (very small viewport, zero-area first frame, missing/extra footer rows, empty-scope buttons, disabled primaries, deep-dialog error + banner at once), no panics, no layout oscillation between frames (avoid a two-frame size loop: prove stability in a test), no silent failures, a test that fails if this regresses. SECURE: no new deps, no unsafe, input treated as hostile (long/invalid strings in dialog content still can't push the footer off-screen — long text wraps/scrolls).
**Iterate on the code to produce the best possible result.** First working version is a draft: review your own diff as a hostile reviewer, fix every weakness, re-run tests, review again — until a full pass finds nothing material. Report what each pass changed.

## Rules
- Owned paths: `crates/app/src/**`, `crates/app/tests/**` (app-only; no CLI/engine/core changes). Do NOT touch `tools/verify/**` or `docs/**`. Commit incrementally (explicit paths), no push; sibling commits interleave — stack yours. Keep the tree shippable after each commit (tests green).
- Scratch `/home/sheppe/.hermes/cache/scratch/fettle-fix11/engineer/`; screen helper `. /home/sheppe/.hermes/cache/scratch/fettle-fix11/desk.sh` (`:20`); kill the app only by exact name `pkill -x fettle-app`; no recursive deletes.
- Report **every geometry/behaviour change the tester and UX must re-baseline** (dialog heights/positions moved, new footer structure, which states/rects change, any existing UI test expectations updated).

## Report
```
STATUS: DONE | PARTIAL | BLOCKED
SUMMARY: <shell/footer structure; height policy implemented; sizing fix; which dialogs changed>
FILES: <commits (hash + subject), files>
EVIDENCE: <tests + gates quoted; measurements at 1280×800 and 960×600; resize/first-frame results>
CHANGES THE TESTER MUST RE-BASELINE: <geometry/behaviour/expectations>
QUESTIONS: <numbered + default>
NEXT: <what tester/UX verify>
```
