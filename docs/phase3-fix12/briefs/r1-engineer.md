# R1 brief — @software-engineer — DR12-T2 start-card lithophane entry

Repo `/home/sheppe/projects/fettle`, branch `main`, **HEAD `04166f8`** (confirm). Read `docs/phase3-fix12/PLAN.md` + `TEAM_LOG.md` (rulings **D-F12-1…5**). @ux-designer is writing `docs/phase3-fix12/UX_DELTA.md` in parallel — **when it exists, its label/placement/heights/numbers are normative** (read before finalising; otherwise use the defaults in this brief and list assumptions). @application-tester builds `ui_fix18_*` in parallel — don't touch `tools/verify/**`.

## Owner request (screenshot `new-sea-iron.png`, the "Start a model" card)
"We support making lithophanes from images, and I'd like to see that option added to the dialogue that's displayed when the app opens."

## Code facts at `04166f8` (`crates/app/src/lib.rs`)
- `onboarding_card()` `7083–7188`: 440×220 card (`card_w = 440.min(rect.width()-32)`, `card_h = 220.min(rect.height()-16)`), centred at 46 % viewport height; shown when scene empty && no dialog (`6369–6374`). Rows: logo → `Start a model` → `Import a model or drop a file here` → teal primary `Import a model…` (176×32, `start_import()`) → `Add primitive` label → 6 chips (`primitive_catalog()`) → `STL · OBJ · PLY · 3MF · .fettle`. Inner content `card_h − 32` = 188 px is nearly full.
- Existing lithophane dialog: `Dialog::Lithophane` built at the `Modify ▸ Image to Lithophane…` menu item (`4577–4588`) with defaults `image: "", width: "50", height: "50", min_t: "0.8", max_t: "3.0", resolution: "0.5", invert: false, error: ""` — extract a small `LithophaneDlg::default()`-style constructor (or factory fn) so both call sites share exactly the same defaults. Its body is `8608–8650`; footer `Create`/`Cancel` `9173–9222`; `Command::Lithophane` needs no selection and works on an empty scene (`9194–9213`).
- Tests that pin the card: `crates/app/tests/ui_shell.rs:49–93` (`first_run_onboarding_card_has_single_centred_surface_and_actions`: labels list, title centred in viewport, `Box` chip adds a box then card gone), `107` (`Import a model…` → `ImportStl`), `166/277` (chip clicks). Harness: `tools/verify/ui_harness/src/fix12.rs:195–205` expects onboarding card 408 px wide at 960×600.

## Deliver (DR12-T2)
1. **Add the lithophane entry to the start card** (D-F12-1/2): a labelled action per `UX_DELTA.md` (default if absent: a secondary-style button `Make a lithophane…` directly under the teal `Import a model…`, tooltip "Make a lithophane from an image (PNG)", 32 px tall, same button text style/tokens as other secondary buttons). On click: `self.dialog = Some(Dialog::Lithophane(/* shared defaults */))` — same as the Modify menu path. Keep `Import a model…` the only primary; do not change any existing label; entry visible only through the existing start-card condition (empty scene + no dialog).
2. **Card layout** — grow `card_h` as needed and re-space so every row fits inside the inner content rect with clearance, the card stays horizontally centred at the 46 % anchor, inside the viewport at 1280×800 and 960×600 (min window), chips still one row, formats line last; use the UX numbers if `UX_DELTA.md` exists (else pick measured values and report them). Avoid brittle magic numbers where a clean layout helps (e.g. content-height-driven card height), but the painted card geometry must be deterministic per viewport so the UX/tester can assert it. Keep the static rows pointer-transparent as today; the new button must be a real interactive button with an accessible Button role + label (a11y name = label), Tab-reachable after `Import a model…`, Enter/Space activates, hover tooltip.
3. **Flow to make work** (empty scene): click entry → lithophane dialog opens with defaults (image field focused as the dialog does today) over the empty viewport, **card not painted behind it** (existing condition `self.dialog.is_none()` handles this — verify); `Cancel` → dialog closes, status `Cancelled. Scene unchanged.`, card visible again; `Create` with a valid PNG → object added to the scene, dialog closes, card gone (scene non-empty); `Create` with empty/invalid image path → inline error inside the dialog, footer still visible/fixed (fix11 chrome), card not shown; `Modify ▸ Image to Lithophane…` behaves exactly as before.
4. **Tests:** update `ui_shell.rs` (`first_run_onboarding_card_...` label list + new assertions: entry present, click opens `Dialog::Lithophane` with the shared defaults; Cancel path returns the card and keeps scene empty; the `Box` chip path still works) and add a dedicated test file or extend for the flow: start card entry → dialog → Create with a small PNG fixture (create in a temp dir, reuse the pattern from `ui_t8.rs`'s lithophane tests) → object exists, card gone, `Lithophane` dialog closed; geometry test: at 1280×800 and 960×600 every card row rect (title, Import, new entry, Add primitive, chips, formats) lies inside the painted card rect and the viewport, no two rows overlap, the card doesn't clip. Report any existing assertion you had to change and why.
5. **Gates you run (quote output):** `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `python3 scripts/check-license-headers.py`, `cargo xtask layers`, `python3 tools/verify/phase4/check_docs.py` (27/27), `cargo build --release -p fettle-cli -p fettle-app`.

## Standing orders
**Produce well-written, robust, and SECURE code.** Well-written: idiomatic, consistent with the repo, shared factory for the lithophane-dialog defaults rather than a copy, clean layout code (no accidental coupling to order), comments explain the why. Robust: no unwrap/panic on card geometry at tiny viewports (card_w/card_h clamps stay), fits at 960×600 so the extra row never overflows; hitting Enter on the card does nothing unexpected; clicking the new entry with a dialog already open is impossible (card not shown); focus behaves. SECURE: no new deps, no unsafe, no path handling changes. **Iterate:** first version is a draft — review your diff as a hostile reviewer (layout math, a11y, tests, edge sizes), fix every weakness, re-run, review again until a full pass finds nothing material; report what each pass changed.

## Rules
- Owned paths: `crates/app/src/**`, `crates/app/tests/**` (app-only; no CLI/engine/core). Do NOT edit `tools/verify/**` or `docs/**`. Commit explicit paths (`fix(app): …`), no push; sibling commits interleave — stack yours; keep commits green.
- Scratch `/home/sheppe/.hermes/cache/scratch/fettle-fix12/engineer/`; screen `. /home/sheppe/.hermes/cache/scratch/fettle-fix12/desk.sh` (`:20`); kill app only `pkill -x fettle-app`; no recursive deletes.
- Report what the tester and UX must re-baseline (card dimensions changed — give the exact new card rects at 1280×800 and 960×600 and the new row label/tooltip/a11y rect; any existing test expectations updated).

## Report
```
STATUS: DONE | PARTIAL | BLOCKED
SUMMARY: <entry placement/label, card height/layout, shared defaults, flow verified>
FILES: <commits (hash + subject), files>
EVIDENCE: <tests + gates quoted; measured card/row rects at both sizes; flow checks>
CHANGES THE TESTER MUST RE-BASELINE: <card geometry, labels, expectations>
QUESTIONS: <numbered + default>
NEXT: <what tester/UX verify>
```
