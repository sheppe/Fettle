// SPDX-License-Identifier: MIT
//! Golden-mesh tests for every modeling operation. Each case has a small JSON
//! golden record (triangles, vertices, volume, bbox, deterministic mesh hash)
//! under `tests/golden/`. Run with UPDATE_GOLDEN=1 to regenerate.

use fettle_geom::{Mat4, Mesh, Vec3, diagnose, strict_watertight};
use fettle_ops::{booleans, cut, emboss, hollow, primitives, relief, settle, transforms};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Serialize, Deserialize, Debug, Clone)]
struct Golden {
    id: String,
    triangles: usize,
    vertices: usize,
    volume_mm3: f64,
    bbox_min: [f64; 3],
    bbox_max: [f64; 3],
    digest: String,
}

fn fnv_mesh(m: &Mesh) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    let mut feed = |bytes: &[u8]| {
        for &b in bytes {
            h ^= b as u64;
            h = h.wrapping_mul(0x100000001b3);
        }
    };
    feed(&(m.positions.len() as u64).to_le_bytes());
    for p in &m.positions {
        // Quantise to 0.001 mm (1 micrometre) before hashing: exact f32 bit
        // patterns differ between platforms/CRT libm (e.g. sin/cos in curved
        // primitives), which made the digest platform-dependent. 1e-3 mm still
        // catches any real geometry change.
        for v in [p.x, p.y, p.z] {
            let q = (f64::from(v) * 1000.0).round() as i64;
            feed(&q.to_le_bytes());
        }
    }
    feed(&(m.tris.len() as u64).to_le_bytes());
    for t in &m.tris {
        for &i in t {
            feed(&(i as u64).to_le_bytes());
        }
    }
    format!("{h:016x}")
}

fn record(id: &str, m: &Mesh) -> Golden {
    let b = m.bbox();
    Golden {
        id: id.to_string(),
        triangles: m.tris.len(),
        vertices: m.positions.len(),
        volume_mm3: m.signed_volume(),
        bbox_min: [b.min.x, b.min.y, b.min.z],
        bbox_max: [b.max.x, b.max.y, b.max.z],
        digest: fnv_mesh(m),
    }
}

fn font_path() -> Option<PathBuf> {
    // Bundled DejaVu Sans (same bytes the goldens were generated with) so the
    // emboss golden cases run on Linux, macOS and Windows alike.
    let bundled =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts/DejaVuSans.ttf");
    if bundled.exists() {
        return Some(bundled);
    }
    for c in [
        "/usr/share/fonts/TTF/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/TTF/Vera.ttf",
    ] {
        if Path::new(c).exists() {
            return Some(PathBuf::from(c));
        }
    }
    None
}

fn cases() -> Vec<Golden> {
    let mut out = Vec::new();
    let mut push = |id: &str, m: Result<Mesh, fettle_ops::OpError>| {
        let m = m.expect("golden case must succeed");
        let d = diagnose(&m);
        assert!(
            strict_watertight(&d),
            "golden case {id} not strict watertight: {d:?}"
        );
        out.push(record(id, &m));
    };

    let b20 = primitives::box_mesh([20.0, 20.0, 20.0]).unwrap();
    push("box_20", Ok(b20.clone()));

    // transforms
    let mut mv = b20.clone();
    transforms::translate_mesh(&mut mv, Vec3::new(5.0, -3.0, 2.0));
    push("transform_move", Ok(mv));
    let rot = Mat4::rotation_euler_deg(30.0, 20.0, 10.0);
    let rot_mesh = transforms::transformed_mesh(&b20, &rot);
    push("transform_rotate", Ok(rot_mesh));
    let scl = Mat4::scale(Vec3::new(2.0, 3.0, 0.5));
    let scl_mesh = transforms::transformed_mesh(&b20, &scl);
    push("transform_scale", Ok(scl_mesh));

    push("cylinder_32", primitives::cylinder_mesh(5.0, 10.0, 32));
    push("sphere_32x16", primitives::sphere_mesh(5.0, 32, 16));
    push("cone_32", primitives::cone_mesh(5.0, 0.0, 10.0, 32));
    push("torus_32x16", primitives::torus_mesh(10.0, 3.0, 32, 16));
    push("wedge_20", primitives::wedge_mesh([20.0, 20.0, 10.0]));

    // booleans
    let a = primitives::box_mesh([20.0, 20.0, 20.0]).unwrap();
    let mut b = primitives::box_mesh([10.0, 10.0, 10.0]).unwrap();
    transforms::translate_mesh(&mut b, Vec3::new(5.0, 5.0, 5.0));
    let mut c = primitives::box_mesh([6.0, 6.0, 6.0]).unwrap();
    transforms::translate_mesh(&mut c, Vec3::new(8.0, 2.0, 12.0));
    if let Some(m) = booleans::merge(&[a.clone(), b.clone(), c.clone()]).unwrap() {
        push("boolean_merge3", Ok(m));
    }
    if let Some(m) = booleans::subtract(&[a.clone(), b.clone(), c.clone()]).unwrap() {
        push("boolean_subtract3", Ok(m));
    }
    if let Some(m) = booleans::intersect(&[a.clone(), b.clone(), c.clone()]).unwrap() {
        push("boolean_intersect3", Ok(m));
    }

    // cut
    let cut_both = cut::cut_mesh(
        &a,
        Vec3::new(0.0, 0.0, 10.0),
        Vec3::new(0.0, 0.0, 1.0),
        cut::CutKeep::Both,
    )
    .unwrap();
    push("cut_top", Ok(cut_both.top.clone().unwrap()));
    push("cut_bottom", Ok(cut_both.bottom.clone().unwrap()));
    let oblique = cut::cut_mesh(
        &a,
        Vec3::new(0.0, 0.0, 10.0),
        Vec3::new(1.0, 1.0, 1.0),
        cut::CutKeep::Top,
    )
    .unwrap();
    push("cut_oblique_top", Ok(oblique.top.unwrap()));

    // hollow (offset and SDF fallback)
    let h = hollow::hollow_mesh(&a, 2.0).unwrap();
    assert_eq!(h.method, hollow::HollowMethod::Offset);
    push("hollow_offset_box20", Ok(h.mesh));
    let hs =
        hollow::hollow_sdf_only(&primitives::box_mesh([20.0, 20.0, 20.0]).unwrap(), 2.0).unwrap();
    assert_eq!(hs.method, hollow::HollowMethod::SdfFallback);
    push("hollow_sdf_box20", Ok(hs.mesh));

    // emboss (skip cleanly if the font is missing)
    if let Some(font) = font_path() {
        let plate = primitives::box_mesh([40.0, 20.0, 5.0]).unwrap();
        let (raised, _, _) = emboss::emboss_mesh(
            &plate,
            &font,
            "A8O",
            10.0,
            1.0,
            true,
            &emboss::FacePlacement::Named("top".into()),
        )
        .unwrap();
        push("emboss_raised_a8o", Ok(raised));
        let (engraved, _, _) = emboss::emboss_mesh(
            &plate,
            &font,
            "Fettle",
            10.0,
            1.0,
            false,
            &emboss::FacePlacement::Named("top".into()),
        )
        .unwrap();
        push("emboss_engraved_fettle", Ok(engraved));
    } else {
        eprintln!("golden: skipping emboss cases: no test font found");
    }

    // settle on rotated box
    let mut rb = primitives::box_mesh([30.0, 20.0, 10.0]).unwrap();
    let r = Mat4::rotation_euler_deg(35.0, 20.0, 10.0);
    rb = transforms::transformed_mesh(&rb, &r);
    let s = settle::settle_mesh(&rb, None).unwrap();
    push("settle_rotated_box", Ok(s.mesh));

    // relief heightfield
    let nx = 8;
    let ny = 8;
    let mut lum = vec![0u8; nx * ny];
    for j in 0..ny {
        for i in 0..nx {
            lum[j * nx + i] = if i < 4 && j < 4 { 255 } else { 0 };
        }
    }
    let hm = relief::heightfield_mesh(&lum, nx, ny, 20.0, 20.0, 0.8, 3.0, false).unwrap();
    push("relief_quad_8x8", Ok(hm));

    // simplify (icosphere subdivisions=4 = 5120 tris, keep 50%)
    let ico = fettle_geom::shapes::icosphere(10.0, 4);
    let simp = fettle_repair::simplify::simplify_ratio(&ico, 0.5).unwrap();
    push("simplify_icosphere", Ok(simp.mesh));

    out
}

#[test]
fn golden_meshes_match() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/golden");
    std::fs::create_dir_all(&dir).unwrap();
    let update = std::env::var("UPDATE_GOLDEN").ok().as_deref() == Some("1");
    let records = cases();
    let mut checked = 0usize;
    for rec in &records {
        let path = dir.join(format!("{}.json", rec.id));
        if update {
            std::fs::write(&path, serde_json::to_string_pretty(rec).unwrap() + "\n").unwrap();
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| {
            panic!(
                "missing golden {}: {e}; run UPDATE_GOLDEN=1",
                path.display()
            )
        });
        let g: Golden = serde_json::from_str(&text).unwrap();
        assert_eq!(g.id, rec.id);
        assert_eq!(g.triangles, rec.triangles, "{} triangles", rec.id);
        assert_eq!(g.vertices, rec.vertices, "{} vertices", rec.id);
        assert!(
            (g.volume_mm3 - rec.volume_mm3).abs() <= 1e-4 * g.volume_mm3.abs().max(1.0),
            "{} volume golden {} got {}",
            rec.id,
            g.volume_mm3,
            rec.volume_mm3
        );
        for k in 0..3 {
            assert!(
                (g.bbox_min[k] - rec.bbox_min[k]).abs() <= 1e-3,
                "{} bbox_min {k}",
                rec.id
            );
            assert!(
                (g.bbox_max[k] - rec.bbox_max[k]).abs() <= 1e-3,
                "{} bbox_max {k}",
                rec.id
            );
        }
        assert_eq!(g.digest, rec.digest, "{} mesh digest changed", rec.id);
        checked += 1;
    }
    assert!(
        records.len() >= 15,
        "expected at least 15 golden cases, got {}",
        records.len()
    );
    eprintln!("golden: checked {checked}/{} cases", records.len());
}
