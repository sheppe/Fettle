# Phase 2 Research Memo (Verified Dec 16, 2026)

Verification basis: (a) 3D Builder evidence from Microsoft tutorials / workshop PDFs / hands-on guides (URLs inline); the app was removed from the Store July 2024, so no live-app test was possible. (b) manifold-rust 0.19.8 read from `~/.cargo/registry/src/*/manifold-rust-0.19.8` and exercised at runtime in scratch crate `p2api` (`mtest`). (c) ttf-parser 0.25.1 + lyon_tessellation 1.0.23 + image 0.25.10 compiled and run in `p2api` on installed fonts and a synthetic grayscale PNG. (d) SolidCraft source read from GitHub `tangency-labs/solidcraft` (Apache-2.0).

## 1. 3D Builder modeling semantics (reference product)

**Merge / Subtract / Intersect** (Edit menu; buttons appear with 2+ solids selected — Microsoft Q&A https://learn.microsoft.com/en-us/answers/questions/5726528):
- **Merge**: all selected solids are boolean-unioned into one object; non-selected objects untouched (i.materialise tutorial; Sculpteo; creallo.com/ko/blog/posts/3d-builder-combine-boolean; techresort.org/wp-content/uploads/2020/07/2107A-3D-printing.pdf).
- **Intersect**: all selected solids are intersected (only common overlap survives); one object; non-selected untouched (i.materialise; creallo).
- **Subtract — the verified 3D Builder rule is "selected = cutter", not "first selected = base"**: with multiple objects present you deselect the body to keep and select ONLY the cutting object(s); Edit → Subtract removes the selected cutter's volume from every unselected solid it overlaps and deletes the cutter(s).
  - TechResort PDF (2020): "Now with ONLY the cylinder selected, click on 'Edit' -> 'Subtract'. This subtracts the cylinder from everything else…"
  - OER Commons coffee-mug tutorial: "Make sure the long cylinder is selected, go to the Edit menu… press Subtract. You should now have a large hole in the middle of the mug."
  - Bambu Lab forum (2025): "Place the two objects, unselect the main body, select the cutout body, 'subtract'." (forum.bambulab.com/t/is-it-possible-to-disable-stl-download-option-for-a-model/186246)
  - Creallo guide: "선택한 모델이 차집합 도구가 된다" (= the selected model becomes the subtraction tool); examples select only the tool cylinder. Also notes a quirk: identical coincident target/tool fails → resize the tool.
  - CyberFox guide & sensazioni.org guide say the same (selected object = cutter, removed from any unselected intersecting object).
- **Multi-selected Subtract**: when 2+ are selected together nothing authoritative says which is the base. A Microsoft Q&A answer (independent advisor, 2026) says "select two or more objects, then Edit > Subtract" without naming a primary; one low-authority blog (eathealthy365.com) claims "select the base first, ctrl-click cutter; order matters". **UNVERIFIED**. Similarly which list position the merged object takes is undocumented (UNVERIFIED).
- **Fettle ruling recommendation** (deterministic, matches Phase 2 gate P2-C formulas and P2-B "primary = first selected"): command takes ordered solid ids; `primary = ids[0]` survives.
  - `merge([A,B,C]) = A ∪ B ∪ C` → primary slot.
  - `subtract([A,B,C]) = A − (B ∪ C)` → primary slot; operands consumed.
  - `intersect([A,B,C]) = A ∩ B ∩ C` → primary slot.
  - <2 solids or non-solid operand → clean error, scene unchanged. UI may additionally implement 3D Builder's 1-selected-cutter gesture by treating all unselected overlapping solids as targets — document both in UX; the script form uses ordered ids (not 3D Builder's select-the-cutter), so UX must state it explicitly.

**Plane cut (3D Builder calls it "Split")** — Edit → Split: on-screen cutting plane, position + rotation adjustable by gizmo or numeric fields; three options **Keep Top / Keep Bottom / Keep Both**; Keep Both produces two separate objects; kept parts are closed solids (implied; capping not explicitly stated in sources → needs runtime test). Sources: sculpteo.com/en/tutorial/3d-builder-tutorial/ (Keep Top/Bottom/Both, plane rotate), bitfab.io/blog/3d-builder-mega-guide-what-is-it-whats-it-for/ (position+angle, two separate pieces; export both in one 3MF), windowscentral.com/how-split-3d-model-3d-builder ("Keep Both … Select Cut … Done"), imagination-3d.com tutorial. Gate mapping: `split_by_plane(normal, offset)` returns (part in +normal direction, opposite) — "keep top" = +normal side.

**Hollow** — Edit → Hollow: single numeric wall **thickness** (context menu "thickness of the shell you want to leave"; 1–2 mm suggested for miniatures; no drain-hole/open option found in any source — UNVERIFIED whether any version had one). Closed inner void; "you won't see any difference without an X-ray view" (cyber-fox.net; bitfab.io). Gate requires inner shell = inward offset t, subtract; report method `offset` or `sdf_fallback`.

**Emboss** — Edit → Emboss: text input, font picker, projection mode **Planar / Cylindrical / Spherical**, move/position and scale on the model, extrusion height/depth via the scale gizmo (tutorials: "set height to 100%", "drag the green arrow to increase the extrusion of the text"); also symbol/logo patterns ("contour emboss is used to add text and a logo", Microsoft Learn 3D Builder Tutorial Part 4: learn.microsoft.com/en-us/shows/3d-printing/3d-builder-tutorial-part-4-building-3d-models-edit-mode). Explicit raised-vs-engraved toggle in 3D Builder **UNVERIFIED** from sources; Fettle gate requires both (raised = union, engraved = subtract).

**Settle** — Object → Settle: previews the resting position; auto-chooses a stable resting face (and lets the user click a different face to choose the stance), accepts → object sits flat on the build plate (min z = 0), standing without supports. Sources: sculpteo, techresort PDF ("place your object flat on the floor"), windowscentral (settle after split), i.materialise ("check the stability… will stand upright or fall over"). Proposed deterministic rule for Fettle: group triangles into planar clusters by normal (dot ≥ 0.9999) + connectivity; score = total cluster area; pick max (tie-break: lowest centroid z); rotate cluster normal → −Z; translate so bbox min z = 0. Verify bbox min z = 0 ±1e-6, normal = −Z, volume preserved (gate P2-D).

**Image → relief / lithophane** — Open → Load Image (BMP/JPG/PNG/TGA): converts luminance to height with a depth/height scale gizmo and an **Invert** toggle (sculpteo: "Select the inverse button to keep the inverted part of the image. Go to the Scale button to adjust the height of the letter"). 3D Builder has no dedicated lithophane mode; Fettle maps lighter = thinner (per gate) with invert option.

**Snapping** — automatic object-to-object snapping when moved close ("the object … should automatically move, or 'snap', to the correct position when it is close to it"; "move it so that it 'snaps' to the corner of our odd shaped plate" — techresort PDF); grid snapping; Settings has a **collision** toggle to stop objects merging (thewindowsclub.com). 3D Builder does not name vertex/centre snap modes; Fettle defines grid + vertex-to-vertex + centre-to-centre (idempotent, exact on hit) per P2-A.

**Units** — Settings lets the user choose unit size (mm / cm / in; tutorials use mm). **Group / Ungroup** — right-pane Group button creates a logical group (objects keep separate transforms; Group does not boolean — OER coffee-mug tutorial groups mug + handle); **Merge** is the boolean union and its result cannot be ungrouped ("if you have overlapped the objects correctly the 'Ungroup' button should be grayed out" — imagination-3d.com tutorial). Nested groups in Fettle per charter (3D Builder nested groups UNVERIFIED).

## 2. manifold-rust 0.19.8 API facts (source-read; runtime results marked ✓)

**Primitives** (src/manifold_shape.rs):
- `Manifold::cube(size: Vec3, center: bool) -> Self` — `center=false` → `[0,size]`; `center=true` → centred.
- `Manifold::cylinder(height: f64, radius_low: f64, radius_high: f64, circular_segments: i32) -> Self` — Z axis, base at z=0; `radius_high = 0` is a valid **cone** ✓ (`cylinder(10,5,0,64)` → 261.379 mm³ vs analytic 261.799, 126 tris). `cylinder_centered(height, r_low, r_high, segments, center: bool)`.
- `Manifold::sphere(radius: f64, circular_segments: i32) -> Self` — subdivided octahedron, tris = `8 * ceil((seg+3)/4)²` (32 → 512); **32-seg volume is −2.22%** (511.90 vs 523.60 ✓) → use ≥64 segs or an in-house UV sphere for the 1% analytic gate.
- `Manifold::tetrahedron() -> Self` (fixed shape); `Manifold::hull(points: &[Vec3]) -> Self`; `convex_hull(&self) -> Self`; `hull_manifolds(&[Self]) -> Self`.
- `Manifold::extrude(cross_section: &Polygons, height: f64, n_divisions: i32, twist_degrees: f64, scale_top: Vec2) -> Self` — `Polygons = Vec<Vec<Vec2>>` (each contour CCW, first/last implicitly closed), extrudes +Z, `scale_top=(0,0)` makes a cone; no separate holes argument (use `CrossSection`).
- `Manifold::revolve(cross_section: &Polygons, circular_segments: i32, revolve_degrees: f64) -> Self` — revolves around Y ("becomes Z"), keeps positive-x part, clips at axis; torus = circle cross-section offset from axis, 360°.
- **No named cone/torus/wedge constructors** — build from cylinder(r_high=0), revolve, extrude, or hull. Primitives should be generated deterministically (in-house geom or these constructors) and analytic-checked.
- `CrossSection` (2D): `square(size)`, `circle(radius, segments)`, `from_polygon_with_fill_rule(polygon: Vec<Vec2>, fill_rule: i32)` (0=EvenOdd, 1=NonZero, 2=Positive, 3=Negative), `from_polygons_fill(Polygons)`, `offset(delta: f64) -> Self` + `offset_with_params(delta, join_type /*0 Sq,1 Round,2 Miter,3 Bevel*/, miter_limit, circular_segments)`, `to_polygons() -> Polygons`, `area()`, `num_contour()`. Custom polygon extrusion: `CrossSection::from_polygon_with_fill_rule(contours, 0)` → `.to_polygons()` → `Manifold::extrude(&poly, h, 0, 0.0, Vec2::new(1.0,1.0))`.

**n-ary booleans** (src/manifold_boolean.rs):
- `Manifold::boolean(&self, other: &Self, op: OpType) -> Self`; `OpType::{Add, Subtract, Intersect}`; `union/difference/intersection(&other)`; `_with_engine(other, op, BooleanEngine::{Exact,Robust,Auto})`; `_with_token`, `_with_progress`; operators `+ - ^`.
- `Manifold::batch_boolean(manifolds: &[Self], op: OpType) -> Self` — **pairwise LEFT FOLD** `((m0 op m1) op m2)…` (source lines 64–75; not a parallel n-ary kernel). Verified ✓: 3-box union vol 2000.0; `A−B−C == batch_boolean(Subtract) == A−(B∪C) == 250.000000`; subtract supports A−B−C… via fold or `A.difference(&B.union(&C))`. Truly n-ary: `manifold_rust::csg_tree::CsgNode::op_n(op, Vec<CsgNode>)` + `.evaluate()` → `ManifoldImpl` → `Manifold::from_impl(imp)`.
- Empty result is **not an error**: disjoint `intersection` ✓ `status()==NoError, is_empty()==true, volume()==0`; `A.difference(&A)` ✓ same; disjoint `A.difference(&far)` returns A unchanged ✓. Check `status()` for real errors and `is_empty()` to report an honest empty result.
- Plane cut: `split(&self, cutter: &Self) -> (intersection, difference)`; `split_by_plane(&self, normal: Vec3, origin_offset: f64) -> (Self, Self)` = (in direction of normal, opposite); ✓ on `[0,10]³` with normal (0,0,1), offset 5.0 → both halves vol 500.0, NoError. `trim_by_plane(normal, origin_offset) -> Self` keeps the +normal side.

**Offset / thickening — NOT exposed in 0.19.8.** No `Manifold::offset`/`thicken`; only 2D `CrossSection::offset`, `minkowski_sum`/`minkowski_difference`, `try_convex_erosion/try_dilate_by_convex/try_erode_by_convex` (convex tool only), and SDF `level_set`. Realistic hollow strategies:
1. **Primary — in-house inward vertex offset**: move each vertex along its angle-weighted vertex normal (area/angle weighted, outward) by −t; rebuild indexed mesh; validate with kernel import + `is_empty()==false` + `has_self_intersections()==false` + `volume(inner) < volume(outer)` and strict watertight; then `outer.difference(&inner)`. Exact for box 20/t=2 (16³ inner → 3904 mm³ ✓ per gate); fast; fails on thin features, sharp concave corners, self-intersection on curved/thin shells → fall back.
2. **Fallback — SDF**: sample signed distance to the repaired outer mesh with **parry3d-f64 0.31.1** (already a workspace dep; `TriMesh` closest-point projection + ray-parity sign; or the `mesh_to_sdf` crate 0.4.0, MIT/Apache) and extract the inner shell with `Manifold::level_set(|p| sdf_in(p) - t, bounds: types::Box{min,max}, edge_length)` — **SDF sign: positive = inside** (src/sdf.rs doc), marching tetrahedra on a BCC grid. Verified ✓ `level_set(5-|p|, [-6,6]³, 1.0)` → NoError, vol 517.69 vs 523.60, 1320 tris, 662 verts, genus 0. Then `outer.difference(&inner)`. Choose `edge_length` ~ t/2 or min feature / 2; grid cost ~(bbox/edge)³ — needs runtime test on a 30 mm box at edge 0.5–1.0.
3. Other crates checked: `fast-surface-nets` 0.2.1 (MIT/Apache, 85k dl), `isosurface` 0.0.4 (Apache, 34k dl, 0.0.x), `marching-cubes` 0.1.2 (MIT, 8k dl) — all small/low-maintenance. **Recommendation**: use manifold-rust's own `level_set` (already a dependency, outputs a manifold mesh directly, has tolerance/cancel support) rather than adding a marching-cubes crate; report method `offset` vs `sdf_fallback` and validate the final hollow with kernel + `has_self_intersections()`.

**Simplify / properties / stats** (src/manifold.rs, src/types_meshgl.rs):
- `simplify(&self, tolerance: f64) -> Self` (0 = keep current tolerance; collapses topology); `set_tolerance(&self, tol) -> Self`; `get_tolerance()`, `get_epsilon()`.
- `set_properties<F: Fn(&mut [f64], Vec3, &[f64])>(&self, num_prop: usize, prop_func: F) -> Self` — per-vertex extra props; ✓ `set_properties(1, |new,pos,_| new[0]=pos.z)` exports `num_prop = 3+1 = 4`. `MeshGL`/`MeshGL64` fields: `vert_properties` (num_prop floats per vertex), `tri_verts`, `face_id: Vec<I>` (caller-chosen region id per triangle, `face_id.len()` must equal `num_tri` on import or `FaceIdWrongLength`; survives from_mesh_gl64 and is carried through booleans as `tri_ref.face_id`), `run_index: Vec<I>`, `run_original_id: Vec<u32>`, `run_transform`, `merge_from_vert`/`merge_to_vert`, `halfedge_tangent`, `tolerance`. ✓ after `set_properties`: `face_id.len()==num_tri`, `run_index.len()==2`, `run_original_id.len()==1` for a single-origin solid.
- Stats: `status() -> Error` (NoError, NotManifold, NotClosed, NonFiniteVertex, Cancelled, …), `is_empty()`, `num_vert()`, `num_tri()`, `num_edge()`, `volume() -> f64` (absolute value), `surface_area()`, `genus() -> i32` (`1 − χ/2`, χ = V−E+F), `bounding_box() -> types::Box{min,max}`, `has_self_intersections() -> bool`, `num_degenerate_tris()`, `original_id()`, `decompose() -> Vec<Self>`, `compose(&[Self]) -> Self` (concatenate disjoint parts, no boolean), `export`: `get_mesh_gl64(-1)` / `get_mesh_gl(0)`; `Manifold: Clone + Send + Sync`, `parallel` feature (rayon).

## 3. Text + data pipeline crates (versions verified on crates.io; APIs compiled unless noted)

| crate | latest | licence | MSRV | notes |
|---|---|---|---|---|
| ttf-parser | 0.25.1 | MIT OR Apache-2.0 | 1.63 | outline/advance; no shaping needed |
| lyon_tessellation | 1.0.23 | MIT OR Apache-2.0 | none | re-exports lyon_path 1.0.19 as `lyon_tessellation::path`; `lyon` facade 1.0.19 |
| image | 0.25.10 | MIT OR Apache-2.0 | 1.88 | `default-features=false, features=["png"]` ✓ |
| serde / serde_json | 1.0.230 / 1.0.157 | MIT OR Apache-2.0 | — | already in Cargo.lock (geom/repair) |
| proptest | 1.12.0 | MIT OR Apache-2.0 | 1.88 | already added by engineer as dev-dep in crates/ops + crates/scene (= "1.12.0") |
| bincode / postcard | 3.0.0 / 1.2.0 | MIT / MIT OR Apache-2.0 | 1.85 / 1.85 | alternatives only (see below) |
| parry3d-f64 | 0.31.1 | Apache-2.0 | none | already in workspace (repair/thickness.rs); do not add parry3d f32 |

Workspace `Cargo.toml` has no `rust-version`; current toolchain rustc 1.100.1. Highest new MSRV is image/proptest 1.88 (zip 9.9.0 already requires 1.89).

**ttf-parser 0.25.1**: `Face::parse(&data: &[u8], index: u32) -> Result<Face, FaceParsingError>`; `face.units_per_em() -> u16`; `face.ascender() -> i16`; `face.descender() -> i16`; `face.glyph_index(c: char) -> Option<GlyphId>`; `face.glyph_hor_advance(gid: GlyphId) -> Option<u16>` (font units); `face.outline_glyph(gid, &mut dyn OutlineBuilder) -> Option<Rect>`; `OutlineBuilder` methods `move_to(x,y)`, `line_to(x,y)`, `quad_to(x1,y1,x,y)`, `curve_to(x1,y1,x2,y2,x,y)`, `close()`, all f32 font units, y-up; TrueType emits quadratic curves, CFF cubic. Space returns `bbox=None` and emits no contours. Simple advance sum is enough (no kerning required for the gate).

**lyon_tessellation 1.0.23 — compiled + run** on DejaVuSans (results: 'A' 2 contours/11 tris, '8' 3 contours/176 tris, 'O' 2 contours/120 tris; EvenOdd):
```rust
use lyon_tessellation::math::Point;
use lyon_tessellation::path::path::Builder as PathBuilder;
use lyon_tessellation::path::Path;
use lyon_tessellation::geometry_builder::BuffersBuilder;
use lyon_tessellation::{FillOptions, FillRule, FillTessellator, FillVertex, VertexBuffers};
use ttf_parser::{Face, GlyphId, OutlineBuilder};

struct ToPath { b: PathBuilder, s: f32, contours: usize }
impl ToPath {
    fn p(&self, x: f32, y: f32) -> Point { Point::new(x * self.s, y * self.s) }
}
impl OutlineBuilder for ToPath {
    fn move_to(&mut self, x: f32, y: f32) { self.contours += 1; self.b.begin(self.p(x, y)); }
    fn line_to(&mut self, x: f32, y: f32) { self.b.line_to(self.p(x, y)); }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) { self.b.quadratic_bezier_to(self.p(x1, y1), self.p(x, y)); }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        self.b.cubic_bezier_to(self.p(x1, y1), self.p(x2, y2), self.p(x, y));
    }
    fn close(&mut self) { self.b.close(); }
}
fn glyph_tris(face: &Face, data_ok: bool, c: char, size_mm: f32) -> Option<(Vec<[f32; 2]>, Vec<u32>)> {
    let gid = face.glyph_index(c)?;
    let mut tp = ToPath { b: Path::builder(), s: size_mm / face.units_per_em() as f32, contours: 0 };
    if face.outline_glyph(gid, &mut tp).is_none() && tp.contours == 0 { return None; }
    let path = tp.b.build();
    let opts = FillOptions::default().with_fill_rule(FillRule::EvenOdd).with_tolerance(0.005);
    let mut geom: VertexBuffers<[f32; 2], u32> = VertexBuffers::new();
    FillTessellator::new()
        .tessellate_path(&path, &opts, &mut BuffersBuilder::new(&mut geom, |v: FillVertex| v.position().to_array()))
        .ok()?;
    Some((geom.vertices, geom.indices))
}
```
Notes: `FillOptions::default()` is already EvenOdd; **EvenOdd** is the right rule for glyph counters ('A','8','O' outline contour counts are 2/3/2 in every test font; counters come out as holes, verified by contour counts + tessellation). Default tolerance 0.1 (mm) is too coarse for 10 mm text — use 0.005–0.02. `VertexBuffers<[f32;2], u32>` gives 2D triangle soup in mm. Counters are preserved by the tessellator (never triangulate contour-by-contour with ear clipping — nesting decides holes). Extrusion: either in-house prism (front z=depth CCW, back z=0 reversed, side quads on edges used once) or `CrossSection::from_polygon_with_fill_rule` per glyph contour with fill rule EvenOdd → `Manifold::extrude` → kernel union (raised) / subtract (engraved). Emboss boolean on dense text needs runtime test.
**image 0.25.10** — compiled + run: `image::ImageReader::new(std::io::Cursor::new(&bytes)).with_guessed_format()?.decode()?.to_luma8()`; `gray.width()`, `gray.height()`, `gray.get_pixel(x,y).0[0]`; decoded a synthetic 4×4 grayscale PNG (values 0/85/170/255) correctly. Use `default-features = false, features = ["png"]`.

**`.fettle` binary payload — recommendation: in-house deterministic container, no bincode/postcard.** The JSON scene graph (`serde_json`, `format:"fettle-project"`, `version:1`) plus a raw little-endian payload makes independent tester verification trivial in Python (`struct`) and guarantees deterministic bytes:
```
magic b"FETTLE\x00\x01" (8 B) | u32 LE json_len | JSON scene graph | binary blob
JSON: { format:"fettle-project", version:1, ..., "meshes":[{"id","vert_count","tri_count","offset","byte_len"}] }
blob per mesh: positions f64 LE (3N × 8 B) then tris u32 LE (3M × 4 B)
```
Parser rules: check magic, read json_len with cap (e.g. ≤ 64 MiB), parse JSON, reject `version > 1` with plain-language "saved by a newer Fettle" error (gate requires reject; keep an explicit `match version { 0 => Err(unsupported older), 1 => load_v1 }` hook), validate offsets/lengths against file size with checked arithmetic, cap counts vs byte_len, reject non-finite floats or allow bits, reject trailing bytes; save twice → byte-identical (fixed struct field order, no HashMap iteration). Alternatives if a serializer is preferred: bincode 3.0.0 (MIT, MSRV 1.85 — non-self-describing, 1.x/2.x/3.x incompatible) or postcard 1.2.0 (MIT/Apache, MSRV 1.85) — both add a dependency and opaque binary for the independent verifier; not recommended.

## 4. Test fonts → `docs/phase2/fonts.json`

All installed locally, licences checked in `/usr/share/licenses/` + pacman, metrics measured with the verified pipeline above (10 mm/em, tolerance 0.005): **primary DejaVu Sans** `/usr/share/fonts/TTF/DejaVuSans.ttf` (Bitstream Vera + PD, 759,720 B, upem 2048, A/8/O contours 2/3/2, advances 1401/1303/1612, tris 11/176/120); DejaVu Sans Bold (same licence); **fallback Liberation Sans Regular** `/usr/share/fonts/liberation/LiberationSans-Regular.ttf` (OFL 1.1, 410,820 B, upem 2048); Noto Sans Regular `/usr/share/fonts/noto/NotoSans-Regular.ttf` (upem 1000; Arch metadata OFL-1.1-no-RFN while installed LICENSE file text is Apache-2.0 — verify before redistribution). All four have Latin A/8/O with counters; full metrics in `fonts.json`.

## 5. SolidCraft format crate pattern (Apache-2.0, github.com/tangency-labs/solidcraft)

`crates/format/README.md` + `.agents/skills/solidcraft-file-formats/SKILL.md`: files start with `"format": "<prefix>N"`; one `Family` per file kind; old files are brought forward only by **step functions** `fn(&mut serde_json::Value) -> Result<(), E>` chained N → N+1 → current; app code only knows the current format. Format changes are one file each: `v<N>/<change>.rs` (folded at release) or `pending/<change>.rs` while unreleased (written into `format_pending` names so a later build runs only missing steps). Newer files are detected by number past this build's or unknown change names (`Family::newer`) and opened with a warning while preserving unknown fields/sections (`NewerFile`). Binary payloads live in a ZIP container: `document` JSON + content-addressed `blobs/<sha256>.<ext>` + `container.json`, with explicit `Limits` (entries, expanded size, per-part bytes). Fettle borrows: explicit `format`+`version` tag, per-version `load_v1`/migration hook functions, a documented step chain for future versions, and hard structural limits; per Phase 2 gate, a newer/unknown version is **rejected** with a plain-language error rather than opened (simpler than SolidCraft's open-and-preserve).

## 6. Needs runtime test

- 3D Builder multi-selected Subtract primary rule cannot be confirmed (app removed July 2024); Fettle's ordered-id rule is a documented convention (section 1).
- Hollow offset failure fixture and SDF fallback perf/quality on real meshes; `level_set` edge_length choice; validation of hollow output with `has_self_intersections()`.
- Exact analytic-volume tolerance at chosen default segment counts (sphere 32-seg is −2.22%; choose ≥64 or UV sphere).
- Emboss: boolean robustness on multi-glyph text; `face_id`/properties survival through booleans; `split_by_plane` miss (plane outside bbox) behavior; `simplify` volume error.
- Deterministic `.fettle` container parser fuzz target.
