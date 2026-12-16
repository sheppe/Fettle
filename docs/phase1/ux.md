# Phase 1 UX spec — `fettle` CLI, report vocabulary additions, error copy, report conventions

Owner: @ux-designer. Scope: CLI human output and report language; no GUI (Phase 3). Extends `docs/phase0/ux.md`; all Phase 0 categories, templates, severity and outcome rules still apply.
Rules: pass/fail rates are always `numerator/denominator (xx.x%)`; delta percentages always name their baseline (`before → after`, `volume change vs input`).

## 1. `fettle` CLI surface

```text
fettle repair <in> [-o <out>] [--json <path>] [--thickness <mm>] [--simplify <ratio|target>]
fettle combine <a> <b> --op merge|subtract|intersect -o <out> [--json <path>]
fettle convert <in> -o <out>
fettle --help | -h | --version        fettle <command> --help | -h | --version
```

Formats come from the file extension (case-insensitive): `.stl` (binary + ASCII), `.obj`, `.ply` (ASCII + binary), `.3mf` (geometry + colours, zip/OPC). Unknown extension → error (section 3).

- **`repair`** — repairs `<in>` and writes the repaired mesh to `-o`. Without `-o` it prints the report only and writes nothing; the last line is `Output: not written (pass -o <out> to save the repaired mesh).` `--thickness <mm>` overrides the thin-wall threshold (default 0.8). `--simplify` runs after repair: a decimal in (0,1) is the fraction of triangles to keep (`0.4` = keep 40% of input triangles); an integer ≥1 is the target triangle count (`42000`); anything else exits 2.
- **`combine`** — repairs `<a>` and `<b>` first if needed. **`--op subtract` computes `<a> − <b>`: the second input `<b>` is cut out of the first input `<a>`.** `merge` (union) and `intersect` keep the same a/b order in the report. `-o` is required. If either input still has issues after repair → `Combine blocked`, no output written, exit 1. If the boolean produces no valid solid → `Combine failed`, no output written, exit 1.
- **`convert`** — format conversion only, no repair, `-o` required. 3MF colours are preserved when both sides support colours (3MF → 3MF); otherwise dropping colours prints `warning: colours dropped — {ext} cannot store colours.` on stderr and `colours not preserved` in the Result line.
- **Help/version** — `--help`/`-h` and `--version` work on the binary and every subcommand, print to stdout, exit 0. `--version` prints one line `fettle {semver}` (e.g. `fettle 0.1.0`). No arguments prints usage to stderr, exit 2. Unknown command/option prints one `error:` line ending `Run 'fettle --help' for usage.`, exit 2.
- **Streams** — human report on stdout; progress (`[repair] ...`) and warnings (`warning: ...`) on stderr only; `--json <path>` writes JSON to that file and never prints JSON on stdout.
- **Exit codes** — `0` = clean, fully repaired, or combine/convert succeeded; `1` = repair finished with remaining issues (partial/could not repair), combine blocked or failed, or a requested simplify was rejected; `2` = usage, IO or parse error (nothing written).
- **JSON** — `repair` and `combine` write schema `fettle.repair-report/1` (Phase 0 shape plus `command`, `combine`, `simplify`, `notes`, and `result.warnings` = advisory count); `convert` writes `fettle.convert-report/1` = `{schema, command, input{path,format,triangles,colours}, output{path,format,triangles,colours,colours_preserved}}`.

Example invocations:

```sh
fettle repair broken.stl -o fixed.stl
fettle repair part.3mf -o out/part.3mf --thickness 1.2 --simplify 0.4 --json out/report.json
fettle combine body.stl cap.stl --op merge -o out/merged.stl
fettle combine body.stl hole.stl --op subtract -o out/cut.stl   # body minus hole
fettle convert model.stl -o model.3mf
```

## 2. Report vocabulary additions (extends the Phase 0 table)

### `thin_walls` — advisory, never blocking

| category | label | plain meaning | severity | outcome |
|---|---|---|---|---|
| `thin_walls` | thin walls | wall thinner than the print threshold; may fail or break | `warning` | `unchanged` |

- FOUND: `Found {count} thin-wall area(s) (warning) — thinnest wall {measured} mm, below the {threshold} mm threshold; the print may be fragile or fail.`
  e.g. `Found 2 thin-wall areas (warning) — thinnest wall 0.35 mm, below the 0.8 mm threshold; the print may be fragile or fail.`
- Never auto-fixed: no FIXED line, no "Could not fix" line; never changes the exit code on its own (0 stays 0). A file with 0 thin walls prints nothing about thin walls (no line, no zero count).
- **Advisory counting (D9):** advisory entries (thin walls, disconnected pieces with outcome `unchanged`) stay in `issues[]` but are excluded from `issues_found`/`issues_fixed`/`issues_remaining`; they are counted in `result.warnings` (integer, also sent as `warnings` in JSON). `issues_found = fixed + partial + unfixed + flagged` must hold.
- JSON entry: `{"category":"thin_walls","severity":"warning","count":2,"outcome":"unchanged","found":"...","detail":{"areas":2,"min_thickness_mm":0.35,"threshold_mm":0.8}}`; `result.warnings` counts it.
- When thin walls exist, the Result line ends with ` Warning: thin walls — thinnest {measured} mm < {threshold} mm.` (exit stays 0 while `issues_remaining == 0`).
- **Advisory-only files (D9):** when nothing needed fixing and only advisory warnings are present: `Result: Checked — {n} warning(s), 0 issues to fix. Mesh is watertight.` (`n = result.warnings`; write `1 warning` when n = 1), followed by the thin-wall suffix if applicable. `issues_found = 0`, `issues_remaining = 0`, exit 0.

### Simplify — outcome text and Result line

- Runs after repair, before writing. The result is the final sentence of the Result line (no separate Reduced line):
  `Result: Repaired — 2 found, 2 fixed, 0 remaining. Mesh is watertight. Reduced: 120,000 → 42,000 triangles (−65%) — volume change 0.4%.`
- Template: `Reduced: {before:,} → {after:,} triangles (−{pct}%) — volume change {v}%.` `pct = (before − after) / before`; `v = |Δvolume| / volume before simplify`.
- If the simplified mesh fails the watertight or ≤1% volume check: discard it, keep and write the repaired mesh, print `Could not simplify: {plain reason}; kept the repaired mesh ({N} triangles).`, exit 1. If repair has remaining issues, skip simplification: `Simplification skipped: the mesh still has remaining issues.`, exit 1.
- JSON: `result.simplify: {"requested":true,"applied":true,"before_triangles":120000,"after_triangles":42000,"reduction_pct":65.0,"volume_change_pct":0.4}`; on failure `applied:false` plus `reason`.

### 3MF import notes (info — not issues)

Printed on stdout before the issue lines; never counted in `issues_found`/`issues_remaining`:
- `Note: 3MF contained {k} build items; merged into 1 mesh with transforms applied.` (only when k > 1 — this is what a multi-item 3MF prints)
- `Colours imported: {n} colours.` (only when the file has colours; write `1 colour` when n = 1)
- `Note: production metadata ignored (slicer settings, thumbnails, support data).` (only when such parts/attributes exist)
- **Tolerant read (D13):** a 3MF missing `[Content_Types].xml` or `_rels/.rels` is still accepted, with `Note: 3MF package is missing [Content_Types].xml or _rels/.rels — imported tolerantly.` on stdout (shipped wording; same line for either part); Fettle's own writer always emits a valid OPC package.

JSON: `notes: [{"code":"3mf_build_items_merged","level":"info","message":"..."}]`; codes `3mf_build_items_merged`, `3mf_colours_imported`, `3mf_production_metadata_ignored`, `3mf_package_incomplete` (`level: "warning"`).

### Result lines with remaining issues (D10) and `flipped_normals` counts (D11)

- Partially repaired (`issues_remaining > 0`): `Result: Partially repaired — {f} found, {x} fixed, {r} remaining ({category}). ...` with the remaining issue category label in parentheses. The closing clause follows the strict `watertight` flag of the exported mesh: `Mesh is watertight but not cleanly printable.` when `watertight == true`, `Mesh is NOT watertight.` only when `watertight == false`.
- **`flipped_normals` (D11):** FOUND, FIXED and Result counts use one unit — faces — and the table label "flipped normals": `Found {n} flipped faces (warning) — faces point inward or have conflicting winding, so inside and outside are wrong.` / `Fixed: reoriented {n} faces.` No "problems" wording, no edges-vs-faces count mismatch (`detail.inconsistent_edges` may stay in JSON).

### `combine` and `convert` result lines

- Combine prints per-input repair outcomes first, then the operation line, then one Result line:
  `  a: body.stl — Repaired — 2 found, 2 fixed, 0 remaining.`
  `  b: hole.stl — Already clean — 0 issues found.`
  `Combine: subtract (a − b): body.stl − hole.stl`
  `Result: Combined — subtract (a − b); 12,480 triangles; volume 42,150.2 mm³; watertight.`
  Merge/intersect use `Combine: merge (a, b): ...` / `Combine: intersect (a, b): ...` and `Result: Combined — merge; ...` / `Result: Combined — intersect; ...` with the same triangles / volume / watertight fields.
- Blocked: `Combine blocked: input b (hole.stl) still has 1 issue after repair (non-manifold edges). No output written.` (names input and issue). Failed: `Combine failed: the boolean produced no valid solid (the parts may not overlap, or the result is not watertight). No output written. Try overlapping the parts more or repairing them first.`
- Convert: `Result: Converted {in_fmt} → {out_fmt} — {N} triangles; colours preserved ({c} colours).` (write `1 colour` when c = 1) · `... colours not preserved.` · `... colours not applicable (source has none).` JSON: `combine` block `{op, minus:"a-b"|null, a, b, inputs:[...repair reports], result:{triangles, volume_mm3, watertight}}`; convert as listed in section 1.

## 3. Error-message copy

Rules: one line on stderr starting `error: `, exit 2, nothing written; names the file and the fix; no backtraces, panic text, or Rust type names. Warnings are separate (`warning: ...` on stderr, run continues). **IO errors (D12):** map error kinds (`NotFound`, `PermissionDenied`, `AlreadyExists`, …) to plain sentences plus a fix hint; never print `io error:`, `(os error N)`, or raw OS text; corrupt-file messages include "(truncated or corrupt)".

1. Unsupported format — `error: cannot read part.step: unsupported format '.step'. Fettle reads STL, OBJ, PLY, and 3MF.`
2. Corrupt file — `error: cannot read broken.stl: the file is not a valid STL (truncated or corrupt). Try re-downloading it or re-exporting it from your modeling tool.`
3. Zero triangles — `error: cannot repair empty.stl: the mesh has 0 triangles. Check that you exported the model and not only the build plate.`
4. Zip bomb / size limit — `error: cannot read huge.3mf: the archive expands to 2.4 GB (limit 512 MB) and was rejected. Re-export the 3MF without embedded slicer data.`
5. Unsafe archive entry — `error: cannot read unsafe.3mf: the archive contains an unsafe path ('../../etc/passwd') and was rejected.`
6. 3MF missing model part — `error: cannot read wrapper.3mf: no 3D model part (3D/3dmodel.model) was found in the archive. Re-export it as a 3MF with geometry.`
7. Malformed model XML — `error: cannot read bad.3mf: the model XML is malformed or truncated. The archive is corrupt; re-export it.`
8. Output write failure — `error: cannot write /readonly/out.stl: permission denied. Choose a writable path with -o <out>.` (folder missing: `error: cannot write /no/such/dir/out.stl: the folder does not exist. Create it or choose another path with -o <out>.`)
9. Missing input file — `error: cannot read missing.stl: no such file. Check the path and try again.`
10. Output already exists/conflict — `error: cannot write out.stl: the file could not be replaced. Choose another -o <out> path.`

## 4. Acceptance checks for @application-tester

1. `fettle --help`, `fettle repair --help`, `fettle convert --help`, `fettle --version`, `fettle repair --version` exit 0 with output on stdout; no-arg invocation prints usage on stderr and exits 2; unknown command/flag exits 2 with `Run 'fettle --help' for usage.`
2. Exit codes: clean or fully repaired → 0; partial/could-not-repair → 1; combine success → 0; combine blocked/failed → 1 with no output file; convert success → 0; bad flag, unsupported format, corrupt or zero-triangle input, unwritable output → 2 with no output file.
3. Streams: `--json <path>` writes valid JSON tagged `fettle.repair-report/1` (repair/combine) or `fettle.convert-report/1` (convert); stdout contains no raw JSON; progress/warnings appear only on stderr, prefixed `[repair] ` / `warning: `.
4. Pass/fail rates are `n/N (x%)`; no bare pass-rate percentage. Delta percentages (`Reduced: ... −65%`, `volume change 0.4%`) show their baseline (before count / volume).
5. Report/artifact consistency: no `Result:` line claims success (`Repaired` with 0 remaining, or bare `Mesh is watertight.`) while `issues_remaining > 0`; with `watertight == true` and remaining issues it reads `Mesh is watertight but not cleanly printable.` (category named), with `watertight == false` `Mesh is NOT watertight.`; 0 mismatches across the 540-file corpus.
6. A clean control prints `Result: Already clean — 0 issues found.` with no `Fixed:` lines, exit 0. An unfixable file prints a `Could not fix:` sentence with a next step and `Result: Could not repair — ... Mesh is NOT watertight.`, exit 1. No zero-count `Fixed:` lines; singular/plural agrees (`Found 1 non-manifold edge`, `Found 2 non-manifold edges`).
7. `thin_walls`: the thin-wall test solid prints `Found ... thin-wall area(s) (warning) — thinnest ... mm, below the ... mm threshold` and JSON `category:"thin_walls", severity:"warning", outcome:"unchanged"`, `result.warnings` ≥ 1, `issues_found` 0 (D9); the thick solid prints no thin-wall line; a thin-wall-only input exits 0 with `issues_remaining` 0 and `Result: Checked — 1 warning, 0 issues to fix. Mesh is watertight.`; `--thickness` changes both the sentence and JSON threshold; 0/30 false warnings on controls.
8. `--simplify`: the Result line contains `Reduced: {before} → {after} triangles (−{pct}%) — volume change {v}%.` matching JSON `result.simplify` and the written mesh's triangle count; on the simplify test mesh ≥50% reduction, volume error ≤1%, strict watertight; a failed target prints `Could not simplify:` or `Simplification skipped:`, keeps the repaired mesh, exits 1.
9. `combine`: `--op subtract` on a cube-minus-overlapping-cube fixture produces `<a> − <b>` by volume; stdout shows the per-input repair lines, `Combine: subtract (a − b): ...`, and `Result: Combined — subtract (a − b); N triangles; volume V mm³; watertight.`; merge and intersect succeed with their own result lines; a blocked input prints `Combine blocked: input {a|b} (...)` naming the issue, writes no output, exits 1.
10. `convert`: stl → 3mf prints `Result: Converted stl → 3mf — N triangles; colours not applicable (source has none).`; 3mf → 3mf prints `colours preserved (n colours)` (singular `1 colour`) with n equal to the source colour count; 3mf → stl prints `warning: colours dropped` on stderr and `colours not preserved.` in the Result line; missing `-o` exits 2.
11. 3MF notes: a multi-item 3MF prints `Note: 3MF contained K build items; merged into 1 mesh with transforms applied.` and `Colours imported: N colours.` (`1 colour` when N = 1); production metadata prints `Note: production metadata ignored ...`; a 3MF missing `[Content_Types].xml`/`_rels/.rels` prints the D13 tolerant-read note, has note code `3mf_package_incomplete`, and exits 0; none of these counts in `issues_found`/`issues_remaining`/`result.warnings`; a 3MF without a model part prints the section-3 missing-model-part error and exits 2.
12. Error copy: unsupported format, corrupt file, zero triangles, zip-bomb/size limit, missing model part, and write failure each exit 2 with one `error: ` line matching section 3 (modulo file names/numbers) and no panic, backtrace, Rust type names, `io error:`, or `(os error N)`; corrupt STL says "truncated or corrupt".

## 5. `PHASE1_REPORT.md` heading conventions

Reuse the Phase 0 pattern with gate IDs:
1. `## Verdict` — overall PASS/FAIL, then one PASS/FAIL line per gate `P1-A` … `P1-E` with measured value, denominator, threshold.
2. `## What was measured` — corpus/formats/samples, machine, date, commit, exact command line.
3. `## Gate criterion P1-A — IO completeness and round-trip` · `## Gate criterion P1-B — Headless end-to-end pipeline` · `## Gate criterion P1-C — Performance` · `## Gate criterion P1-D — Repair completeness and Phase 0 carry-overs` · `## Gate criterion P1-E — Hardening and CI` — each: `| Metric | Measured | Threshold | Result |` table, then per-format or per-class tables, then failing-file/hostile-input summary.
4. `## Failure analysis` — failing files and rejected inputs with reason and next action.
5. `## Honesty controls` — report/artifact mismatches n/N, zero-count Fixed lines, thin-wall false warnings 0/30, controls unchanged, wrong-scale flagged.
6. `## Deviations and threats to validity` — unmeasured items, format/sample limits, threshold interpretations.
7. `## Decision` — PASS: proceed to Phase 2 per PLAN.md / FAIL: named narrowing.

Rules: paste the `fettle` / `fettle-bench` verdict blocks verbatim; label illustrative output `EXAMPLE (fake numbers)`; every number traces to committed command output under `docs/benchmarks/`.
