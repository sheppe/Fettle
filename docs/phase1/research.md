# Phase 1 Research Memo (Verified Dec 16, 2026)

Sources: 3MF Consortium specs (github.com/3MFConsortium/spec_core, spec_materials, spec_production; BSD-2-Clause) raw markdown; crates.io API + crate sources (parry3d 0.31.1, zip 9.9.0, quick-xml 0.42.0); GitHub API/trees (PrusaSlicer, BambuStudio, OrcaSlicer, 3mf-samples); 10 downloaded 3MF samples inspected with Python zipfile/ElementTree; scratch Cargo crate `p1api` compiled and run. Anything not executed is marked UNVERIFIED / needs runtime test.

## 1. 3MF read path (OPC + core XML + colours)

**OPC package** (ZIP; XML parts UTF-8, DTD content MUST NOT be used — spec 2.3.2 says consumers SHOULD treat DTD as error):
- `[Content_Types].xml` — ns `http://schemas.openxmlformats.org/package/2006/content-types`; real files use `<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>` and `<Default Extension="model" ContentType="application/vnd.ms-package.3dmanufacturing-3dmodel+xml"/>` (+ png/jpg/gcode defaults). Model content type also in spec Appendix C.1.
- `_rels/.rels` — ns `http://schemas.openxmlformats.org/package/2006/relationships`; `<Relationship Target="/3D/3dmodel.model" Id="rel-1" Type="http://schemas.microsoft.com/3dmanufacturing/2013/01/3dmodel"/>` is the StartPart (spec Appendix C.2). Thumbnail relationship type = `http://schemas.openxmlformats.org/package/2006/relationships/metadata/thumbnail`.
- Root discovery: follow StartPart relationship; fallback to `3D/3dmodel.model` only if `_rels/.rels` missing/unparseable (all 10 samples have valid `_rels/.rels`). OPC part names use `/`, package-absolute in relationships; zip entry names have no leading `/`.
- Extra parts in real files: `3D/_rels/3dmodel.model.rels` (production ext lists external `*.model` parts), `Metadata/thumbnail.png`, `Metadata/plate_*.png`, `Metadata/*.config`, `Metadata/*.xml`. Reader ignores non-model parts.

**Core model XML** (ns `http://schemas.microsoft.com/3dmanufacturing/core/2015/02`, default prefix in all 10 samples; match namespace URI, not prefix):
- `<model unit="millimeter" xml:lang="en-US" requiredextensions="" recommendedextensions="">` — `unit`: micron|millimeter|centimeter|inch|foot|meter, default millimeter. To mm: micron ×0.001, cm ×10, inch ×25.4, foot ×304.8, meter ×1000. Exactly one `<model>` per part; children metadata*, resources, build. Definition order matters (each object defined before referenced).
- `<metadata name="Title" type="" preserve="1">…</metadata>` — well-known unprefixed names: Title, Designer, Description, Copyright, LicenseTerms, Rating, CreationDate, ModificationDate, Application. Vendors prefix names with a declared namespace (e.g. `slic3rpe:Version3mf`, `BambuStudio:3mfVersion`). Unknown metadata ignored.
- `<resources>`: resource `id`s unique within the part (not globally across parts). `<object id="1" type="model" name="" pid="" pindex="">` contains either `<mesh>` or `<components>`; objects with components MUST NOT have pid/pindex; object-level pid+pindex REQUIRED if any triangle has properties (spec 4.1).
- `<mesh><vertices><vertex x="" y="" z=""/>*</vertices><triangles><triangle v1="" v2="" v3="" [pid="" p1="" p2="" p3=""]/>+</triangles></mesh>` — 0-based indices into that mesh; type="model" mesh ≥4 triangles; arrays <2^31; vertices CCW outward (normal = (B−A)×(C−A)); v1,v2,v3 distinct.
- `<components><component objectid="1" transform=""/></components>` — referenced object must already be defined (same part, or external part via production p:path).
- `<build><item objectid="1" transform="" partnumber=""/></build>` — one or more items; consumer MUST NOT output objects not referenced by an item; overlapping items MUST be united; item may contain `<metadatagroup>`.
- Number format ST_Number = xs:double, regex `((\-|\+)?(([0-9]+(\.[0-9]+)?)|(\.[0-9]+))((e|E)(\-|\+)?[0-9]+)?)`, en-US decimals only.

**Transforms — exact semantics** (spec 3.3): `transform="m00 m01 m02 m10 m11 m12 m20 m21 m22 m30 m31 m32"` is row-major 4×4 affine with implicit last column (0,0,0,1). Point is row vector `[x y z 1]·M`:
```
x' = x*m00 + y*m10 + z*m20 + m30
y' = x*m01 + y*m11 + z*m21 + m31
z' = x*m02 + y*m12 + z*m22 + m32
```
LAST THREE numbers are translation: verified in prusa-fdm `"1 0 0 0 1 0 0 0 1 109.438736 195.194153 18"` and bambu-pa `"1.22222222 0 0 0 1 0 0 0 1 113.888889 50 0.1"` (x-scale 1.222, translate 113.89,50,0.1). Composition: component transform first, then enclosing component chain, then build-item transform (`v·C·I`). Negative determinant: resultant shape MUST NOT change sign of volume (reverse winding to keep outward orientation). Absent transform = identity.

**Colours:**
- Core `<basematerials id="1"><base name="red" displaycolor="#FF0000"/></basematerials>` — ST_ColorValue = `#RRGGBB` or `#RRGGBBAA` (sRGB; AA default FF). `displaycolor` is render-only.
- Materials extension ns `http://schemas.microsoft.com/3dmanufacturing/material/2015/02` (conventional `m:`; any prefix allowed): `<m:colorgroup id="2"><m:color color="#RRGGBBAA"/>…</m:colorgroup>`; element order = 0-based `pindex`. Multiple colorgroups allowed; <2^31 colors.
- Assignment: object `pid` + `pindex` give the default; triangle `pid` overrides group, `p1`/`p2`/`p3` override per-vertex index. If `p1` missing → object default; if `p2`/`p3` missing → `p1` for whole triangle; consumer without gradient support MUST use `p1` for whole triangle. Gradients allowed for colorgroup; basematerials `p1=p2=p3` MUST hold. `pid`/`pindex` resolve within the model part where the object is defined (resource ids are per-part, not global).
- Out of scope v1 (ignore + warning): `m:texture2dgroup`, `m:multiproperties`, `m:composite`, slice/beamlattice/securecontent extensions.

## 2. Real Bambu/Prusa/Orca 3MFs — observed + tolerance rules

- Namespaces: `slic3rpe="http://schemas.slic3r.org/3mf/2017/06"` (Prusa); `BambuStudio="http://schemas.bambulab.com/package/2021"` (Bambu/Orca); production `p="http://schemas.microsoft.com/3dmanufacturing/production/2015/06"`; material `m="http://schemas.microsoft.com/3dmanufacturing/material/2015/02"`; Bambu/Orca calib files also declare unused `b` beamlattice 2017/02, `s` slice 2015/07, `sc` securecontent 2019/04.
- Prusa: metadata `<metadata name="slic3rpe:Version3mf">1</metadata>`, parts `Metadata/Slic3r_PE.config`, `Slic3r_PE_model.config`, `Prusa_Slicer_layer_config_ranges.xml`, `_custom_gcode_per_print_z.xml`, `_wipe_tower_information.xml`, thumbnail png. No production ext.
- Bambu/Orca: `requiredextensions="p"`; `p:UUID` on object/component/build/item; `p:path` on `<component>` or `<item>` → external part (e.g. `/3D/Objects/object_1.model`), each part a full `<model>` with its own per-part object ids (object_1.model ids 1,2 vs root ids 3..10); `3D/_rels/3dmodel.model.rels` lists parts; `Metadata/project_settings.config`, `model_settings.config`, `slice_info.config` (XML), `cut_information.xml`, `filament_sequence.json`, plate/top/pick PNGs; sliced projects may add `Metadata/plate_1.gcode` (content type text/x.gcode; none of the 10 contain gcode).
- Must tolerate: unknown namespaces/elements/attributes and declared-but-unused ns (core spec 2.3.3.1: "A consumer or editor MUST ignore all XML nodes and attributes from namespaces it does not explicitly support"); XML BOM/CRLF; zip directory entries (`3D/`, `_rels/`); non-ASCII names (Büchse); **spaces in part names and p:path** (orca-badge: `/3D/Objects/OrcaSlicer Badge Horizontal_45.model`) — resolve literal name first, then percent-decoded fallback; 406-byte empty external model parts (`<resources/>`/`<build/>`); component chains; build items with no `transform`; build items with `p:path` (prusa-production-ext: root resources empty, item `objectid="2" p:path="/3D/Objects/sub.model" transform="... 50 50 0"`); objects not referenced by build (ignore for output); duplicate metadata names (orca-sliced has two `OrcaSlicer` elements — tolerate without error).
- `requiredextensions`: support `p` minimally (resolve p:path, ignore p:UUID). `m` need not be required for colours; real colour files do NOT set requiredextensions for m (bb_flow1, orca-linearflow-fine). Any OTHER prefix in requiredextensions → clean error `unsupported required extension`.
- Instancing: unique `<triangle>` elements vs resolved build-item instances: bambu-pa-line-dual 24 vs 192; bambu-pa-line-single-all 24 vs 816; orca-badge 72,586 == 72,586; prusa-production-ext 12 vs 12. If Fettle bakes build items into one mesh (recommended v1), compare counts against the INSTANCED number; `3mf-samples.json` notes list both.
- Sample repos are AGPL-3.0; keep corpus gitignored and do not redistribute files.

## 3. 3MF write path (minimal valid coloured 3MF)

Package: zip entries in order `[Content_Types].xml`, `_rels/.rels`, `3D/3dmodel.model` (thumbnails optional):
```xml
<!-- [Content_Types].xml -->
<?xml version="1.0" encoding="UTF-8"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="model" ContentType="application/vnd.ms-package.3dmanufacturing-3dmodel+xml"/>
</Types>
<!-- _rels/.rels -->
<?xml version="1.0" encoding="UTF-8"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Target="/3D/3dmodel.model" Id="rel-1" Type="http://schemas.microsoft.com/3dmanufacturing/2013/01/3dmodel"/>
</Relationships>
<!-- 3D/3dmodel.model -->
<?xml version="1.0" encoding="UTF-8"?>
<model unit="millimeter" xml:lang="en-US"
       xmlns="http://schemas.microsoft.com/3dmanufacturing/core/2015/02"
       xmlns:m="http://schemas.microsoft.com/3dmanufacturing/material/2015/02">
  <metadata name="Application">Fettle</metadata>
  <resources>
    <m:colorgroup id="2">
      <m:color color="#FF0000FF"/><m:color color="#00FF00FF"/>
    </m:colorgroup>
    <object id="1" type="model" name="part" pid="2" pindex="0">
      <mesh>
        <vertices><vertex x="0" y="0" z="0"/>...</vertices>
        <triangles><triangle v1="0" v2="2" v3="1" pid="2" p1="0"/>...</triangles>
      </mesh>
    </object>
  </resources>
  <build><item objectid="1" transform="1 0 0 0 1 0 0 0 1 0 0 0"/></build>
</model>
```
Pitfalls: [Content_Types].xml present with exact model content type; `_rels/.rels` Type must be `.../2013/01/3dmodel`; core URI exact (2015/02); objects precede references; ids unique per part; ≥1 `<item>`; object `pid`+`pindex` required whenever any triangle has properties; 0-based indices; CCW winding; 3 distinct vertex indices; write decimal point, no NaN/Inf, no locale; UTF-8, no DTD, no `requiredextensions="m"` (keeps geometry readable by tools without materials ext, matches real Bambu files); `transform` 12 numbers row-major, translation last (or omit if identity); zip entries no leading `/`, relationship Targets do; `[Content_Types].xml` first; DEFLATE or STORE. Independent validation: 3MF Consortium lib3mf (PyPI `lib3mf` reachable, not installed — needs runtime test) + own XML triangle counter.

## 4. 10 real 3MF samples → `docs/phase1/3mf-samples.json`

All 10 URLs are commit-pinned raw.githubusercontent.com URLs; verified HEAD 200, Content-Length == downloaded size, 1,615 B–3,170,902 B, sha256 in notes. Mix: BambuStudio 4, OrcaSlicer 3 (Bambu-lineage), PrusaSlicer 3. Coverage: colours (m:colorgroup, 3 files), production p:path external objects (4 files), multi-build-item up to 34 items, large meshes (256,568 / 225,154 tris), 20 MB uncompressed XML, spaced part names, slicer configs/thumbnails. Supplementary permissive set: github.com/3MFConsortium/3mf-samples (BSD-2-Clause; examples/core, material, production, slices; 126 files listed; not downloaded — needs runtime test).

## 5. PLY

Reader variants: header ASCII lines `ply` / `format ascii 1.0 | binary_little_endian 1.0 | binary_big_endian 1.0` / `comment …` / `obj_info …` / `element vertex N` + `property <type> <name>`… / `element face M` + `property list <count-type> <idx-type> vertex_indices` (alias `vertex_index`) / `end_header` (tolerate `\r\n` and comments before end_header).
- Scalar types: char/uchar (i8/u8), short/ushort (i16/u16), int/uint (i32/u32), float (f32), double (f64); binary has no padding; ASCII whitespace-separated, one element per line.
- Vertex: `x y z` (float/double; accept int too), optional `red green blue [alpha]` uchar (also accept `r g b [a]`), ignore other props (`nx ny nz`, `s t`, `u v`, `confidence`, `intensity`).
- Face: triangle-only meshes `list uchar int vertex_indices`; accept count types uchar/ushort/uint/int; n>3 triangulate fan (v0,vi,vi+1); reject n<3; cap element counts vs file size to avoid OOM; ignore trailing face properties.
- Writer: binary_little_endian (float x y z + uchar red green blue + `list uchar int vertex_indices`) or ascii for tests; deterministic; PLY has no units — document mm convention.
Tiny valid ASCII example (tetra):
```
ply
format ascii 1.0
comment fettle example
element vertex 4
property float x
property float y
property float z
property uchar red
property uchar green
property uchar blue
element face 4
property list uchar int vertex_indices
end_header
0 0 0 255 0 0
1 0 0 0 255 0
0 1 0 0 0 255
0 0 1 255 255 255
3 0 2 1
3 0 1 3
3 0 3 2
3 1 2 3
```
Spec: https://paulbourke.net/dataformats/ply/ (200).

## 6. parry3d (wall thickness)

- Latest **0.31.1** (crates.io; github.com/dimforge/parry; edition 2021; no `rust-version` → MSRV UNVERIFIED; default features = ["required-features","std","spade"], required-features = ["dim3","f32"]). Published feature set is **f32-only** (no `f64` feature in Cargo.toml) — convert geom f64 → f32, keep coordinates near origin.
- API: `parry3d::math::Vector`; `parry3d::shape::{TriMesh, TriMeshFlags}`; `TriMesh::new(Vec<Vector>, Vec<[u32;3]>) -> Result<TriMesh, TriMeshBuilderError>` (empty indices → Err; builds BVH internally; `mesh.bvh()`); `TriMesh::with_flags(..., TriMeshFlags::DELETE_DEGENERATE_TRIANGLES)` for dirty meshes; `parry3d::query::{Ray, RayCast}`; `Ray::new(origin, dir)` (normalize dir so toi = distance); `mesh.cast_local_ray(&ray, max_toi, false) -> Option<f32>`; `cast_local_ray_and_get_normal` returns `RayIntersection`; raw BVH `parry3d::partitioning::Bvh::cast_ray(&ray, max_dist, |leaf_id, best_hit| …)`.
- Verified snippet (compiles + runs; printed `Some(10.0)` for a 10 mm box):
```rust
use parry3d::math::Vector;
use parry3d::query::{Ray, RayCast};
use parry3d::shape::TriMesh;

let v = |x: f32, y: f32, z: f32| Vector::new(x, y, z);
let vertices = vec![
    v(0.,0.,0.), v(10.,0.,0.), v(10.,10.,0.), v(0.,10.,0.),
    v(0.,0.,10.), v(10.,0.,10.), v(10.,10.,10.), v(0.,10.,10.),
];
let indices: Vec<[u32;3]> = vec![
    [0,2,1],[0,3,2],[4,5,6],[4,6,7],[0,1,5],[0,5,4],[2,3,7],[2,7,6],
    [1,2,6],[1,6,5],[0,4,7],[0,7,3],
];
let mesh = TriMesh::new(vertices, indices).expect("valid trimesh");
let ray = Ray::new(Vector::new(5.0, 5.0, 0.001), Vector::new(0.0, 0.0, 1.0));
let thickness = mesh.cast_local_ray(&ray, 100.0, false).map(|toi| toi + 0.001);
assert_eq!(thickness, Some(10.0));
```
- Recipe: per triangle (or sampled centroid/vertex), outward normal `n = normalize((b-a)×(c-a))`; eps = max(1e-4, 1e-4 × bbox diagonal); cast from `c - n*eps` along `-n` with `max_toi = threshold` (0.8 mm default); flag thin if `hit + eps < threshold`; optionally also cast `+n` and take min hit. Warnings only, never blocking (P1-D).

## 7. cargo-fuzz on this machine

- State: `rustup toolchain list` → `stable-x86_64-unknown-linux-gnu` only (active, 1.100.1); `cargo fuzz --version` → `error: no such command: 'fuzz'`; crates.io cargo-fuzz latest 0.13.2; nightly channel reachable (`static.rust-lang.org/dist/channel-rust-nightly.toml` → 200); cc/gcc/clang installed (gcc 16.2.1). Install / `cargo fuzz init` NOT executed — needs runtime test.
- Install: `rustup toolchain install nightly --profile minimal` then `cargo install cargo-fuzz --locked`; invoke with `cargo +nightly fuzz …`.
- Layout (add `exclude = ["fuzz"]` to workspace root `Cargo.toml`): `fuzz/Cargo.toml`, `fuzz/fuzz_targets/{fuzz_stl,fuzz_obj,fuzz_ply,fuzz_3mf}.rs`.
```toml
[package]
name = "fettle-fuzz"
version = "0.0.0"
edition = "2024"
publish = false

[package.metadata]
cargo-fuzz = true

[dependencies]
libfuzzer-sys = "0.4"
fettle-io = { path = "../crates/io" }

[[bin]]
name = "fuzz_stl"
path = "fuzz_targets/fuzz_stl.rs"
test = false
doc = false
bench = false
# repeat [[bin]] for fuzz_obj, fuzz_ply, fuzz_3mf
```
Target (matches existing `fettle_io::stl::read_ex(&[u8]) -> Result<(Mesh, Vec<String>), IoError>`; add byte-slice `ply::read(&[u8])` and `threemf::read(&[u8])` entry points):
```rust
#![no_main]
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let _ = fettle_io::stl::read_ex(data); // must not panic/hang/OOM
});
```
Smoke: `cargo +nightly fuzz run fuzz_stl -- -max_total_time=60 -rss_limit_mb=2048` (or `-runs=20000`); per target; `cargo +nightly fuzz list`. Keep size caps inside `crates/io`; gitignore `fuzz/artifacts/` and `fuzz/corpus/`.
- Alternative if nightly cannot be installed: proptest fuzz harness (`proptest! { fn stl_no_panic(d in proptest::collection::vec(any::<u8>(), 0..4096)) { let _ = fettle_io::stl::read_ex(&d); } }`) + deterministic random-mutation test; cargo-afl also normally needs nightly (UNVERIFIED).

## 8. zip 9.9 + quick-xml 0.42 API notes

**zip 9.9.0** (`zip = { version = "9.9", default-features = false, features = ["deflate"] }`): modules `src/read/zip_archive.rs`, `zipfile.rs`. Verified snippet (compiled + run on a 21-entry Bambu 3MF):
```rust
use std::io::{Cursor, Read};
let mut archive = zip::ZipArchive::new(Cursor::new(bytes))?; // bytes: &[u8]/Vec<u8>
if archive.len() > 4096 { return Err("too many entries".into()); }
let mut total: u64 = 0;
for i in 0..archive.len() {
    let mut f = archive.by_index(i)?;
    let Some(safe) = f.enclosed_name() else { return Err("unsafe zip path".into()); }; // None for absolute/..
    let size = f.size(); // uncompressed size from central directory (untrusted)
    if size > 64 << 20 || total.saturating_add(size) > 256 << 20 { return Err("zip limit".into()); }
    total += size;
    let _name = safe.to_string_lossy().replace('\\', "/"); // "3D/3dmodel.model"
    let mut buf = Vec::with_capacity(size as usize);
    f.by_ref().take((64 << 20) + 1).read_to_end(&mut buf)?; // enforce actual bytes
    if buf.len() as u64 > 64 << 20 { return Err("entry limit".into()); }
}
```
Notes: `f.name()` is documented dangerous (never use for extraction paths); use `enclosed_name()`; `f.size()` / `f.decompressed_size()` are header values — also cap with `Read::take` + count actual bytes + total budget; skip `is_dir()`; `by_name("3D/3dmodel.model")` exists; never extract to disk. Deflate-only feature avoids bzip2/zstd/aes deps.

**quick-xml 0.42.0** (default features empty; **0.42 is str-based** — breaking vs ≤0.41 where names were `&[u8]`: compare `.as_ref() == "model"`, NOT `b"model"`; `unescape_value()` deprecated → `attribute.normalized_value(XmlVersion::Explicit1_0)` or use `attribute.value` raw `Cow<str>` for numeric/simple attrs). `NsReader::read_resolved_event_into` returns `(ResolveResult, Event)`; match LOCAL names:
```rust
use quick_xml::events::Event;
use quick_xml::name::ResolveResult;
use quick_xml::reader::NsReader;
use std::io::Cursor;

let mut reader = NsReader::from_reader(Cursor::new(xml));
let mut buf = Vec::new();
loop {
    let (ns, ev) = reader.read_resolved_event_into(&mut buf)?;
    match ev {
        Event::Start(e) | Event::Empty(e) => {
            let local = e.local_name(); // LocalName(&str)
            if local.as_ref() == "model" {
                if let ResolveResult::Bound(n) = ns {
                    if n.0 != "http://schemas.microsoft.com/3dmanufacturing/core/2015/02" { /* error */ }
                }
                for a in e.attributes().with_checks(false) {
                    let a = a?;
                    if a.key.local_name().as_ref() == "unit" { let unit = a.value.as_ref(); }
                }
            } else if local.as_ref() == "item" { /* build item; objectid / p:path */ }
            // <vertex/>, <triangle/> arrive as Event::Empty in real files
        }
        Event::DocType(_) => return Err("DTD forbidden".into()), // 3MF spec 2.3.2
        Event::Eof => break,
        _ => {}
    }
    buf.clear();
}
```
Notes: match elements AND attributes by local name (p:path → "path", p:UUID → "UUID", objectid/transform are core); `ResolveResult::{Bound(Namespace(String)), Unbound, Unknown}`; `config_mut().trim_text(true)` optional. Compiled and parsed bb_pa_dual: unit=millimeter, 8 build items, objectids 3..10.

## 9. Needs runtime test

- `rustup toolchain install nightly` + `cargo install cargo-fuzz` + real fuzz smoke runs (only stable present; nightly channel reachable; cargo-fuzz absent).
- lib3mf validation of Fettle-written 3MF (PyPI reachable, not installed).
- 3MF Consortium 3mf-samples downloads (tree listed, not fetched).
- Parry3d `cast_local_ray_and_get_normal` fields / `TriMeshFlags` on degenerate input (only `cast_local_ray` executed).
- PLY tiny example not parsed by an independent reader (no trimesh/plyfile installed); follows Bourke spec.
