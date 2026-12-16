# Phase 0 UX spec — bench output, repair-report vocabulary, report conventions

Owner: @ux-designer. Scope: CLI human output and report language; no GUI (Phase 3).
Rule everywhere: every percentage is `numerator/denominator (xx.x%)` — never a bare percentage.
## 1. `fettle-bench repair` — human output
stdout order, always: (1) verdict + gate criteria, (2) aggregate numbers, (3) failures needing action, (4) details.
- Verdict on lines 1–2: `VERDICT: PASS|FAIL` (PASS only if all four gates pass), then gate lines with measured value, denominator, threshold, PASS/FAIL. Multi-check gates (G1, G4) list one sub-line per check; any failing sub-check fails the gate.
- Aggregates: latency table `files / p50 / p95` for 100k, 1M, 5M triangle buckets; volume error as `within 1%: n/N (x%)`; per-defect-class table `files / watertight after repair n/N (%) / p50`.
- Failing files: grouped by defect class, most failures first; three fixed lines per file — `[class] path`, `reason: ...`, `next: <suggested action>`. Show max 20, then `... N more failing files — see report.json` (shown + hidden = total). Never truncate silently.
- Details last: pre-repair detection n/N (%) per class, volume-error outliers, corpus composition, command, environment.
- `--json <path>`: complete record for every file (raw measurements, timings, per-issue detail, gate inputs, schema `fettle.bench-report/1`). Human stdout is a curated view and must not be parsed; JSON never mixes into human stdout. Exit codes: 0 PASS, 1 FAIL, 2 harness/corpus error.

EXAMPLE OUTPUT — FAKE NUMBERS, NOT A MEASURED RESULT

```
fettle-bench repair — corpus 460 files — 2026-12-16 — commit 3f9a1c2
VERDICT: FAIL — 3 of 4 gate criteria pass
GATE CRITERIA
  G1 Repair watertight        PASS  334/360 (92.8%)    threshold >=90%
     volume error <=1%        PASS  318/340 (93.5%)    ground-truth cases
  G2 Perf p50 @ ~1M tris      FAIL  6.8 s              threshold <=5 s
     Perf p50 @ 5M tris       FAIL  34.1 s             threshold <=30 s
  G3 Booleans (50 pairs)      PASS  merge 44/50 (88.0%), subtract 41/50 (82.0%)  threshold >=80% each
  G4 Honesty                  PASS  controls unchanged 42/42 (100.0%), detected 327/340 (96.2%), wrong scale 8/8 (100.0%)
LATENCY (repair, wall clock)
  bucket  files  p50     p95
  100k    180    0.9 s   1.7 s
  1M      150    6.8 s   14.2 s
  5M      30     34.1 s  71.3 s
PER-DEFECT-CLASS SUCCESS (watertight after repair)
  class                 files  after repair  rate    p50
  open_holes            62     50/62         80.6%   2.1 s
  self_intersections    55     45/55         81.8%   9.7 s
  nonmanifold           58     55/58         94.8%   3.3 s
  duplicate_shells      42     41/42         97.6%   4.0 s
  flipped_normals       48     48/48         100.0%  1.2 s
  degenerate_triangles  40     40/40         100.0%  0.8 s
  other (2 classes)     55     55/55         100.0%  1.0 s
FAILING FILES — 26 need action (2 shown; full list in report.json)
  [open_holes] corpus/generated/hole_ring_017.stl
      reason: 2 of 5 holes still open after 2 fill passes (boundary 86 edges)
      next:   inspect boundary loop; add bridge fallback for pinched rings
  [self_intersections] corpus/generated/selfint_weld_023.stl
      reason: 412 intersecting triangle pairs remain after shell merge
      next:   try shell-merge tolerance sweep; capture mesh for regression
  ... 24 more failing files — see report.json
DETAILS: detection open_holes 60/62 (96.8%), self_intersections 51/55 (92.7%), ...; volume error >1%: 22 files (in report.json)
```

Numbers above are invented for layout only; a failing sub-check gets FAIL, never a PASS marker.

## 2. Repair report vocabulary — found and fixed
Shared by repair CLI, bench JSON, and the Phase 3 dialog: a list of issues (category, severity, count, outcome, found text, fixed text) plus exactly one final result line.

| category | label | plain meaning | default severity |
|---|---|---|---|
| open_holes | open holes | gaps in the surface; mesh is not watertight | blocking |
| flipped_normals | flipped normals | faces point inward; inside/outside is wrong | warning |
| duplicate_shells | duplicate or overlapping shells | same surface appears twice, or shells overlap | warning |
| self_intersections | self-intersections | faces pass through each other | blocking |
| degenerate_triangles | degenerate triangles | zero-area or collinear faces | info |
| nonmanifold_edges | non-manifold edges | an edge shared by more than two faces | blocking |
| nonmanifold_vertices | non-manifold vertices | two surface sheets touch at one vertex (bowtie) | blocking |
| disconnected_pieces | disconnected pieces | separate shells in one file; may be intentional | warning |
| loose_vertices | loose vertices | isolated vertices / stray points not used by any face | info |
| wrong_scale | wrong unit scale | model ~1000x too small/large for mm | warning (flag, never silently rescale) |

Severity: **blocking** = cannot print reliably · **warning** = may print wrong, fail in the slicer, or lose detail · **info** = harmless cleanup, reported so nothing is hidden.

Templates (counts always explicit; N is the denominator when only part was fixed):
- FOUND: `Found {count} {label} ({severity}) — {plain consequence}.` e.g. `Found 3 open holes (blocking) — the mesh is not closed; it cannot be sliced as one solid.` · `Found 1,482 flipped normal triangles (warning) — faces point inward, so inside and outside are wrong.`
- FIXED: `Fixed: {action} {count} {label} ({concrete result}).` e.g. `Fixed: filled 3 open holes (504 triangles added).` · `Fixed: merged 2 duplicate shells into 1 (removed 4,812 triangles).`
- NOT FIXED / PARTIAL: `Could not fix: {count} {label} ({severity}) — {why it failed}. Still {consequence}. Try: {next step}.` Left alone by design: `Left unchanged: 4 disconnected pieces (warning) — removing them could delete intended parts.`
- Nothing wrong: `Result: Already clean — 0 issues found. Checked 12,480 triangles; the model was not changed.`
- Final result line, always one, driven by `issues_remaining`: `Result: Repaired — 4 found, 4 fixed, 0 remaining. Mesh is watertight.` · `Result: Partially repaired — 4 found, 3 fixed, 1 remaining. Mesh is NOT watertight.` · `Result: Could not repair — 2 found, 0 fixed, 2 remaining. Mesh is NOT watertight.` · `Result: Flagged — 1 wrong unit scale; nothing changed.` (wrong scale is flagged, not silently accepted). Never print "Repaired"/success while `issues_remaining > 0`.

Report data structure (bench adds timing per file):

```json
{
  "schema": "fettle.repair-report/1",
  "file": "corpus/generated/hole_ring_017.stl",
  "input":  { "triangles": 12480, "watertight": false, "volume_mm3": 42150.2 },
  "result": { "status": "partially_repaired", "triangles": 12984, "watertight": false, "volume_mm3": 42310.7,
              "issues_found": 2, "issues_fixed": 1, "issues_remaining": 1 },
  "issues": [
    { "category": "open_holes", "severity": "blocking", "count": 3, "outcome": "fixed",
      "found": "Found 3 open holes (blocking) — the mesh is not closed; it cannot be sliced as one solid.",
      "fixed": "Fixed: filled 3 open holes (504 triangles added).", "detail": { "boundary_edges": 12, "triangles_added": 504 } },
    { "category": "self_intersections", "severity": "blocking", "count": 1, "outcome": "unfixed",
      "found": "Found 1 self-intersection (blocking) — faces pass through each other.",
      "fixed": "Could not fix: 1 self-intersection (blocking) — shell merge failed. Still not watertight. Try: ...",
      "detail": { "intersecting_pairs": 412 } }
  ]
}
```

`outcome`: `fixed` | `partial` | `unfixed` | `flagged` | `unchanged`; `issues_found` counts issue entries and equals fixed + partial + unfixed + flagged (partial counts as remaining); categories and severities only from the table above.

## 3. `PHASE0_REPORT.md` heading conventions
1. `## Verdict` — overall PASS/FAIL, then one PASS/FAIL line per gate criterion with measured value, denominator, threshold.
2. `## What was measured` — corpus composition and provenance, date, commit, exact command line.
3. `## Gate criterion 1 — Repair` · `## Gate criterion 2 — Performance` · `## Gate criterion 3 — Booleans` · `## Gate criterion 4 — Honesty controls` — each: `| Metric | Measured | Threshold | Result |` table, then per-defect-class table, then failing-file summary.
4. `## Failure analysis` — classes ranked by failure count; top failing files with reason and next action.
5. `## Honesty controls` — controls unchanged, pre-repair detection rate, wrong-scale flag result (each n/N).
6. `## Deviations and threats to validity` — anything unmeasured, threshold interpretations, corpus gaps.
7. `## Decision` — PASS: proceed / FAIL: named fallback per PLAN.md.

Rules: paste the bench verdict block verbatim in `## Verdict`; label illustrative data `EXAMPLE (fake numbers)`; every number must trace to committed output under `docs/benchmarks/`.

## 4. Acceptance checks for @application-tester
1. Overall PASS/FAIL appears by stdout line 2; each of the four gate criteria shows measured value, denominator, threshold, and PASS/FAIL.
2. Every percentage has numerator/denominator (`183/204 (89.7%)` style); no bare percentages.
3. Latency shows p50 and p95 for 100k, 1M, 5M buckets; G2 compares the printed p50 values to 5 s / 30 s.
4. Per-defect-class table has files, repaired n/N (%), p50 per class, and sums to the G1 denominator.
5. Failing files are grouped worst-class-first; each shows path, class, reason, suggested next action; shown + hidden counts equal total failures.
6. `--json <path>` writes valid per-file records with schema tag; human stdout contains no raw JSON; exit codes 0 PASS / 1 FAIL / 2 harness error.
7. No final "Repaired"/success line while `issues_remaining > 0`; every unfixed/partial issue has a "Could not fix" sentence with a next step.
8. A clean file yields "Already clean — 0 issues found" and no FIXED lines; a repaired file shows FOUND and FIXED lines per fixed issue with matching counts.
9. Every issue uses a table category and blocking/warning/info; the wrong-unit-scale case is flagged with nothing rescaled.
10. `PHASE0_REPORT.md` uses the section 3 headings; its Verdict contains the verbatim bench block and numbers match `docs/benchmarks/`.
