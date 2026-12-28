# Phase 3.8-fix 3 (phase3-fix10) — coordinator rulings

Rulings D-F10-1…5 live in `PLAN.md`. This file records answers to agent questions.

## R1 rulings after @ux-designer's contract (`b40aa68`)

- **D-F10-6 — UX R1 contract approved as written, including its three defaults.**
  1. Tooltip and accessible name of the `Save to` row = the **full resolved folder path** (not folder+file; the file name is fully visible in the `File name` field directly above).
  2. Post-export status path rule is the **unified** one: destination under the working directory → cwd-relative (`out/model.stl`, no `./`); any other destination → full absolute path, **including when the user typed an absolute path that happens to be under cwd**. Never the bare file name for an outside-cwd destination.
  3. Long-path truncation budget: visible value capped at **≤ 56 chars and ≤ 420 px** (middle ellipsis keeping the `/`-prefix and folder-name tail, further shortening allowed to honour 420 px); hover tooltip + accessible name carry the full path; no wrap/clip; accessible ext ≤ 420×16.
- UX R1 baseline accepted: verdict **FAIL at `98df73d`**; **UX-10-1 (P1, OPEN)** — destination invisible on open and after Browse; outside-cwd export status prints the bare name; repro captured on `:20` (`r1-*.png`); observed dialog matches `98df73d` source.
