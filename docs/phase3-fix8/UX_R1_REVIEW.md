# Phase 3.8-fix (phase3-fix8) — UX R1 baseline review: repair report dead end on `dragon_head_1`

**Reviewer:** @ux-designer · **Ticket:** DR8-T5 · **Baseline code:** `362807b` (review HEAD `52054f7` — tester's docs/harness commit only; app code identical to `c0cdb1f`) · **Release binary:** `target/release/fettle-app` sha256 `47dc9f01fa06b6c0ba392a0153925bd5e68a79139f293c090bb1a83d84973481`, `fettle` sha256 `60abee58e63f473d54e3bb1b43c31bcdd854febeeff28695aaa38a128208a91a` · **Fixture:** scratch STL `/home/sheppe/.hermes/cache/scratch/fettle-dragon/dragon_head_1.stl` (25,001,934 B, 500,037 tris, sha256 `16f71859…b253`, never committed) wrapped in scratch `ux/dragon_head_1.fettle` via `fettle run` import+save (12,000,815 B) · **Desktop:** `:20` XFCE 1440×900; Fettle window 1280×800 at screen (6,71); window-only captures; `env -u WAYLAND_DISPLAY` · **Contract:** [`UX_DELTA.md`](UX_DELTA.md) + `docs/phase3/ux.md` §16 / §9 D4.

**Method.** Fresh `fettle-app --open …/dragon_head_1.fettle`; object selected by real pointer click on the Objects row; toolbar `Repair` clicked with real pointer (`xdotool`, hover before click). Captures with ImageMagick `import -window`; live **AT-SPI / AccessKit tree** dumped from the running app (`gi.repository.Atspi`, bot session bus with `org.a11y.Status.IsEnabled=true` and `at-spi2-registryd` started for `:20`; restored after capture); OCR cross-check with tesseract (`-l deu`; no English traineddata installed) and PIL pixel probes. `vision_analyze` timed out once on the first screenshot — no conclusion below depends on it; all claims are from the a11y tree, screenshots, OCR and pixel measurements.

---

## Verdict summary (baseline `362807b`)

| ID | Severity | Finding | Verdict |
|---|---|---|---|
| **UX-8-1** | P1 (owner-reported blocker) | Normal Repair on `dragon_head_1` ends `partially_repaired`, not watertight, `4 fixed, 0 remaining`; the Repair report dialog shows **no `Try deep repair (slower)`** — the only button is `Close`, so the user is stuck with a broken mesh and no deep-repair entry. `deep_offer = meta.remaining > 0` (`crates/app/src/lib.rs:2601`) is false. | **FAIL** |
| **UX-8-2** | P1 (honesty) | Result line reads `Result: Could not repair — 4 found, 4 fixed, 0 remaining. Mesh is NOT watertight.` — `0 remaining` contradicts `NOT watertight`; the status is `partially_repaired` yet the line starts `Could not repair`; CLI says `Partially repaired — … 0 remaining (issues).` (no issue entry for the 6 inconsistent edges). | **FAIL** — wording fixed in `UX_DELTA.md` §4 |
| **UX-8-3** | P1 (dead end) | A repair `Err` only sets the red status line — no report dialog, no deep offer (`lib.rs:2558` sync, `lib.rs:3342–3355` async). Code-inspected only: the dragon flow produced no `Err`. | **FAIL** (to be exercised in R2) |
| — | PASS | Busy card during normal Repair: `Repairing… 0.9 s` + 112×32 `Cancel operation` (D-DR-1 intact at baseline; optional check). Report shell/title/Before/After/item lines/result and primary `Close` render correctly. | PASS |

**Bottom line:** baseline reproduces the owner's report exactly on the real screen: the report dialog is honest about the non-watertight state but hides the recovery path behind `remaining == 0`; its copy is self-contradictory when remaining is 0; and the error path has no dialog at all.

---

## UX-8-1 — no deep offer in the partial / non-watertight report (P1)

**Flow (real pointer, `:20`):** fresh open → select `dragon_head_1` in Objects (`Selected "dragon_head_1".`; `Repair: "dragon_head_1" — 1 issue remaining (non-manifold vertex)`) → click toolbar `Repair` (`ext (83,33,51,30)` enabled once selected) → busy card at 0.45 s → report dialog detected **4.48 s** after the click.

**What the dialog showed (AT-SPI tree, dialog subtree):**

- `Repair report — "dragon_head_1"` ext `(376,198,257,20)`
- `Before: 500,037 tris, not watertight, volume 352,045.8 mm³`
- `After: 500,040 tris, not watertight, volume 352,046.9 mm³`
- 4 issue pairs (Found/Fixed): 5 open holes → filled 7 open holes (13 triangles); 3 duplicate faces (warning) → removed 3; 7 non-manifold edges → resolved 7; 5 non-manifold vertices → separated 7 bowtie vertices
- `Result: Could not repair — 4 found, 4 fixed, 0 remaining. Mesh is NOT watertight.` ext `(376,522,484,16)`
- **Buttons in the dialog subtree: 1 — `Close` 88×32 px, ext `(816,572,88,32)`, enabled.** Full-tree nodes naming `Try deep repair` / `deep repair`: **0**. (Whole-window tree has 30 buttons; the modal disables all background ones.)

**Screenshot/pixel confirmation (`r1-baseline-report*.png`):** dialog footer (y 555..615): exactly one button fill (teal `(47,182,168)`, bbox x 816..903 × y 572..603 = 88×32 px); **0 bright pixels** left of Close in the footer (x 360..800); footer OCR shows only `Close`; whole-dialog OCR shows no deep button. The footer label line is `Result: Could not repair — 4 found, 4 fixed, 0 remaining. Mesh is NOT watertight.` and `Close` is the only exit.

**Cause:** `report_dialog()` sets `deep_offer: meta.remaining > 0` (`crates/app/src/lib.rs:2601`); the engine returned `issues_remaining=0` with `after_watertight=false` and status `partially_repaired` (the 6 post-repair `inconsistent_edges` are uncounted), so the offer is hidden. Fix per D-F8-1 / `UX_DELTA.md` §1.

---

## UX-8-2 — contradictory `0 remaining` + `NOT watertight` result copy (P1)

- In-app dialog result: `Result: Could not repair — 4 found, 4 fixed, 0 remaining. Mesh is NOT watertight.` (engine `partial_result_line`, `crates/scene/src/engine.rs:260–268`). Status bar left after the dialog: same line. Status bar centre remains `Repair: "dragon_head_1" — 1 issue remaining (non-manifold vertex)` (scene unchanged: the non-clean repair is not applied).
- Coordinator's CLI baseline on the same file prints `Result: Partially repaired — 4 found, 4 fixed, 0 remaining (issues). Mesh is NOT watertight.` (CLI `status_sentence`, `crates/cli/src/main.rs:698–702`; fallback category `issues`). Both leave zero counted issues while the mesh is not watertight; the UI line additionally says `Could not repair` for a `partially_repaired` status, and the `After:` line shows 500,040 tris while the scene still holds 500,037.
- Contract: `UX_DELTA.md` §3 state 3b + §4 — never print `0 remaining (issues)`; name the residue (`flipped normals remain` / `kernel rejected the repaired mesh` / `the mesh is still not watertight`), with D-F8-3 accounting making the dragon class a normal remaining-issue report. Deep offer must accompany the state either way.

---

## UX-8-3 — repair `Err` dead end (P1, code-inspected; not triggered live)

- Baseline code: sync `act_repair` `Err` branch calls only `self.set_status(msg, true)` (`crates/app/src/lib.rs:2558`); async `poll_async` `Err(raw)` branch computes `msg = self.map_engine_error(&cmd, &raw)` and only `self.set_status(msg, true)` (`lib.rs:3342–3355`). No `Dialog::RepairReport`, no deep offer.
- The dragon flow returns `Ok` with `RepairMeta` (no error), so this was not exercised on the live screen; contract `UX_DELTA.md` §5 (D-F8-2) and R2 harness must cover it (item sentence, `Result: Could not repair — {sentence}`, no `Before:`/`After:`, offer + `Close`).

---

## Optional busy check — PASS (context for D-DR-1)

At 0.45 s after clicking Repair: a11y shows `Repairing… 0.9 s` label ext `(464,100,105,16)` and enabled `Cancel operation` button ext `(684,92,112,32)`; screenshot `r1-baseline-busy.png` (OCR `Repairing… 0.6 s`) and crop `r1-baseline-busy-card.png`. The phase3-fix7 cancel affordance is intact on the normal Repair path at `362807b`; no deep button exists to test deep busy in this baseline.

---

## Captures (`docs/phase3-fix8/shots/`)

| File | State | What it shows |
|---|---|---|
| `r1-baseline-open.png` | Fresh `--open` of the wrapped project | Objects `dragon_head_1`, properties empty, status `Opened dragon_head_1.fettle — 1 object, format version 1.`, `Repair: none selected` |
| `r1-baseline-selected.png` | After real click on the Objects row | `Selected "dragon_head_1".`; toolbar `Repair` enabled; properties populated; `Repair: "dragon_head_1" — 1 issue remaining (non-manifold vertex)` |
| `r1-baseline-busy.png` (+ `r1-baseline-busy-card.png` crop) | 0.45 s after toolbar Repair | Top-centre card `Repairing… 0.6 s` + spinner/indeterminate bar + `Cancel operation` 112×32 (optional check) |
| `r1-baseline-report.png` | Report dialog after normal Repair (4.48 s) | `Result: Could not repair — 4 found, 4 fixed, 0 remaining. Mesh is NOT watertight.`; footer **only `Close`** — no `Try deep repair (slower)` |
| `r1-baseline-report-dialog.png` | Dialog crop (340,170)–(950,635) | Title, Before/After, 4 Found/Fixed pairs, Result line |
| `r1-baseline-report-footer.png` | Footer crop (340,500)–(950,635) | Result line + single primary `Close` button (88×32) |

**Verdict (baseline `362807b`): FAIL** — UX-8-1 (owner-reported dead end, reproduced with real pointer + a11y + pixels), UX-8-2 (contradictory zero-remaining wording), UX-8-3 (error path dead end, code-inspected). R2 re-review verifies checks 73–76 in `UX_DELTA.md` §7 after DR8-T2/T3 land.
