# Phase 3.8-fix 5 (phase3-fix12) — "Start a model" card: add the lithophane option

> **Owner request (screenshot `new-sea-iron.png`, the Start a model card):** "We support making lithophanes from images, and I'd like to see that option added to the dialogue that's displayed when the app opens."
> **Protocol:** `goal-coding-team` — coordinator scopes/briefs/verifies; ux-designer owns the contract + baseline; software-engineer implements; application-tester verifies independently; technical-writer documents.
> **Baseline pin:** `04166f8` (current `main`; phase3-fix11 PASS at code `2e6eb44`).

---

## What the coordinator found at `04166f8`

- **The card:** `onboarding_card()` (`crates/app/src/lib.rs:7083–7188`) — fixed `440 × 220` (width clamps to viewport−32, height to viewport−16), centred horizontally at **46 % of viewport height**; painted on the viewport overlay whenever the scene is empty and no dialog is open (`6369–6374`: `if empty && self.dialog.is_none()`). Current rows: `◆ Fettle` logo row → `Start a model` title → `Import a model or drop a file here` secondary line → primary **`Import a model…`** button (176×32, tooltip "Import a model (Ctrl+I)") → `Add primitive` label → chip row `Box · Cylinder · Sphere · Cone · Torus · Wedge` (`primitive_catalog()`) → formats line `STL · OBJ · PLY · 3MF · .fettle`. Content already fills the 188 px inner height nearly completely — a new row needs a taller card and re-spacing.
- **The feature already exists elsewhere:** `Modify ▸ Image to Lithophane…` (`4577–4588`) opens `Dialog::Lithophane(LithophaneDlg { image: "", width: "50", height: "50", min_t: "0.8", max_t: "3.0", resolution: "0.5", invert: false, error: "" })`. The dialog (now with fixed footer since fix11): Image file + `Browse…`, Width/Height/Min thickness/Max thickness/Resolution, `Invert`, hint line, inline error, footer `Create` / `Cancel` (`9173–9222`). The `Command::Lithophane` path (`9194–9213`) needs **no selection and no existing object** — it adds a new object to the scene (engine handles naming, scene may be empty). So the start card only needs an entry that opens this same dialog; empty scene is a valid starting point.
- **Existing tests that pin the card:** `crates/app/tests/ui_shell.rs:49–93` (`first_run_onboarding_card_has_single_centred_surface_and_actions` — label list, title centred in viewport, `Box` chip adds a box; `107` Import button opens `ImportStl`; `166/277` chip clicks), plus harness case `fix12` onboarding geometry (`tools/verify/ui_harness/src/fix12.rs:195–205`, 408 px card at 960×600). The new entry must be covered by the updated/new tests; existing assertions stay true or are updated deliberately and reported.
- **Harness:** lithophane creation already exercised in `ui_harness` (`async_lithophane`, `fix6.rs`) and `ui_t8.rs` uses `Dialog::Lithophane` — there is a PNG fixture path in the existing tests to reuse.

## Rulings

- **D-F12-1 — Lithophane entry on the start card.** The empty-scene "Start a model" card shows a clearly labelled option (button) that opens the existing **Image to Lithophane** dialog (`Dialog::Lithophane` with its current defaults). From there: `Cancel` → dialog closes, scene unchanged, card visible again and **focus/keyboard sane**; `Create` with a valid image → object added to the scene, dialog closes, start card disappears (scene no longer empty). No new dialog, no new command, no validation/behaviour change inside the lithophane dialog; the existing `Modify ▸ Image to Lithophane…` path is unchanged.
- **D-F12-2 — Card layout/label by UX (baseline + contract).** The label must make it obvious it makes a lithophane *from an image* (e.g. `Make a lithophane…`, tooltip may say "from an image (PNG)"); existing card labels/copy stay as they are. The card may grow in height to fit the new row (re-measured; inner height fits every row at 1280×800 and 960×600 with no clipping/overlap, all rows inside the card and viewport; horizontal centring unchanged, vertical anchor 46 % unchanged unless UX documents a better preserved value), and the formats line stays last. The new row is a secondary-style action (not competing with the teal `Import a model…` primary); `Add primitive` chips stay one row.
- **D-F12-3 — Right-sized verification (owner steer, cf. D-F11-6).** Verify the start-card change: the new entry exists/labelled/a11y + tooltip, its geometry and the card's at 1280×800 and 960×600, click opens the lithophane dialog from the start card, Cancel returns to the card with scene unchanged, Create makes an object and the card disappears, plus the updated onboarding tests and the dialog-driving tests affected by `show_dialog`/card code. **No** unrelated feature regression sweep, no fix7/8/9/10/11 gates; the cheap hygiene checks stay (fmt/clippy/workspace tests/docs/SPDX/layers).
- **D-F12-4 — Scope: app UI only.** `crates/app/src/lib.rs` start-card entry + layout, tests. No CLI/engine/kernel changes; no copy changes elsewhere; no change to when the start card shows (empty scene, no dialog); no change to other dialogs.
- **D-F12-5 — Baseline before fix.** UX captures the current card (no lithophane option) at both sizes + contract numbers (card rect, row rects, new row rect); tester adds `ui_fix18_*` harness cases that fail at baseline (negative proof) and pass at the fix pin.

## Definition of done

1. Start card at 1280×800 and 960×600: new lithophane entry visible, labelled, tooltip, single line, inside the card; card fits in the viewport, no row overlap/clipped text; existing rows unchanged; `Import a model…`/chips still work; `Modify ▸ Image to Lithophane…` unchanged.
2. Clicking the entry opens `Dialog::Lithophane` (empty image field, defaults 50/50/0.8/3.0/0.5, Invert off) from the empty scene; `Cancel` → dialog gone, card back, status `Cancelled. Scene unchanged.`; `Create` with a valid PNG → object created (e.g. `Lithophane` name per engine), card gone; `Create` with invalid fields → inline error in the dialog, footer stays visible (fix11 contract), card not shown behind the dialog.
3. a11y: new button has a Button role + accessible name (label), keyboard reachable/activatable (Enter/Space), focus order sensible.
4. Tests: updated/added widget tests (`ui_shell.rs` + maybe a new file) + `ui_fix18_*` harness cases that fail at baseline; workspace green; fmt/clippy/SPDX/layers/docs 27/27.
5. UX baseline + contract (`UX_DELTA.md`, checks starting at **91** in `docs/phase3/ux.md` §16), real-pointer R2 review PASS; tester `VERIFICATION.md` PASS, 0 open P0/P1/P2; writer `CHANGELOG.md`/`user-guide.md`/`CLOSEOUT.md`; `STATUS.md`; push.

## Tickets / rounds

| Ticket | Owner | R1 |
|---|---|---|
| **DR12-T1** | @ux-designer | Baseline on `:20` (current card, both sizes, no lithophane option), placement/copy/height contract in `UX_DELTA.md` with measured numbers, checks **91+** in `docs/phase3/ux.md` §16, `UX_R1_REVIEW.md`, `shots/r1-*.png`. |
| **DR12-T2** | @software-engineer | Add the entry (`onboarding_card`), re-layout the card height/spacing, open `Dialog::Lithophane` with the current defaults (reuse the same constructor as the menu path), update/extend widget tests (`ui_shell.rs` + new), verify the empty-scene → lithophane → object flow works; run the hygiene gates; commits. |
| **DR12-T3** | @application-tester | Baseline at `04166f8` (fix18 cases fail, negative self-test), `ui_fix18_*` harness cases + `phase3_fix12_gate.py` (expected harness count update only), after-fix verification at the code pin: gate, workspace tests, onboarding/dialog UI tests, real-pointer `:20` at both sizes (entry, click, dialog, Cancel, Create with a PNG fixture, card gone), `VERIFICATION.md`. No unrelated feature gates (D-F12-3). |
| **DR12-T4** | @technical-writer | R3: `CHANGELOG.md` entry, `docs/user-guide.md` (Start a model / first-run section mentions the lithophane entry), `docs/phase3-fix12/CLOSEOUT.md`. |

**R2:** tester after-fix + UX real-pointer review at the code pin; fix round for findings.
**R3:** writer, coordinator final gate, `STATUS.md`, push.

## Owned paths

| Who | Paths |
|---|---|
| @software-engineer | `crates/app/src/**`, `crates/app/tests/**` |
| @application-tester | `tools/verify/**`, `docs/phase3-fix12/VERIFICATION.md` |
| @ux-designer | `docs/phase3/ux.md`, `docs/phase3-fix12/UX_*.md`, `docs/phase3-fix12/shots/**` |
| @technical-writer | `docs/user-guide.md`, `CHANGELOG.md`, `docs/phase3-fix12/CLOSEOUT.md` |
| @coordinator | `docs/phase3-fix12/{PLAN,TEAM_LOG,RULINGS,STATUS}.md`, `docs/phase3-fix12/briefs/**`, commits |

## Scratch & screen

`/home/sheppe/.hermes/cache/scratch/fettle-fix12/` (fresh; copy `desk.sh` from `fettle-fix11/`) → `DISPLAY=:20`, Xvnc 1440×900. App `./target/release/fettle-app`; kill only `pkill -x fettle-app`. Window default 1280×800, min 960×600. PNG fixture for lithophane creation: generate a small synthetic PNG under scratch (or reuse the one `ui_harness`/`ui_t8` uses). Never commit owner files.
