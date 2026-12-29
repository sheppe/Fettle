# F13-4 (P1) — `fettle combine` blocked on the repaired dragon: inherited-intersections combine path regressed under Branch A

**Found at:** code pin `3cdf71f` (R1 Branch A + DR9-F1), binary `after_r1_pin/fettle` sha256
`416ff1aa16c2ca8fc3592bfb1e60816bb26115708b41613c74a191dbdd80e61d`
(fix9 targeted step `combine_cli` in `after_r1/fix9_targeted/gate.json`; reproduced manually).
**Baseline:** `33eb9a8` (`pin/fettle` `c316087d…`) behaves per the fix9 contract.

## Contract that regressed

fix9 `UX_DELTA.md` §1 / D-F9-1 / D-F9-10, `docs/phase3/ux.md` §16 check 77, carried into
phase3-fix13 (PLAN D-F13-5: "combined `fettle combine` inherited-note probes must still pass"):
`fettle combine dragon_repaired.stl box10.stl --op merge` on the repaired owner dragon must
succeed (exit 0, output written, strict, kernel valid) and carry
`Note: the result inherits self-intersections from "dragon_repaired".` in stdout and JSON
`notes[]` (`code: inherited_self_intersections`), because the 1,401 intersecting pairs are
inherited from the operand and D-F9-1 says inherited defects never block a boolean.

## Repro (scratch)

```
F=fettle; S=~/.hermes/cache/scratch/fettle-fix13/tester
$F combine $S/fixtures/dragon_repaired.stl $S/finding_combine/box10.stl --op merge \
    -o out.stl --json rep.json
```

### Baseline `33eb9a8` (`pin/fettle`, sha `c316087d…`) — exit 0

stdout:
```
  a: …/dragon_repaired.stl — Already clean — 0 issues found.
  b: box10.stl — Already clean — 0 issues found.
Combine: merge (a, b): …/dragon_repaired.stl, box10.stl
Result: Combined — merge; 500,052 triangles; volume 353,046.6 mm³; watertight.
Note: the result inherits self-intersections from "dragon_repaired".
```
JSON: `result.status "combined"`, `triangles 500052`, `watertight true`, `notes[]` =
`self_intersections_unchecked` + `inherited_self_intersections`
(`Note: the result inherits self-intersections from "dragon_repaired".`); `out.stl` written
(25,002,684 B). (`rep_baseline.json`, `stdout_baseline.txt` in this directory.)

### After R1 `3cdf71f` (`after_r1_pin/fettle`, sha `416ff1aa…`) — **exit 1, no output**

stdout:
```
Combine blocked: input a (…/dragon_repaired.stl) still has 1 issue after repair (self-intersections). No output written.
Deep repair was used for dragon_repaired.stl.
```
stderr (tail):
```
[combine] a: normal repair left blocking issues; running deep repair
[combine] a: deep round 1/5
[combine] a: deep repair finished: 1 round(s), 7.4 s, watertight=true
[combine] b: reading …/box10.stl
[combine] b: repairing 12 triangles
```
JSON: `result.status "failed"`, `issues_found 1`, `issues_remaining 1`, `notes[]` =
`deep_repair` only; **no output file written**. (`rep_after.json`, `stdout_after.txt`.)

## Mechanism (observed)

`fettle combine` repairs each operand first; with Branch A the repair report of
`dragon_repaired.stl` now honestly has one remaining blocking issue
(`self_intersections`, 1401 pairs, unfixed). The combine gate treats "repair left issues" as
"Combine blocked" — it does not exempt *inherited* self-intersections that D-F9-1 allows through
with the inherited note. (Deep repair does not resolve the pre-existing intra-shell pairs, so
it still ends with `issues_remaining 1` and the hard block.)

## Expected

Per D-F9-1 / check 77 the combine must proceed: output written, kernel-valid, inherited note
emitted (now on a checked/counted basis: 1,401 inherited pairs), exit 0 — or, if the product
decision is now to block booleans on residual intersections, that is a contract change the
coordinator must rule on and UX/writer must document; it cannot silently contradict fix9 check 77
(and the fix9 boolean probe matrix / `ui_fix15_boolean_dragon_subtract` harness cases, which still
run the boolean on the same repaired dragon and expect success + inherited note — the probes
step passed, so `fettle run`/app booleans do succeed; only the `fettle combine` CLI gate blocks).

## Notes

- The fix9 `probes` step (15 `fettle run` boolean probes), `kernel_validate`, `repair_honesty`
  (branch `checked`) and `corpus_boolean` steps all PASS at `3cdf71f`; `combine_cli` is the only
  failing fix9 targeted step.
- `ui_fix15_boolean_dragon_subtract` / `ui_fix15_boolean_owlbear_sphere` were not re-run this
  round (targeted scope, full harness not built); they exercise the app/`fettle run` boolean
  path, whose probes pass.
