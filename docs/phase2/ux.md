# Phase 2 UX spec — `fettle run` script runner (headless modeling surface)

Owner: @ux-designer. Scope: script schema, human result lines, error copy, `.fettle` copy, acceptance checks; no GUI (Phase 3).
Extends `docs/phase1/ux.md` + `docs/phase0/ux.md`: Phase 1 vocabulary rules (D9–D13, `Result:` semantics, pluralization, no zero-count clauses, plain IO errors with fix hints) still bind wherever they apply (repair lines, IO errors, JSON).
**Typography (D2 — house style, same as Phase 1):** result lines and help use the em dash `—`, multiplication `×`, arrows `→`, minus `−`, volumes `mm³`, ranges `–`. No emojis. Numbers use `,` thousands separators; lengths in mm to 1 decimal place unless noted; percentages to 1 decimal (`−50.0%`, `0.4%`).

## 1. CLI surface

```text
fettle run <script.json> [-o <dir>] [--json <path>] [--font-dir <dir>]
fettle run --help | -h
```

- **`-o <dir>`** — base directory for `save` and `export` paths in the script (default: the script's own directory). Created if missing. When given, it is also the second search location for relative input paths (D10).
- **`--font-dir <dir>`** — extra directory searched when an `emboss` `font` value is a bare file name (no path separator); script-relative paths win for values containing a separator.
- **`--json <path>`** — writes the full run report (`fettle.run-report/1`, section 6) to that path only; stdout stays human. Path resolved from the process cwd.
- **Path resolution (D10):** absolute paths are used as-is. Relative **input** paths (`import`, `open`, `image`, `font`) resolve against the script file's directory first, then against `-o <dir>` when given. Relative **output** paths (`save`, `export`) resolve under `-o <dir>` when given, else the script's directory. Save-then-open in one run therefore works (`save` → `-o` dir, `open` finds it there). `--font-dir` is searched after the script-relative/`-o` lookups for bare font file names.
- **Path display (D11):** result lines print relative paths (as given or resolved-relative, e.g. `out/final.stl`); never absolute unless the script gave an absolute path.
- **Streams:** stdout = header + one human result line per command + final line (section 3); stderr = progress (`[run] ...`), only error lines for failures. `--json` never prints JSON on stdout.
- **Exit codes:** `0` all commands succeeded; `1` a command failed at runtime (operation/verification — scene and file state explained on the stopping line; the failed command leaves the scene unchanged, earlier commands' effects and outputs remain); `2` usage, script JSON/validation error, or IO/parse error (bad script, missing input file, unknown command, unknown option, unwritable output, corrupt/newer `.fettle`, unreadable image/font). Preflight validation (schema, enums, file existence, output extensions) runs before any command; on exit 2 nothing is executed and stdout is empty.
- **Preflight errors** are one line on stderr: `error: script.json: command 4: unknown command "frobnicate".` (CLI-level: `error: run needs a script file. Run 'fettle run --help' for usage.`).
- **Runtime error line** (stderr, after prior stdout lines): `error: command 5 (boolean): needs at least 2 solid objects; selection has 1.`

### Updated top-level `fettle --help` (required block)

```text
fettle 0.1.0 — Repair. Reshape. Print.

USAGE:
fettle repair <in> [-o <out>] [--json <path>] [--thickness <mm>] [--simplify <ratio|target>]
fettle combine <a> <b> --op merge|subtract|intersect -o <out> [--json <path>]
fettle convert <in> -o <out> [--json <path>]
fettle run <script.json> [-o <dir>] [--json <path>] [--font-dir <dir>]
fettle --help | -h | --version
fettle <command> --help | -h | --version

COMMANDS:
repair    Repair a mesh (STL/OBJ/PLY/3MF), report found/fixed issues in plain
language, optionally write the repaired mesh (-o), simplify it, and
warn about thin walls (default threshold 0.8 mm, --thickness).
combine   Repair two meshes and boolean them. --op subtract computes a − b
(the second input is cut out of the first); merge and intersect use
the same a/b order. -o is required.
convert   Convert between STL, OBJ, PLY and 3MF without repairing. Colours are
preserved for 3MF/PLY targets when the source has them.
run       Execute a Fettle script: import, primitives, transforms, snap,
group, n-ary booleans, cut, hollow, simplify, emboss, settle, lithophane,
colour, undo/redo, save/open .fettle, export. Prints one result line per
command; the script is the command log.

OPTIONS:
-o <out>          Output file for repair/combine/convert
-o <dir>          Run only: base directory for saved/exported files (default: script folder)
--json <path>     Write machine-readable JSON report to this file
--thickness <mm>  Thin-wall threshold in mm (repair; default 0.8)
--simplify <v>    After repair: decimal in (0,1) = fraction of triangles to
keep; integer >= 1 = target triangle count
--op <op>         merge | subtract | intersect (combine)
--font-dir <dir>  Run only: extra folder to search for bare font file names
--help, -h        Show help (exit 0); also works per subcommand
--version         Print one line `fettle 0.1.0` (exit 0)

EXIT CODES:
0  all measured gates PASS / all script commands succeeded
1  gate FAILS, remaining issues, combine blocked/failed, or a script command failed
2  bad arguments, missing/unreadable files, invalid script, or parse error

Human output goes to stdout; progress ([repair] ..., [run] ...) and warnings
(warning: ...) go to stderr.
```

`fettle run --help` prints its usage + path rules + a one-line pointer to `docs/phase2/ux.md`; exit 0. `--version` unchanged (`fettle 0.1.0`). No-arg unchanged (usage on stderr, exit 2). Unknown flags exit 2.

## 2. Script JSON schema

Top level: `{ "version": 1, "unit": "mm" | "cm" | "in", "commands": [ ... ] }`.
- `version`: required, must be `1` (else `error: script.json: unsupported script version {v}; this build supports 1.`).
- `unit`: optional, default `"mm"`. Every length in the script (dimensions, distances, offsets, thickness, depth, snap step, font size, image width/height/resolution) is in this unit; Fettle converts to mm (`1 in = 25.4 mm`, `1 cm = 10 mm`). **All human and JSON output lengths are mm.** The header names the script unit (`unit in, converted to mm`).
- `commands`: required array (may be empty). Unknown top-level or command keys, unknown `cmd`, wrong types, out-of-range values, bad hex colours → preflight exit 2.
- Each command is an object with `"cmd"` plus params. Command numbers in errors are 1-based.

### Object references and selection

- Every object has a stable integer `id` (1, 2, 3, ... in creation order, never reused within a run, shown in JSON) and a unique `name` (shown in human lines). `save`/`open` preserve ids and names.
- A **reference** is a name (`"Box 1"`), an id (`"#3"`), or `"last"` (the most recently created or selected object; error if none).
- Selection is an ordered list of object references; **primary = first listed**.
- `select` sets it: `{"cmd":"select","targets":["Box 1","Cylinder 1"]}` or `"targets":"last"` or `"targets":"all"` (scene order) or `[]` (clears selection).
- Commands with `"target"`/`"targets"` act on those refs; when both are omitted they act on the current selection. Single-object ops (`cut`, `hollow`, `simplify`, `emboss`, `settle`, `repair`) use the primary target if the selection has more than one; **at least one target required** (error `nothing is selected` if empty).
- Names: primitives `"Box 1"`, `"Cylinder 1"`, `"Sphere 1"`, `"Cone 1"`, `"Torus 1"`, `"Wedge 1"` (counter per kind, monotonic, never reused); imported files use the file stem (`duplicate_shell_001`; collision appends `_2`); duplicates append ` copy` (then ` copy 2`); groups `"Group 1"`; lithophane `"Lithophane 1"`; cut parts `"<name> top"` / `"<name> bottom"`. Optional `"name"` on `import`, `add`, `duplicate`, `group`, `lithophane` overrides the default (duplicate name → preflight/runtime error).
- **Selection after a command:** `add`/`import`/`duplicate`/`group`/`lithophane` → new object(s) selected (primary = first created); `boolean` → result object selected (empty result → selection cleared); `cut` → resulting part(s) selected (order: bottom, top for `both`); `ungroup` → freed children selected in order; `delete`/`open` → selection cleared; `move`/`rotate`/`scale`/`snap`/`hollow`/`simplify`/`emboss`/`settle`/`set-color`/`repair`/`export`/`save` → selection unchanged; `undo`/`redo` → selection restored to its state after the undone/redone command; `select` → as given.
- Primitives are centred on x/y and rest on z = 0 (torus lies flat): box/wedge span `[-w/2,+w/2] × [-d/2,+d/2] × [0,h]`; cylinder/cone axis z, base at z = 0; sphere centre at origin; optional `at: [x,y,z]` translates after creation.

### Commands (JSON params → human result line)

Defaults: all distances in script `unit`; `segments` default 32, sphere/torus second segment count `rings`/`tube_segments` default 16; all defaults may be overridden. Missing required params are preflight errors.

| `cmd` | Params (required in **bold**) | Result line (human) |
|---|---|---|
| `import` | **path**; name? | `Imported "duplicate_shell_001" — 2,516 tris (stl).` — if not strict watertight append ` Not watertight (run repair).`; 3MF `Note:` lines follow indented by two spaces |
| `add` | **kind**: `box` \| `cylinder` \| `sphere` \| `cone` \| `torus` \| `wedge`; box/wedge **size** `[x,y,z]`; cylinder/cone **radius**, **height**, segments?; sphere **radius**, segments?, rings?; torus **major_radius**, **minor_radius**, segments?, tube_segments?; cone optional **top_radius** (default 0); name?, at? | `Added Box "Box 1" — 30 × 20 × 10 mm.` · `Added Cylinder "Cylinder 1" — radius 5 mm, height 10 mm, 32 segments.` · `Added Sphere "Sphere 1" — radius 5 mm, 32 × 16 segments.` · `Added Cone "Cone 1" — radius 5 mm, height 10 mm, 32 segments.` · `Added Torus "Torus 1" — major radius 10 mm, minor radius 3 mm, 32 × 16 segments.` · `Added Wedge "Wedge 1" — 20 × 20 × 10 mm.` |
| `repair` | target?; thickness? (default 0.8) | `Repaired "body" — 2 found, 2 fixed, 0 remaining. Mesh is watertight.` · already clean: `Already clean "body" — 0 issues found. Mesh is watertight.` · thin walls present append ` Warning: thin walls — thinnest 0.4 mm < 0.8 mm.` — remaining issues > 0 → operation failure (exit 1, scene unchanged) |
| `duplicate` | targets? / target? | `Duplicated "Box 1" → "Box 1 copy".` · multi-target (D13): `Duplicated 2 objects: "Target" → "Target copy", "Cutter" → "Cutter copy".` (copies at same transform/colour, listed in target order) |
| `delete` | **targets** (or selection) | `Deleted "Box 1".` · `Deleted 2 objects: "Box 1", "Cylinder 1".` · `Deleted "Group 1" (3 objects).` |
| `select` | **targets** (list, `"last"`, `"all"`, or `[]`) | `Selected 2 objects: "Box 1" (primary), "Cylinder 1".` · `Selected "Box 1".` · `Selection cleared.` |
| `move` | **by** `[dx,dy,dz]`; targets? | `Moved "Box 1" by (10, 0, 5) mm — origin (10, 0, 5) mm.` (origin = transform translation) |
| `rotate` | **axis** (`x`\|`y`\|`z`\|`[x,y,z]`) + **degrees**, or **euler** `[rx,ry,rz]`; targets? | `Rotated "Box 1" 90 deg about z.` · `Rotated "Box 1" by euler (90, 0, 0) deg.` — about own origin |
| `scale` | **scale** `[sx,sy,sz]` or **factor** (uniform); targets? | `Scaled "Box 1" by (2, 1, 1) — bbox 40 × 20 × 10 mm.` (about own origin; zero/negative → preflight error) |
| `snap` | **mode**: `grid` (step?, default 1) \| `vertex` \| `centre`; targets?; **to** (required for `vertex`/`centre`) | `Snapped "Box 1" to grid 1 mm — origin (10, 0, 5) mm.` · `Snapped "Box 1" vertex to "Box 2" — origin (5, 5, 0) mm.` · `Snapped "Box 1" centre to "Box 2" — bbox centre (25, 25, 10) mm.` — append ` (unchanged)` when already at target. grid snaps transform origin per axis; vertex aligns min bbox corner to `to`'s min bbox corner; centre aligns bbox centres |
| `group` | targets? (≥1) | `Grouped 2 objects into "Group 1".` (non-destructive, order kept, groups may nest) |
| `ungroup` | target? (a group; default primary) | `Ungrouped "Group 1" into 2 objects.` (world transforms kept; children become top-level) |
| `boolean` | **op**: `merge` \| `subtract` \| `intersect`; targets? (≥2 solid objects; groups rejected); name? | `Boolean: Merge (2 operands) — "Box 1" + "Box 2" → "Box 1" (1 object, 1,204 tris).` · `Boolean: Subtract (2 operands) — "Box 1" − "Cylinder 1" → "Box 1" (1 object, 1,204 tris).` · `Boolean: Subtract (3 operands) — "Box 1" − ("Cylinder 1" + "Cylinder 2") → "Box 1" (1 object, 1,204 tris).` · `Boolean: Intersect (2 operands) — "Box 1" & "Box 2" → "Box 1" (1 object, 1,204 tris).` · empty result: `Boolean: Intersect (2 operands) — "Box 1" & "Box 2" → empty — nothing remains.` |
| `cut` | **plane**: `{"axis":"x"\|"y"\|"z","offset":10}` or `{"point":[x,y,z],"normal":[nx,ny,nz]}`; **keep**: `top` \| `bottom` \| `both`; target? | `Cut: keep top at z = 10 mm — "Box 1" → "Box 1 top" (12 tris, 4,000.0 mm³).` · plane given by point+normal: `Cut: keep bottom at plane through (0, 0, 10) mm, normal (0, 0, 1) — "Box 1" → "Box 1 bottom" (12 tris, 4,000.0 mm³).` · both: `Cut: keep both at z = 10 mm — "Box 1" → "Box 1 bottom" (12 tris, 4,000.0 mm³), "Box 1 top" (12 tris, 4,000.0 mm³).` — `top` = side the normal points to; a plane that does not cross the object's interior → operation failure |
| `hollow` | **thickness**; target? (single solid) | `Hollowed "Box 1" — 2 mm wall (method: offset).` or `(method: sdf_fallback)`. **No-cavity rejection (D8):** if the wall leaves no cavity (inner empty, or `(outer − inner) / outer < 1e-4`) → runtime error, exit 1, scene unchanged: `error: command {k} (hollow): wall thickness {t} mm leaves no cavity in "{name}". Use a thinner wall.` Boundary on a 20 mm box: t = 9.9 passes (0.2 mm cavity, `sdf_fallback`); t = 10, 12, 15, 25 fail |
| `simplify` | **ratio** (decimal in (0,1) = fraction kept) or **target_tris** (integer ≥2); target? | `Simplified "Sphere 1" — 4,000 → 2,000 tris (−50.0%), volume change 0.4%.` — same guards as Phase 1: must stay strict watertight and volume change ≤1%, else operation failure (exit 1, scene unchanged). Error copy: not closed/manifold → `error: command {k} (simplify): mesh is not watertight — run repair first.`; other kernel failure → `error: command {k} (simplify): the mesh could not be simplified (kernel rejected it).` |
| `emboss` | **text**, **font** (TTF/OTF path/bare name; tests use `/usr/share/fonts/TTF/DejaVuSans.ttf`, D4), **size** (**font em size**, mm; glyphs scale proportionally, D9), **depth**, **mode**: `raised` \| `engraved`; **placement**: `{"face":"top"\|"bottom"\|"left"\|"right"\|"front"\|"back"}` (default `{"face":"top"}`) or `{"plane":{"point":[x,y,z],"normal":[nx,ny,nz]}}`; target? (single solid) | `Embossed "Fettle" on "Box 1" — raised 2 mm, 6 glyphs.` · `Embossed "A8O" on "Box 1" — engraved 1.5 mm, 3 glyphs.` — text centred on the chosen planar face. **Named faces (D12, shared with `settle`):** `top` = +z, `bottom` = −z, `left` = −x, `right` = +x, `front` = +y, `back` = −y (world axes). No planar face aligned to that direction → clean operation failure (e.g. `no planar left face was found for emboss.`); missing font file → preflight exit 2; invalid font content → exit 1, scene unchanged: `error: command {k} (emboss): cannot read font "{path}": not a valid TrueType/OpenType font.` |
| `settle` | target? (single solid); face? (`top`\|`bottom`\|`left`\|`right`\|`front`\|`back`, world axes per D12, or 0-based face index; default = largest planar face, ties → lowest face index, D5) | `Settled "Bracket" on face 4 — height 12.4 mm, grounded at z = 0.` (rotates so the chosen face faces −Z and its plane is z = 0; height = bbox z extent after settle). No planar face aligned to the named direction → clean operation failure, e.g. `no planar left face was found to settle on.`; default settle is unaffected |
| `lithophane` (alias `relief`) | **image** (PNG), **width**, **height**, **min_thickness**, **max_thickness**, resolution? (mm per sample, default 0.5), invert? (default false); name? | `Lithophane "Lithophane 1" from photo.png — 50 × 50 mm, thickness 0.8–3.0 mm, 100 × 100 grid.` — lighter pixels → thinner (min), darker → thicker (max), back at z = 0 (D6); invalid image / thickness range → preflight (bad range) or operation failure (decode) |
| `set-color` | **color** (`#RRGGBB`); targets? | `Set colour "Box 1" → #C0392B.` |
| `undo` | — | `Undo: Boolean — Subtract.` (title of the undone command: `Import`, `Add Box`, `Move`, `Boolean — Subtract`, `Cut`, `Hollow`, `Emboss`, `Settle`, `Lithophane`, `Set colour`, ...). Empty stack: `Nothing to undo.` — **successful no-op** (exit 0, scene unchanged, script continues; D3) |
| `redo` | — | `Redo: Boolean — Subtract.` · empty redo stack: `Nothing to redo.` (same no-op rule; D3). Any new undoable command clears the redo stack |
| `save` | **path** (`.fettle`; else preflight error) | `Saved scene: 4 objects → out/model.fettle.` (bytes deterministic; saves objects, ids, names, transforms, colours, groups, selection, undo/redo not saved) |
| `open` | **path** (`.fettle`) | `Opened out/model.fettle — 4 objects, format version 1.` — replaces scene; clears selection and undo/redo stacks; not undoable. File errors → exit 2, scene unchanged (section 4) |
| `export` | **path** (`.stl`/`.obj`/`.ply`/`.3mf`); targets? | `Exported "Box 1" → out.stl (12 tris).` · multiple: `Exported 3 objects → out.stl (4,812 tris).` · 3MF with colours: `Exported 3 objects → out.3mf (4,812 tris, 2 colours).` — always writes ONE mesh: target refs if given, else current selection if non-empty, else **all visible objects merged** in scene order; empty result/scene → operation failure. Selection unchanged |

**Command rules.** All commands are transactional: a failing command leaves the scene (objects, selection, undo/redo stacks) unchanged. `undo`/`redo` cover every scene/selection-changing command (`import`, `add`, `repair`, `duplicate`, `delete`, `select`, `move`, `rotate`, `scale`, `snap`, `group`, `ungroup`, `boolean`, `cut`, `hollow`, `simplify`, `emboss`, `settle`, `lithophane`, `set-color`); they do not cover `save`, `export`, `open`, `undo`, `redo`. `undo` of a boolean restores all operands (names, order, selection); `redo` re-applies the same result deterministically.
**N-ary boolean rule (D1).** Operands are the ordered target list; primary = first. `merge` = union of all; `intersect` = intersection of all; `subtract` = primary − union(rest) (operand order after the primary is irrelevant). Result takes the primary's name and scene slot; all operands are consumed. Empty result: operands removed, no object created, selection cleared, command succeeds (exit 0). Documented divergence: 3D Builder's interactive Subtract gesture selects the cutter and treats unselected bodies as targets; the script form uses explicit ordered ids (a future UI maps the gesture by ordering ids).

## 3. Runner output framing

```text
fettle run — script.json (unit mm, 12 commands).
Imported "body" — 2,516 tris (stl). Not watertight (run repair).
Repaired "body" — 2 found, 2 fixed, 0 remaining. Mesh is watertight.
...
Exported 3 objects → out/final.3mf (4,812 tris, 2 colours).
Script finished — 12 commands, 0 errors.
```

- Header is line 1: `fettle run — {script} (unit {unit}, {n} commands).` (write `1 command` when n = 1); when unit != mm: `(unit in, converted to mm, 12 commands)`.
- One line per executed command, in script order, exactly the table's result line (no numbering/prefix). 3MF import notes are indented two spaces directly after the `Imported` line.
- Success last line: `Script finished — {n} commands, 0 errors.` (exit 0).
- Runtime failure: stderr `error: command {k} ({cmd}): {plain message}` (one line); stdout last line `Script stopped at command {k} of {n} — {m} command run, 1 error.` where `{m} = k − 1` (write `1 command run` when m = 1, `N commands run` otherwise); exit 1. Remaining commands are not run. Failed command leaves scene unchanged; save/export files from earlier commands stay.
- Preflight failure (exit 2): stdout empty; stderr one `error: ...` line; no files written.
- No progress noise on stdout; optional `[run] ...` lines on stderr only.

## 4. `.fettle` messaging

- Extension `.fettle`; container has `format: "fettle-project"`, `version: 1`, scene JSON + lossless binary mesh payload. Writer always emits valid current-version files.
- Success lines are the `save`/`open` result lines above.
- Errors are plain one-liners with no `io error:` / `(os error N)` / backtraces; they appear as the runner error for the failing command (`error: command {k} (open): ...`), exit 2, scene unchanged:
  - Newer version: `cannot open model.fettle: this project was saved by a newer Fettle (format version 2); this build supports up to 1. Update Fettle to open it.`
  - Unknown/older version: `cannot open model.fettle: project format version 0 is not supported by this build (supports 1).`
  - Corrupt/truncated/not JSON: `cannot open model.fettle: the project file is corrupt or truncated (invalid scene data). Re-save the project or restore a backup.`
  - Missing/truncated payload: `cannot open model.fettle: the project file is incomplete (mesh data is missing or truncated).`
  - Absurd declared length: `cannot open model.fettle: the project file declares an impossible mesh size and was rejected.`
  - Save write failure: `cannot write /readonly/model.fettle: permission denied. Choose a writable path with -o <dir> or fix the script path.` (same D12 template family)

## 5. Acceptance checks for @application-tester (binary PASS/FAIL)

1. **Help:** `fettle --help` exit 0, stdout contains `fettle run <script.json> [-o <dir>] [--json <path>] [--font-dir <dir>]` and the `run` command blurb; `fettle run --help` exit 0; `fettle run` (no script) exit 2 with `error: run needs a script file. Run 'fettle run --help' for usage.`
2. **Validation:** unknown command, wrong `version`, bad enum, bad hex, missing required file, unknown output extension each → exit 2, empty stdout, one `error: script.json: command {k}: ...` line on stderr, no files written. Bad version prints `unsupported script version 2; this build supports 1.`
3. **Primitives:** script adding all six with sizes/segments (box 30×20×10, cylinder r5 h10, sphere r5, cone r5 h10, torus R10 r3, wedge 20×20×10) prints the six exact `Added ...` lines; exported each as STL → strict watertight, positive volume, analytic volume within 1% (box/wedge exact), Euler χ 2 (torus 0); degenerate params (0 radius/height, segments < 3) rejected at preflight.
4. **Units:** script `"unit":"in"` with box `[1,2,1]` and move by `[1,0,0]` → `Added Box "Box 1" — 25.4 × 50.8 × 25.4 mm.`, header `(unit in, converted to mm, N commands)`, exported bbox 25.4 × 50.8 × 25.4 mm; JSON `"unit":"in"`, `"unit_scale_to_mm":25.4`.
5. **Transforms/snap:** move/rotate(euler and axis)/scale lines match table; grid snap twice → second line ends `(unchanged)` and origin identical (idempotent); vertex snap aligns min bbox corners; centre snap aligns bbox centres; JSON objects show resulting transforms.
6. **Selection/groups:** `Selected 2 objects: "Box 1" (primary), "Cylinder 1".`; `Grouped 2 objects into "Group 1".`; `Ungrouped "Group 1" into 2 objects.`; nested group works; JSON scene shows `parent`/group membership; selection changes follow the section 2 table.
7. **N-ary booleans:** 3-operand subtract prints `Boolean: Subtract (3 operands) — "Box 1" − ("Cylinder 1" + "Cylinder 2") → "Box 1" (1 object, N tris).`; exported volume equals primary − union(rest) within 1e-6 rel; 3-operand merge/intersect match fold-to-binary; merge/subtract/intersect lines match table; result keeps primary name and JSON `inputs` lists operands in order.
8. **Empty + blocked booleans:** disjoint intersect prints `Boolean: Intersect (2 operands) — "Box 1" & "Cube 2" → empty — nothing remains.`, exit 0, operands removed, selection cleared, JSON `empty: true`; boolean with 1 target or a group operand → exit 1, stderr `error: command {k} (boolean): ...`, scene unchanged, stdout ends `Script stopped at command {k} of {n} — {m} command run, 1 error.` (`1 command run` when m = 1, else `N commands run`).
9. **Cut:** cube 20 mid-plane keep top → `Cut: keep top at z = 10 mm — "Box 1" → "Box 1 top" (N tris, 4,000.0 mm³).`, exported volume 4,000 ±1e-6 rel; keep both prints both parts and volumes sum to 8,000 ±1e-4 rel; point+normal plane line matches table; plane missing the object → exit 1, error, scene unchanged.
10. **Hollow (D8):** box 20, thickness 2 → `Hollowed "Box 1" — 2 mm wall (method: offset).`; exported volume 3,904 mm³ ±1%, strict watertight, 0 self-intersections; fallback fixture prints `(method: sdf_fallback)`. No-cavity rejection: box 20 with t = 9.9 → exit 0, `Hollowed "Box 1" — 9.9 mm wall (method: sdf_fallback).` (0.2 mm cavity); t = 10, 12, 15, 25 → exit 1, scene unchanged, stderr `error: command {k} (hollow): wall thickness {t} mm leaves no cavity in "Box 1". Use a thinner wall.`
11. **Emboss:** `Embossed "Fettle" on "Box 1" — raised 2 mm, 6 glyphs.` and engraved variant (`A8O`) both strict watertight, counters preserved, volume delta within ±15% of ink-area × depth estimate (D4 font `/usr/share/fonts/TTF/DejaVuSans.ttf`; D9 `size` = font em size in mm, glyphs scale proportionally); named face directions per D12; missing font file → preflight exit 2 naming the font; invalid font content → exit 1, scene unchanged, stderr `error: command {k} (emboss): cannot read font "{path}": not a valid TrueType/OpenType font.`; glyph count = text length.
12. **Settle:** `Settled "Bracket" on face {n} — height {h} mm, grounded at z = 0.`; exported bbox min z = 0 ±1e-6 mm, chosen face normal −Z, volume preserved ≤1e-9 rel, deterministic across two runs; explicit `face` selector honored with D12 world-axis names (top +z, bottom −z, left −x, right +x, front +y, back −y); a named direction with no aligned planar face → exit 1, scene unchanged (e.g. `no planar left face was found to settle on.`); default = largest planar face, ties → lowest face index (D5).
13. **Lithophane:** `Lithophane "Lithophane 1" from quad.png — 50 × 50 mm, thickness 0.8–3.0 mm, 100 × 100 grid.`; exported dimensions exact, strict watertight, thickness within [0.8, 3.0] ±0.05 mm; light quadrant thinner than dark quadrant (D6); `invert` flips; `relief` alias accepted.
14. **Simplify + colour + errors:** `Simplified "Sphere 1" — 4,000 → 2,000 tris (−50.0%), volume change 0.4%.` with ≥50% reduction, ≤1% volume error, strict watertight; simplify on an unrepaired import → exit 1, scene unchanged, `error: command {k} (simplify): mesh is not watertight — run repair first.`; other kernel rejection → `error: command {k} (simplify): the mesh could not be simplified (kernel rejected it).`; impossible target (volume/watertight guard) → exit 1 unchanged; `Set colour "Box 1" → #C0392B.` reads back from 3MF as `#C0392B`.
15. **Undo/redo:** script prints `Undo: Boolean — Subtract.`, `Redo: Boolean — Subtract.`; `Nothing to undo.` and `Nothing to redo.` are exit 0 no-ops (D3); undo-all → scene digest equals initial, redo-all → equals final; new command after undo clears redo; operands restored by undo of a boolean.
16. **`.fettle`:** `Saved scene: 4 objects → out/model.fettle.`; `Opened out/model.fettle — 4 objects, format version 1.`; save twice → byte-identical; save→open→export hashes identical to pre-save export; hand-edited `version: 2` → exact newer-Fettle message, exit 2, scene unchanged; truncated/bad-JSON `.fettle` → corrupt message, exit 2; missing payload → incomplete message.
17. **Full workflow:** script imports two broken corpus models, repairs both (`Repaired ... 0 remaining. Mesh is watertight.`), boolean, add box, subtract cylinder, emboss, cut, exports STL + 3MF, saves `.fettle`; exit 0, last line `Script finished — {n} commands, 0 errors.`; all exports strict watertight; run twice → identical artifact hashes; `--json` report validates as `fettle.run-report/1`.
18. **Streams/JSON/output paths/typography:** with `--json out/run.json`, stdout contains only header + one line per command + final line (no raw JSON); stderr empty on success unless progress; `-o outdir` puts `save`/`export` files there; input paths resolve script dir first, then `-o` dir (D10) so save-then-open in one run works; result lines print relative paths, never absolute unless the script gave one (D11); JSON `bbox_mm` rounded to 3 decimals; `--font-dir fonts` resolves a bare `font: "Test.ttf"`; every stdout line follows the house style (em dash —, ×, →, mm³; no ASCII `->`, `mm^3`, or `x` for dimensions).

## 6. `fettle.run-report/1` (the `--json` file)

```json
{
  "schema": "fettle.run-report/1",
  "script": "script.json",
  "unit": "mm",
  "unit_scale_to_mm": 1.0,
  "status": "ok",
  "commands_total": 12, "commands_run": 12, "errors": 0, "failed_command": null,
  "commands": [
    {"index": 1, "cmd": "import", "status": "ok", "result": "Imported \"body\" — 2,516 tris (stl). Not watertight (run repair).", "object_ids": [1]}
  ],
  "scene": {
    "objects": [
      {"id": 1, "name": "Box 1", "kind": "box", "parent": null, "colour": null, "visible": true,
       "triangles": 12, "bbox_mm": [-15, -10, 0, 15, 10, 10], "transform": [1,0,0,0, 0,1,0,0, 0,0,1,0, 0,0,0,1]}
    ]
  },
  "undo_depth": 0, "redo_depth": 0,
  "outputs": ["out/model.fettle", "out/final.stl"]
}
```

`status`: `ok` | `operation_failed` | `error`; `commands[].status`: `ok` | `error` | `skipped`; `commands[].result` is the exact human line (or error message). Object `id`s are the stable integer ids used by `#<id>` refs; `parent` is the parent group id or null; `transform` is the 4x4 column-major matrix; colours `#RRGGBB` or null; `bbox_mm` values are rounded to 3 decimal places. On failure, `scene` reflects the state after the last successful command (failed command not applied).

## Rulings applied (D1–D6, D8–D13)

- **D1:** boolean rule as stated above (primary = first target; subtract = primary − union(rest); merge/intersect all; result keeps primary slot/name; empty result = honest `empty`, exit 0); documented divergence from 3D Builder's interactive Subtract gesture.
- **D2:** `fettle run` lines and the help block follow Phase 1 typography (—, ×, →, −, mm³, –); ASCII-only dropped; check 18 asserts house style instead.
- **D3:** empty-stack `undo`/`redo` are successful no-ops (exit 0, `Nothing to undo.` / `Nothing to redo.`, scene unchanged).
- **D4 + D9:** test font `/usr/share/fonts/TTF/DejaVuSans.ttf`; `emboss.size` = font em size in mm (glyphs scale proportionally; ±15% ink-area band unchanged).
- **D5:** settle default = largest planar face (ties → lowest face index); explicit `face` selector honored.
- **D6:** lithophane mapping as written (lighter → thinner, darker → thicker, back at z = 0, thickness in [min, max], resolution = mm per sample default 0.5, `invert` flips).
- **D8:** hollow no-cavity rejection as written above (inner empty or `(outer − inner) / outer < 1e-4` → exit 1, scene unchanged, exact error copy); box 20: t ≤ 9.9 passes, t ≥ 10 fails.
- **D10 + D11:** input paths resolve script dir first, then `-o` dir; outputs under `-o` (default script dir); relative paths printed in result lines unless the script gave an absolute path.
- **D12:** named faces are world-axis directions (top +z, bottom −z, left −x, right +x, front +y, back −y) for `emboss.placement.face` and `settle.face`; no aligned planar face → clean operation failure (`no planar left face was found to settle on.`); default settle unaffected.
- **D13:** multi-target duplicate line `Duplicated 2 objects: "Target" → "Target copy", "Cutter" → "Cutter copy".`
- **P2 wording fixes:** stopping line pluralizes `command` (`1 command run`), simplify error copy, invalid-font error copy, JSON `bbox_mm` 3 decimals, header `1 command`.
