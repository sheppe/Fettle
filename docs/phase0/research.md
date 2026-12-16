# Phase 0 Research Memo (Verified Dec 16, 2026)

Sources: crates.io API, crate source tarballs (manifold-rust 0.19.8, spade 2.15.1), GitHub READMEs/raw files, Hugging Face dataset API, and a scratch Cargo project compiled + run against the real crates (`manifold-rust =0.19.8 features=["parallel"]`, `spade =2.15.1`). Anything not executed/verified is tagged UNVERIFIED or "needs runtime test".

## 1. manifold-rust (MOST IMPORTANT)

- Latest on crates.io: **0.19.8** (max_stable_version, 2026-12-16; repo github.com/larsbrubaker/manifold-rust; Apache-2.0; lib name `manifold_rust`; edition 2021; MSRV 1.77; features: `parallel = ["dep:rayon"]`, no default features). Pure-Rust port of Manifold C++ v3.5.4 + an original "robust" engine.
- Cargo line (verified compiles):
  `manifold-rust = { version = "0.19.8", features = ["parallel"] }` (README suggests "0.19"; 0.19.8 is current). `parallel` = bit-identical results, ~2× on heavy booleans (README).
- Mesh types (`manifold_rust::types`): `MeshGL = MeshGLP<f32,u32>`, `MeshGL64 = MeshGLP<f64,u64>`. Fields: `num_prop` (>=3; 3 = positions only), `vert_properties: Vec<P>` flat [x,y,z,...], `tri_verts: Vec<I>` (3/tri, CCW from outside), optional `face_id`, `run_index`, `run_original_id`, `run_transform`, `merge_from_vert`/`merge_to_vert`, `halfedge_tangent`, `tolerance`. Construct: `MeshGL { num_prop: 3, vert_properties, tri_verts, ..Default::default() }`.
- Constructors (src/manifold_meshgl.rs; failure ⇒ EMPTY manifold carrying `status()`):
  - `Manifold::from_mesh_gl(&MeshGL) -> Manifold` — strict (C++ path): requires strictly manifold (closed, paired, orientable) input; else `Error::NotManifold`.
  - `Manifold::from_mesh_gl64(&MeshGL64)` — strict path, f64 lossless.
  - `Manifold::from_mesh_gl_robust(&MeshGL)` / `from_mesh_gl64_robust(&MeshGL64)` — accepts closed + orientable triangle soup (`status()==NoError`); open/non-orientable ⇒ `Error::NotClosed`. Soup supports booleans with `Robust`/`Auto`, transforms, export; pairing-dependent ops return `NotManifold`.
  - `Manifold::from_mesh_glp::<P,I>(&MeshGLP<P,I>)` and `from_mesh_glp_robust::<P,I>(&MeshGLP<P,I>)` — generic; `MeshGLP<f64,u32>` avoids f32 narrowing while keeping u32 indices.
- `types::Error`: NoError, NonFiniteVertex, NotManifold, VertexOutOfBounds, PropertiesWrongLength, MissingPositionProperties, MergeVectorsDifferentLengths, MergeIndexOutOfBounds, TransformWrongLength, RunIndexWrongLength, FaceIdWrongLength, InvalidConstruction, ResultTooLarge, InvalidTangents, Cancelled, NotClosed. Import validation: num_vert<4 || num_tri<4 ⇒ NotManifold/NotClosed; num_prop<3 ⇒ MissingPositionProperties; non-finite ⇒ NonFiniteVertex; tri index OOB ⇒ VertexOutOfBounds; face_id len mismatch ⇒ FaceIdWrongLength. ALWAYS check `.status()` on operands AND results (a failed import is absorbed as empty geometry).
- Engines (`types::BooleanEngine`): `Exact` (default; C++ port; requires strictly manifold operands), `Robust` (exact rational arithmetic, Barki et al. 2015 arrangement; accepts closed orientable soup, non-manifold, doubled sheets, self-intersections; slower; tessellation may differ), `Auto` (Exact unless an operand came through `from_mesh_gl*_robust`, then Robust). Global default: `BooleanConfig::set_default_engine(BooleanEngine::Auto)` / `default_engine()` / `reset_to_defaults()` (atomic, process-wide).
- Booleans (src/manifold_boolean.rs): `union(&other)`, `difference(&other)`, `intersection(&other)`; `*_with_engine(other, engine)`; `boolean(other, OpType::{Add,Subtract,Intersect})`; `batch_boolean(&[Self], OpType)` — source is a pairwise LEFT FOLD, NOT a parallel n-ary kernel (README's "n-ary" = CSG tree); n-ary: `manifold_rust::csg_tree::CsgNode::op_n(op, Vec<CsgNode>)` + `.evaluate()` (returns `ManifoldImpl` → `Manifold::from_impl`); operators `+`/`-`/`^`; `split`, `split_by_plane`, `trim_by_plane`; `compose(&[Self])` concatenates disjoint parts without boolean; `decompose() -> Vec<Self>`. Cancellation/progress: `boolean_with_engine_and_token(..., Option<&CancelToken>)`, `boolean_with_engine_and_progress(..., Option<&ProgressReporter>)`; `CancelToken` in `manifold_rust::cancel`.
- Read back: `result.get_mesh_gl(0) -> MeshGL` (or `get_mesh_gl64`, `get_mesh_glp::<f64,u32>(0)`): `vert_properties`, `tri_verts`, `num_prop`, `tolerance`. `normal_idx` >=0 only matters when extra props recorded as normals exist (pass 0 or -1). Also `num_vert()`, `num_tri()`, `volume()` (f64, always abs), `surface_area()`, `genus()`, `bounding_box()`, `get_tolerance()`, `get_epsilon()`, `num_degenerate_tris()`, `simplify(tolerance)`, `set_tolerance(t)`, transforms `translate/rotate/scale/transform/mirror`.
- Repair utilities (src/manifold_robust.rs): `has_self_intersections() -> bool` (cached BVH exact self-query); `repair_orientation() -> Self` (rewinds inside-out shells, preserves voids, keeps tri count/properties); `rebuild_solid(WindingRule::{Positive,Nonzero}) -> Self` (exact arrangement + winding rebuild: dissolves interior walls, resolves self-intersections, T-junctions, duplicated/coincident sheets, >2 faces per edge; requires closed+orientable input — open soup never enters (NotClosed); changes tri/vert counts). WindingRule is robust-only; `Auto` routes to Robust when rule = Nonzero.
- Minimal snippet — VERIFIED COMPILES AND RUNS (output: `10 verts, 16 tris, vol 0.1510`):
```rust
use manifold_rust::linalg::Vec3;
use manifold_rust::manifold::Manifold;
use manifold_rust::types::{BooleanEngine, Error, MeshGL, OpType};

fn to_mesh_gl(verts: &[[f32; 3]], tris: &[[u32; 3]]) -> MeshGL {
    MeshGL {
        num_prop: 3,
        vert_properties: verts.iter().flatten().copied().collect(),
        tri_verts: tris.iter().flatten().copied().collect(),
        ..Default::default()
    }
}

fn main() {
    let verts = [[0.0f32, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let tris = [[0u32, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]];
    let mesh = to_mesh_gl(&verts, &tris);

    let a = Manifold::from_mesh_gl(&mesh); // strict; Error::NotManifold if open/non-manifold
    assert_eq!(a.status(), Error::NoError);

    let cutter = Manifold::cube(Vec3::new(0.5, 0.5, 0.5), true);
    let out = a.difference_with_engine(&cutter, BooleanEngine::Auto);
    assert_eq!(out.status(), Error::NoError);

    let gl = out.get_mesh_gl(0);
    println!("{} verts, {} tris, vol {:.4}", gl.num_vert(), gl.num_tri(), out.volume());

    let merged = Manifold::batch_boolean(&[a.clone(), cutter.clone()], OpType::Add);
    assert_eq!(merged.status(), Error::NoError);

    let soup = Manifold::from_mesh_gl_robust(&mesh);
    assert_eq!(soup.status(), Error::NoError);
    let rebuilt = soup.rebuild_solid(manifold_rust::types::WindingRule::Positive);
    assert_eq!(rebuilt.status(), Error::NoError);
}
```
- Verified runtime facts: closed tetra strict NoError vol 0.166667; `get_mesh_gl(0)`: num_prop=3, 4 verts/4 tris, tolerance=1.19e-7 (= f32::EPSILON × bbox scale 1); union/diff/intersection/`difference_with_engine(Auto)`/`batch_boolean`/`&m ^ &moved` all NoError; open mesh (3 of 4 faces): strict `NotManifold`, robust `NotClosed` (both empty); doubled coincident shell (4 duplicate faces, same verts): strict `NoError` vol 0.333333 (2× wrong!), robust `NoError` vol 0.333, `has_self_intersections()==true`, `rebuild_solid(Positive)` → vol 0.166667 / 4 tris, `repair_orientation()` stays 0.333; unwelded closed soup (12 verts): strict `NotManifold`, robust `NoError`; repeated-index degenerate tri `[0,0,1]`: strict NoError, 4 tris out (dropped on import); collinear T-junction vertex: strict `NotManifold`; all faces flipped: strict `NoError`, `volume()`=0.166667 (abs hides sign), `has_self_intersections()==false`; `assert_send_sync::<Manifold>()` compiles ⇒ `Manifold: Send + Sync + Clone` (auto traits, no unsafe impls; plain data). flip signed-volume check compiled, not run (needs runtime test).
- Pitfalls: (a) kernel is unit-agnostic — use mm; tolerances bbox-relative. (b) f32 `MeshGL` floors import/export tolerance at `f32::EPSILON * bbox.scale()`; for f64 use `MeshGLP<f64,u32>` + `from_mesh_glp`/`get_mesh_glp::<f64,u32>`; u64 indices truncate to 32-bit in kernel. (c) degenerate tris dropped silently at import; T-junction vertex rejects strict; doubled shells pass strict with 2× volume; all-flipped winding passes strict — detect/report these in `geom`/`repair`. (d) Robust engine slow on very large self-intersecting meshes (README: a handful of Thingi10K >120 s → `Cancelled`); use CancelToken/progress. (e) Pre-1.0 crate: pin in Cargo.lock; `crates/kernel` isolates churn. (f) Apache-2.0 dependency is MIT-compatible; preserve notice. (g) primitives: `Manifold::cube(Vec3, center: bool)` and `sphere(r, segments)` verified; others in `manifold_shape.rs` UNVERIFIED.

## 2. spade (CDT for hole filling)

- Latest: **2.15.1** (crates.io 2026-12-16; default feature `std`; MSRV 1.82.0 per CHANGELOG; edition 2021; MIT/Apache-2.0). Cargo: `spade = "2.15.1"`.
- API (src/cdt.rs, src/delaunay_triangulation.rs): `ConstrainedDelaunayTriangulation::<Point2<f64>>::bulk_load_cdt(vertices: Vec<Point2<f64>>, edges: Vec<[usize;2]>) -> Result<Self, InsertionError>` — preserves input vertex order; duplicate positions removed and edges rerouted (check `cdt.num_vertices() == loop.len()` or dedupe first). `num_inner_faces()`, `num_constraints()`, `inner_faces()` → FaceHandle; `face.vertices()` → `[VertexHandle;3]`; `v.fix().index(): usize`; `vertex.position() -> Point2<f64>`. Incremental: `insert`, `add_constraint(from,to)`, `add_constraint_edge(from,to)` (PANICS if new constraint intersects an existing one), `try_add_constraint`, `add_constraint_and_split`, `add_constraint_edges(iter, closed)` (panics on intersection), `is_constraint_edge`, `can_add_constraint`, `remove_constraint_edge`. Constraints must be weakly intersecting only (touch at endpoints OK).
- Minimal snippet — VERIFIED COMPILES AND RUNS (`5 tris, 6 input verts, 6 cdt verts`):
```rust
use spade::{ConstrainedDelaunayTriangulation, Point2, Triangulation};

fn main() -> Result<(), spade::InsertionError> {
    let boundary: Vec<Point2<f64>> = vec![
        Point2::new(0.0, 0.0), Point2::new(2.0, 0.0), Point2::new(2.0, 1.0),
        Point2::new(1.0, 1.0), Point2::new(1.0, 2.0), Point2::new(0.0, 2.0),
    ];
    let n = boundary.len();
    let edges: Vec<[usize; 2]> = (0..n).map(|i| [i, (i + 1) % n]).collect();
    let cdt: ConstrainedDelaunayTriangulation<Point2<f64>> =
        ConstrainedDelaunayTriangulation::bulk_load_cdt(boundary.clone(), edges)?;
    let tris: Vec<[u32; 3]> = cdt.inner_faces().map(|f| {
        let v = f.vertices();
        [v[0].fix().index() as u32, v[1].fix().index() as u32, v[2].fix().index() as u32]
    }).collect();
    println!("{} tris", tris.len());
    Ok(())
}
```
- Pipeline: boundary loop → best-fit plane (Newell normal or PCA; project onto orthonormal 2D basis `(u,v)`) → `bulk_load_cdt(projected, cycle_edges)` → `inner_faces()` indices map back to input 3D loop points (invert projection for added Steiner points `origin + x*u + y*v`) → filter faces outside the polygon.
- PITFALL (verified): CDT triangulates the convex hull, NOT the polygon interior. On a concave L-shape (6 verts) there were 5 inner faces, 1 with centroid (1.33,1.33) outside the L → 4 inside. Discard outside faces (centroid point-in-polygon, or flood-fill from outside across non-constraint edges). Liepa 2003: DP min-weight triangulation needs no CDT; spade is for the refinement step (add centroids, retriangulate, filter). Non-planar loops: check max plane deviation; self-intersecting projected loop ⇒ constraint conflict/panic — guard before calling.
- Simpler alternative: `earcutr = "0.5.0"` (MapBox earcut port, github.com/frewsxcv/earcutr) triangulates a simple 2D polygon directly (handles concave without inside-filter); no Steiner points/constraints. `lyon_tessellation::FillTessellator` (already planned for text emboss) is another 2D polygon fill option. Use spade only if Liepa-style CDT refinement is implemented.

## 3. Thingi10K access + licensing

- Old site https://ten-thousand-models.appspot.com/ returns HTTP 200; `/download.html` returns 404. Official mirrors per README (github.com/Thingi10K/Thingi10K): NYU Box, Hugging Face, Google Drive. Use Hugging Face: `https://huggingface.co/datasets/Thingi10K/Thingi10K`.
- VERIFIED by HF API + HEAD (no auth):
  - `raw_meshes/<file_id>.<ext>`: exactly 10,000 files (9,956 stl, 42 obj, 1 off, 1 ply); 38,849,490,179 B (38.85 GB) uncompressed; per-file min 84 B, median 468,234 B, p90 8,571,884 B, p99 55,434,695 B, max 255,978,626 B; 6,370 files ≤ 1 MB, 7,369 ≤ 2 MB, 8,472 ≤ 5 MB. Full `Thingi10K.tar.gz` = 9,616,033,688 B (9.6 GB); `Thingi10K_npz.tar.gz` = 4.09 GB.
  - Per-file URL: `https://huggingface.co/datasets/Thingi10K/Thingi10K/resolve/main/raw_meshes/100026.stl` → 302→200, `content-type: model/stl`, 68,170 B; `curl -L` works.
  - Metadata CSVs: `metadata/input_summary.csv` (240 KB, 10,000 rows): `ID` (= file_id, e.g. 100026), `Thing ID`, `License`, `Link` (original Thingiverse S3 URL), flags `No duplicated faces, Closed, Edge manifold, No degenerate faces, Vertex manifold, Single Component, PWN`. `metadata/geometry_data.csv` (3.6 MB, 10,000 rows): `file_id, num_vertices, num_faces, num_geometrical_degenerated_faces, num_combinatorial_degenerated_faces, num_connected_components, num_boundary_edges, num_duplicated_faces, euler_characteristic, num_self_intersections, num_coplanar_intersecting_faces, vertex_manifold, edge_manifold, oriented, total_area, ..., PWN, solid, ...`. `metadata/contextual_data.csv` (2,010 things): `Thing ID, Date, Category, Sub-category, Name, Author, License`. `metadata/file_ids.txt`.
  - License mix (input_summary.csv): CC-BY-SA 3680; CC-BY 2945; CC-BY-NC 1581; Attribution-NonCommercial-SA 975; NC-ND 330; GPL 202; CC0 99; Public Domain 88; CC-BY-ND 84; BSD 10; unknown_license 4; LGPL 2 ⇒ 7,026 permissive/attribution-compatible; 2,896 NC/ND; 4 unknown.
- Licensing: README — "The source code ... is licensed under the Apache License, Version 2.0. Each 'thing' in the dataset has its own license. Please refer to the `license` field." Local benchmark use with corpus gitignored/not redistributed is fine; record `file_id`, Thing ID, author, license, Link in `corpus/MANIFEST.md`; prefer the 7,026 BY/BY-SA/CC0/PD/GPL/BSD/LGPL subset; exclude NC/ND/unknown if corpus ever published. Engineering guidance, not legal advice.
- Known-corrupt IDs (README errata) — exclude: 49911 (truncated ASCII STL), 74463 (empty), 286163 (empty), 81313 (NURBS OBJ), 77942 (corrupt binary STL).
- Concrete fetch approach (metadata ~4.2 MB total; 200 files well under 300 MB when filtered ≤2 MB):
```sh
BASE=https://huggingface.co/datasets/Thingi10K/Thingi10K/resolve/main
mkdir -p corpus/thingi10k corpus/meta
for f in input_summary.csv geometry_data.csv contextual_data.csv; do
  curl -fsSL "$BASE/metadata/$f" -o "corpus/meta/$f"; done
# engineer: python joins input_summary.csv + geometry_data.csv, picks 200 rows
# (~150 clean Closed=True/Single Component=True/PWN=True, ~50 defective; size<=2MB; exclude errata ids)
# non-stl ids: 42 obj/1 ply/1 off — take extension from raw_meshes listing or try stl,obj,ply,off
xargs -P 8 -I{} curl -fL --retry 3 --retry-delay 2 --create-dirs \
  -o corpus/thingi10k/{}.stl "$BASE/raw_meshes/{}.stl" < corpus/thingi10k_ids.txt
```
  Then generate `corpus/MANIFEST.md` (file_id, Thing ID, name, author, license, Link, sha256, bytes). `raw_meshes` listing is paginated (1,000/page, Link header) — ~10 pages for the full 10,000.
- Fallback if HF blocked: synthetic-only corpus via `scripts/gen-defects.sh` from clean inputs (primitives + clean generated meshes); no build-time dependency on HF. Old appspot query interface status UNVERIFIED beyond HTTP 200.

## 4. Crate versions / MSRV (crates.io API, 2026-12-16)

| crate | latest | MSRV | notes |
|---|---|---|---|
| manifold-rust | 0.19.8 | 1.77 | Apache-2.0; feature `parallel` (pulls rayon 1.12) |
| spade | 2.15.1 | 1.82 (CHANGELOG) | default feature `std` |
| zip | 9.9.0 | 1.89 | heavy default features; for 3MF use `zip = { version = "9.9", default-features = false, features = ["deflate"] }`; repo zip-rs/zip2 |
| quick-xml | 0.42.0 | 1.86 | default features = []; features: async-tokio, encoding, escape-html, overlapped-lists, serde-types, serialize |
| rayon | 1.12.0 | 1.80 | also pulled by manifold-rust `parallel` |
| clap | 4.6.10 | 1.85 | optional — `std::env::args` hand-parsing avoids MSRV bump (manifold example does this) |
| proptest | 1.12.0 | 1.88 | dev-dependency |

Effective workspace `rust-version` floor: **1.89** (zip 9.9.0) unless an older zip is pinned. manifold-rust pulls dashu-ratio/clipper2-rust transitively (seen compiling).

## 5. Repair pipeline ordering gotchas (verified unless noted)

1. **Weld first.** Unwelded soup fails strict import (`NotManifold`); welding duplicate positions (bbox-relative tol) gives index-shared input for the exact engine. `from_mesh_gl_robust` accepts closed orientable unwelded soup (welds internally), strict does not. After welding, collapse zero-length edges and split T-junctions (extra vertex on an edge ⇒ strict `NotManifold`, verified).
2. **Orientation before boolean.** Fully flipped winding imports strict `NoError`; `volume()` returns abs so the sign is hidden; `has_self_intersections()` stays false. Detect/fix in `geom` (signed volume per shell, winding propagation across shared edges) before import, or use `repair_orientation()`/`rebuild_solid(Nonzero)` on the robust path.
3. **Duplicate overlapping shells.** Strict import does NOT reject same-topology duplicated faces — `NoError` with doubled volume (0.333 vs 0.1667 verified), `has_self_intersections()==true`. Dedupe identical shells in repair (face-set/coincident-vertex union-find) or robust import + `rebuild_solid(Positive)` (0.1667, 4 tris). Report it.
4. **Non-manifold.** Strict ⇒ `NotManifold`; robust rejects open/non-orientable with `NotClosed`, keeps closed non-manifold as soup `NoError`. Soup supports Robust/Auto booleans; other ops return `NotManifold`. Failed import = empty manifold with status; check `status()` after import, boolean, before export.
5. **Zero-area triangles.** Repeated-index tris silently dropped at import (5→4 tris, NoError); count/report in repair. Collinear sliver/T-junction: T-junction `NotManifold` verified; general collinear sliver needs runtime test.
6. **Units/tolerance.** Kernel unit-agnostic. Normalize extreme scale or pass f64 `MeshGLP` + `set_tolerance`; f32 floors tolerance at `f32::EPSILON * bbox.scale()` (1.19e-7 at unit scale); near-zero scale collapses — flag wrong-unit-scale in `io`/`geom`.
7. **Perf/robustness.** Robust engine is the slow path (README sweep: a few Thingi10K meshes >120 s → `Cancelled`); use `CancelToken`, `Auto` default, `Exact` when verified manifold (fast, matches C++). `Manifold: Send+Sync+Clone`; `parallel` ≈2× on heavy booleans, bit-identical.

## 6. Lessons from existing implementations

- manifold-rust `examples/thingi_sweep.rs`: reference sweep — normalize to side 2, weld, robust import; manifold inputs run both Exact and Robust and must agree (NoError, equal tri/vert counts, volume/area within 1e-9); `catch_unwind` + cancel watchdog.
- Sutura (github.com/Krateian/Sutura, PolyForm Noncommercial): "reload-honest" verdict — export, reload, re-check watertightness rather than trusting in-memory state; staged repair escalating only when needed; reports small separate parts kept/removed with counts.
- 3D Modeler / 3D Builder repair-report internals: UNVERIFIED — no public repo/primary source located in timebox.

## 7. Needs runtime test (engineer should confirm)

- Boolean of inside-out operand (flipped tetra difference/union) and signed-volume before/after `repair_orientation()` (binary compiled, not run).
- Robust behavior on collinear slivers, 3+ faces/edge + bowtie vertices, 1000×/0.001×/near-zero scale.
- `get_mesh_gl(0)` semantics with extra props/normals; degenerate-tri counts after boolean.
- zip 9.9 + quick-xml 0.42 3MF parsing API (versions verified, API not exercised).
