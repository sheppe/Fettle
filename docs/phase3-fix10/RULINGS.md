# Phase 3.8-fix 3 (phase3-fix10) — coordinator rulings

Rulings D-F10-1…5 live in `PLAN.md`. This file records answers to agent questions.

## R1 rulings after @ux-designer's contract (`b40aa68`)

- **D-F10-6 — UX R1 contract approved as written, including its three defaults.**
  1. Tooltip and accessible name of the `Save to` row = the **full resolved folder path** (not folder+file; the file name is fully visible in the `File name` field directly above).
  2. Post-export status path rule is the **unified** one: destination under the working directory → cwd-relative (`out/model.stl`, no `./`); any other destination → full absolute path, **including when the user typed an absolute path that happens to be under cwd**. Never the bare file name for an outside-cwd destination.
  3. Long-path truncation budget: visible value capped at **≤ 56 chars and ≤ 420 px** (middle ellipsis keeping the `/`-prefix and folder-name tail, further shortening allowed to honour 420 px); hover tooltip + accessible name carry the full path; no wrap/clip; accessible ext ≤ 420×16.
- UX R1 baseline accepted: verdict **FAIL at `98df73d`**; **UX-10-1 (P1, OPEN)** — destination invisible on open and after Browse; outside-cwd export status prints the bare name; repro captured on `:20` (`r1-*.png`); observed dialog matches `98df73d` source.

## R1 fix-round rulings after @application-tester's verdict at `70e4929` (FAIL, F10-1)

- **D-F10-7 — Export result lines are exempt from the status-bar display-name fold; other lines keep it.** `status_bar` currently renders `status_display_names(&self.status)` (folds every path token to `file_name()`, UI-T4 rule). For an **Export result line** the visible status text must instead be the resolved `status_display` from `resolve_export_destination` (cwd-relative inside cwd, full absolute outside, UX_DELTA §4) — never the bare name; hover tooltip and accessible name keep the full message. All other status lines keep UI-T4 folding unchanged (`Opened …`, `Cannot read …`, unit-test expectations kept). Implement with an explicit flag (e.g. `status_keep_paths`) set only by the export success status, reset by every other `set_status` — no prefix sniffing. Update the `Exported …` expectation in `status_display_names_keep_file_names_and_non_paths` (keep the other cases) + add a render/flag test.
- **D-F10-8 — fix7/fix8/fix9 gates run at the fix-round code pin** (tester Q2); tester re-verifies after the engineer's F10-1 fix commit.
- Tester R1 findings accepted: F10-1 (P1, OPEN), T-9/T-10/T-11 closed; dialog half PASS (UX checks 83–85 confirmed by harness + `:20`). Tester defaults answered: yes minimal export-line exemption (D-F10-7), yes gates at fix pin (D-F10-8).

