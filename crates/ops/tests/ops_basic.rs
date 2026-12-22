// SPDX-License-Identifier: MIT
use fettle_geom::{Vec3, diagnose, strict_watertight};
use fettle_ops::{booleans, cut, emboss, hollow, primitives, relief, settle, transforms};

fn euler_genus(m: &fettle_geom::Mesh) -> i64 {
    let mut edges = std::collections::BTreeSet::new();
    for t in &m.tris {
        for k in 0..3 {
            let a = t[k];
            let b = t[(k + 1) % 3];
            edges.insert((a.min(b), a.max(b)));
        }
    }
    let v = m.positions.len() as i64;
    let e = edges.len() as i64;
    let f = m.tris.len() as i64;
    let chi = v - e + f;
    (2 - chi) / 2
}

fn check_solid_genus(name: &str, m: &fettle_geom::Mesh, genus: i64) {
    let d = diagnose(m);
    assert!(strict_watertight(&d), "{name}: not strict: {d:?}");
    assert!(
        d.boundary_edges == 0 && d.non_manifold_edges == 0,
        "{name}: edges"
    );
    assert_eq!(euler_genus(m), genus, "{name}: genus");
    let ins = fettle_kernel::inspect(m).unwrap();
    assert!(!ins.self_intersecting, "{name}: self-intersecting");
}
fn check_solid(name: &str, m: &fettle_geom::Mesh) {
    let d = diagnose(m);
    assert!(strict_watertight(&d), "{name}: not strict: {d:?}");
    assert!(
        d.boundary_edges == 0 && d.non_manifold_edges == 0,
        "{name}: edges"
    );
    let ins = fettle_kernel::inspect(m).unwrap();
    assert!(!ins.self_intersecting, "{name}: self-intersecting");
}

#[test]
fn primitives_analytic_and_genus() {
    let size = [30.0, 20.0, 10.0];
    let b = primitives::box_mesh(size).unwrap();
    check_solid_genus("box", &b, 0);
    assert!((b.signed_volume() - 6000.0).abs() / 6000.0 < 1e-12);
    let w = primitives::wedge_mesh(size).unwrap();
    check_solid_genus("wedge", &w, 0);
    assert!((w.signed_volume() - 3000.0).abs() / 3000.0 < 1e-12);
    for seg in [16usize, 32, 64] {
        let c = primitives::cylinder_mesh(5.0, 10.0, seg).unwrap();
        check_solid_genus("cylinder", &c, 0);
        let err = (c.signed_volume() - primitives::cylinder_analytic_volume(5.0, 10.0)).abs()
            / primitives::cylinder_analytic_volume(5.0, 10.0);
        eprintln!("cyl {seg}: err {:.5}% tris {}", err * 100.0, c.tris.len());
        assert!(err < 0.01, "cyl {seg} err {err}");
        let cone = primitives::cone_mesh(5.0, 0.0, 10.0, seg).unwrap();
        check_solid_genus("cone", &cone, 0);
        let err = (cone.signed_volume() - primitives::cone_analytic_volume(5.0, 0.0, 10.0)).abs()
            / primitives::cone_analytic_volume(5.0, 0.0, 10.0);
        eprintln!("cone {seg}: err {:.5}%", err * 100.0);
        assert!(err < 0.01, "cone {seg} err {err}");
    }
    for (seg, rings) in [(16usize, 8usize), (32, 16), (64, 32)] {
        let s = primitives::sphere_mesh(5.0, seg, rings).unwrap();
        check_solid_genus("sphere", &s, 0);
        let err = (s.signed_volume() - primitives::sphere_analytic_volume(5.0)).abs()
            / primitives::sphere_analytic_volume(5.0);
        eprintln!(
            "sphere {seg}x{rings}: err {:.5}% tris {}",
            err * 100.0,
            s.tris.len()
        );
        assert!(err < 0.01, "sphere {seg}x{rings} err {err}");
        let t = primitives::torus_mesh(10.0, 3.0, seg, rings).unwrap();
        check_solid_genus("torus", &t, 1);
        let err = (t.signed_volume() - primitives::torus_analytic_volume(10.0, 3.0)).abs()
            / primitives::torus_analytic_volume(10.0, 3.0);
        eprintln!("torus {seg}x{rings}: err {:.5}%", err * 100.0);
        assert!(err < 0.01, "torus {seg}x{rings} err {err}");
    }
}

#[test]
fn booleans_nary_and_cut() {
    let a = primitives::box_mesh([20.0, 20.0, 20.0]).unwrap();
    let b = primitives::box_mesh([10.0, 10.0, 10.0]).unwrap();
    let mut b2 = b.clone();
    transforms::translate_mesh(&mut b2, Vec3::new(5.0, 5.0, 5.0));
    let inter = booleans::intersect(&[a.clone(), b.clone(), b2.clone()])
        .unwrap()
        .unwrap();
    check_solid("intersect3", &inter);
    eprintln!("inter3 vol {}", inter.signed_volume());
    let sub = booleans::subtract(&[a.clone(), b.clone(), b2.clone()])
        .unwrap()
        .unwrap();
    check_solid("sub3", &sub);
    eprintln!("sub3 vol {}", sub.signed_volume());
    let merge = booleans::merge(&[a.clone(), b.clone(), b2.clone()])
        .unwrap()
        .unwrap();
    check_solid("merge3", &merge);
    eprintln!("merge3 vol {}", merge.signed_volume());
    // empty intersect
    let mut far = primitives::box_mesh([2.0, 2.0, 2.0]).unwrap();
    transforms::translate_mesh(&mut far, Vec3::new(100.0, 0.0, 0.0));
    let e = booleans::intersect(&[a.clone(), far]).unwrap();
    assert!(e.is_none());
    // cut box 20 at z=10
    let parts = cut::cut_mesh(
        &a,
        Vec3::new(0.0, 0.0, 10.0),
        Vec3::new(0.0, 0.0, 1.0),
        cut::CutKeep::Both,
    )
    .unwrap();
    let top = parts.top.unwrap();
    let bot = parts.bottom.unwrap();
    check_solid("cut top", &top);
    check_solid("cut bot", &bot);
    eprintln!(
        "cut top {} bot {}",
        top.signed_volume(),
        bot.signed_volume()
    );
    assert!((top.signed_volume() - 4000.0).abs() / 4000.0 < 1e-6);
    assert!((bot.signed_volume() - 4000.0).abs() / 4000.0 < 1e-6);
}

#[test]
fn hollow_box_and_settle_and_relief() {
    let a = primitives::box_mesh([20.0, 20.0, 20.0]).unwrap();
    let h = hollow::hollow_mesh(&a, 2.0).unwrap();
    check_solid("hollow", &h.mesh);
    eprintln!(
        "hollow method {:?} vol {} tris {}",
        h.method,
        h.mesh.signed_volume(),
        h.mesh.tris.len()
    );
    assert!((h.mesh.signed_volume() - 3904.0).abs() / 3904.0 < 0.01);
    // settle on rotated box
    let mut rb = primitives::box_mesh([30.0, 20.0, 10.0]).unwrap();
    let rot = fettle_geom::Mat4::rotation_euler_deg(35.0, 20.0, 10.0);
    rb.positions = rb
        .positions
        .iter()
        .map(|&p| rot.transform_point(p))
        .collect();
    let s = settle::settle_mesh(&rb, None).unwrap();
    check_solid("settled", &s.mesh);
    assert!(
        s.mesh.bbox().min.z.abs() < 1e-6,
        "min z {}",
        s.mesh.bbox().min.z
    );
    let v0 = rb.signed_volume();
    let v1 = s.mesh.signed_volume();
    assert!((v0 - v1).abs() / v0 < 1e-9);
    eprintln!("settle face {} height {}", s.face_index, s.height_mm);
    // relief
    let nx = 4;
    let ny = 4;
    let mut lum = vec![0u8; nx * ny];
    for j in 0..ny {
        for i in 0..nx {
            lum[j * nx + i] = if i < 2 && j < 2 { 255 } else { 0 };
        }
    }
    let mesh = relief::heightfield_mesh(&lum, nx, ny, 10.0, 10.0, 0.8, 3.0, false).unwrap();
    check_solid("relief", &mesh);
    assert!((mesh.bbox().max.x - 10.0).abs() < 1e-9);
    assert!((mesh.bbox().max.z - 3.0).abs() < 1e-9);
    assert!((mesh.bbox().min.z - 0.0).abs() < 1e-9);
}

fn font() -> std::path::PathBuf {
    // Bundled DejaVu Sans so the emboss tests run identically on Linux, macOS
    // and Windows (assets/fonts/DejaVuSans.ttf, DejaVu Fonts license).
    let bundled =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts/DejaVuSans.ttf");
    if bundled.exists() {
        return bundled;
    }
    for c in [
        "/usr/share/fonts/TTF/DejaVuSans.ttf",
        "/usr/share/fonts/TTF/Vera.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/Adwaita/AdwaitaSans-Regular.ttf",
        "/usr/share/fonts/TTF/odokai.ttf",
    ] {
        if std::path::Path::new(c).exists() {
            return std::path::PathBuf::from(c);
        }
    }
    panic!("no test font found (assets/fonts/DejaVuSans.ttf missing and no system fallback)");
}

#[test]
fn emboss_raised_and_engraved() {
    let a = primitives::box_mesh([60.0, 30.0, 10.0]).unwrap();
    let (raised, glyphs, area) = emboss::emboss_mesh(
        &a,
        &font(),
        "A8O",
        8.0,
        2.0,
        true,
        &emboss::FacePlacement::Named("top".into()),
    )
    .unwrap();
    check_solid("raised", &raised);
    let dv = raised.signed_volume() - a.signed_volume();
    eprintln!(
        "raised glyphs {glyphs} area {area} dv {dv} predicted {}",
        area * 2.0
    );
    assert_eq!(glyphs, 3);
    assert!(dv > 0.0);
    assert!((dv - area * 2.0).abs() / (area * 2.0) < 0.05);
    let (engraved, _, _) = emboss::emboss_mesh(
        &a,
        &font(),
        "A8O",
        8.0,
        2.0,
        false,
        &emboss::FacePlacement::Named("top".into()),
    )
    .unwrap();
    check_solid("engraved", &engraved);
    let dv2 = a.signed_volume() - engraved.signed_volume();
    eprintln!("engraved dv {dv2} predicted {}", area * 2.0);
    assert!(dv2 > 0.0);
    assert!((dv2 - area * 2.0).abs() / (area * 2.0) < 0.05);
}

#[test]
fn hollow_sdf_fallback_path_is_strict_and_named() {
    let a = primitives::box_mesh([20.0, 20.0, 20.0]).unwrap();
    let h = hollow::hollow_sdf_only(&a, 2.0).unwrap();
    eprintln!(
        "sdf hollow vol {} tris {} method {:?}",
        h.mesh.signed_volume(),
        h.mesh.tris.len(),
        h.method
    );
    check_solid("sdf hollow", &h.mesh);
    assert_eq!(h.method, hollow::HollowMethod::SdfFallback);
    assert!(h.mesh.signed_volume() < 8000.0 && h.mesh.signed_volume() > 100.0);
}

#[test]
fn hollow_rejects_no_cavity_and_accepts_thin_cavity() {
    let a = primitives::box_mesh([20.0, 20.0, 20.0]).unwrap();
    for t in [10.0, 12.0, 15.0, 25.0] {
        let err = hollow::hollow_mesh(&a, t).expect_err("no cavity must fail");
        assert!(err.to_string().contains("no cavity"), "t={t} err={err}");
    }
    let ok2 = hollow::hollow_mesh(&a, 2.0).unwrap();
    assert_eq!(ok2.method, hollow::HollowMethod::Offset);
    assert!((ok2.mesh.signed_volume() - 3904.0).abs() < 39.04);
    let ok99 = hollow::hollow_mesh(&a, 9.9).unwrap();
    assert_eq!(ok99.method, hollow::HollowMethod::SdfFallback);
    check_solid("hollow t=9.9", &ok99.mesh);
    assert!(ok99.mesh.signed_volume() < 8000.0);
}

#[test]
fn cut_cleans_nonwatertight_kernel_output_like_booleans() {
    // Deterministic noisy grid whose kernel intersect at the z mid-plane
    // leaves one non-manifold vertex; cut must reuse the boolean cleanup path
    // instead of failing.
    let hash3 = |x: f64, y: f64, z: f64, seed: u64| -> f64 {
        let mut h = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15);
        for v in [x, y, z] {
            h ^= (v * 100_000.0).round() as i64 as u64;
            h = h.wrapping_mul(0xbf58_476d_1ce4_e5b9);
            h ^= h >> 27;
        }
        ((h & 0xffff) as f64 / 32767.5) - 1.0
    };
    let mut mesh = fettle_geom::shapes::grid_cube(12, 10.0);
    for p in &mut mesh.positions {
        let s = 1.0 + 0.1 * hash3(p.x, p.y, p.z, 1);
        p.x *= s;
        p.y *= s;
        p.z *= s;
    }
    let (mesh, _) = fettle_geom::weld_exact(&mesh);
    let b = mesh.bbox();
    let z = b.min.z + (b.max.z - b.min.z) * (7.5 / 9.0);
    let parts = cut::cut_mesh(
        &mesh,
        Vec3::new(0.0, 0.0, z),
        Vec3::new(0.0, 0.0, 1.0),
        cut::CutKeep::Top,
    )
    .expect("cut should clean kernel slivers");
    let top = parts.top.expect("top part");
    let d = diagnose(&top);
    assert!(
        strict_watertight(&d),
        "cut result must be strict watertight: {d:?}"
    );
    assert!(top.signed_volume() > 0.0);
}

#[test]
fn emboss_top_centres_on_actual_planar_face_not_bbox_center() {
    // Stepped solid: the only +z planar face at the top is the small block
    // (x 30..40, y 5..15, z=10); bbox centre (20,10) is not on it.
    let base = fettle_geom::shapes::box_mesh(Vec3::ZERO, Vec3::new(40.0, 20.0, 5.0));
    let upper =
        fettle_geom::shapes::box_mesh(Vec3::new(30.0, 5.0, 5.0), Vec3::new(10.0, 10.0, 5.0));
    let stepped = booleans::merge(&[base, upper]).unwrap().unwrap();
    let v0 = stepped.signed_volume();
    let (out, glyphs, _) = emboss::emboss_mesh(
        &stepped,
        &font(),
        "F",
        4.0,
        1.0,
        true,
        &emboss::FacePlacement::Named("top".into()),
    )
    .expect("emboss on top face");
    assert_eq!(glyphs, 1);
    let d = diagnose(&out);
    assert!(strict_watertight(&d), "{d:?}");
    let (ncomp, _) = fettle_geom::vertex_components(&out);
    assert_eq!(
        ncomp, 1,
        "glyph must attach to the real top face, not float"
    );
    assert!(
        out.signed_volume() > v0,
        "raised emboss must add material ({} -> {})",
        v0,
        out.signed_volume()
    );
}
