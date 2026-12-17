// SPDX-License-Identifier: MIT
//! `.fettle` project container tests: lossless round-trip, deterministic
//! bytes, version errors and hostile/corrupt input handling.

use fettle_geom::{Mat4, Mesh, Vec3};
use fettle_scene::model::{Group, Object, Rgb, Scene};
use fettle_scene::project::{ProjectError, decode_scene, encode_scene, load_scene, save_scene};

fn box_mesh(s: f64) -> Mesh {
    fettle_geom::shapes::box_mesh(Vec3::new(-s / 2.0, -s / 2.0, 0.0), Vec3::splat(s))
}

fn complex_scene() -> Scene {
    let mut s = Scene::default();
    let mut add =
        |name: &str, kind: &str, parent: Option<u64>, color: Option<Rgb>, tf: Mat4, mesh: Mesh| {
            let id = s.alloc_id();
            s.objects.push(Object {
                id,
                name: name.to_string(),
                kind: kind.to_string(),
                parent,
                mesh,
                transform: tf,
                color,
                visible: true,
            });
            id
        };
    let m1 = add(
        "Box 1",
        "box",
        None,
        Some(Rgb([192, 57, 43])),
        Mat4::compose_trs(
            Vec3::new(1.5, -2.25, 3.0),
            [10.0, 20.0, 30.0],
            Vec3::new(1.0, 2.0, 0.5),
        ),
        box_mesh(10.0),
    );
    let m2 = add(
        "Cylinder 1",
        "cylinder",
        None,
        None,
        Mat4::IDENTITY,
        fettle_geom::shapes::cylinder(3.0, 8.0, 16),
    );
    let m3 = add(
        "Bolted",
        "box",
        None,
        Some(Rgb([10, 20, 30])),
        Mat4::translation(Vec3::new(20.0, 0.0, 0.0)),
        box_mesh(4.0),
    );
    // Groups: Group 1 holds Box 1 + Cylinder 1; Group 2 nests Group 1 + Bolted.
    let g1 = s.alloc_id();
    let g2 = s.alloc_id();
    s.groups.push(Group {
        id: g1,
        name: "Group 1".to_string(),
        parent: Some(g2),
        children: vec![m1, m2],
        visible: true,
    });
    s.groups.push(Group {
        id: g2,
        name: "Group 2".to_string(),
        parent: None,
        children: vec![g1, m3],
        visible: true,
    });
    for o in &mut s.objects {
        if o.id == m1 || o.id == m2 {
            o.parent = Some(g1);
        } else if o.id == m3 {
            o.parent = Some(g2);
        }
    }
    s.selection = vec![m1, m3];
    s.counters.insert("Box".into(), 3);
    s.counters.insert("Cylinder".into(), 1);
    s
}

#[test]
fn roundtrip_digest_and_bits_identical_and_deterministic() {
    let orig = complex_scene();
    let b1 = encode_scene(&orig);
    let b2 = encode_scene(&orig);
    assert_eq!(b1, b2, "save twice must be byte-identical");
    let back = decode_scene(&b1).expect("decode round-trip");
    assert_eq!(orig.digest(), back.digest(), "scene digest must round-trip");
    assert_eq!(orig.objects.len(), back.objects.len());
    assert_eq!(orig.groups.len(), back.groups.len());
    assert_eq!(back.selection, orig.selection);
    assert_eq!(back.counters, orig.counters);
    assert_eq!(back.next_id, orig.next_id);
    for (a, b) in orig.objects.iter().zip(back.objects.iter()) {
        assert_eq!(a.id, b.id);
        assert_eq!(a.name, b.name);
        assert_eq!(a.parent, b.parent);
        assert_eq!(a.color, b.color);
        assert_eq!(a.mesh.positions.len(), b.mesh.positions.len());
        for (pa, pb) in a.mesh.positions.iter().zip(b.mesh.positions.iter()) {
            assert_eq!(pa.x.to_bits(), pb.x.to_bits());
            assert_eq!(pa.y.to_bits(), pb.y.to_bits());
            assert_eq!(pa.z.to_bits(), pb.z.to_bits());
        }
        assert_eq!(a.mesh.tris, b.mesh.tris);
        for r in 0..4 {
            for c in 0..4 {
                assert_eq!(a.transform.m[r][c].to_bits(), b.transform.m[r][c].to_bits());
            }
        }
    }
    // JSON scene graph declares format + version.
    let json_text = String::from_utf8_lossy(&b1[24..]);
    assert!(json_text.contains("\"format\":\"fettle-project\""));
    assert!(json_text.contains("\"version\":1"));
}

#[test]
fn save_load_file_roundtrip() {
    let dir = std::env::temp_dir().join(format!("fettle-project-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("m.fettle");
    let orig = complex_scene();
    save_scene(&path, "m.fettle", &orig).unwrap();
    let loaded = load_scene(&path, "m.fettle").unwrap();
    assert_eq!(orig.digest(), loaded.digest());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn version_errors_and_migration_hook() {
    let b = encode_scene(&complex_scene());
    let json_len = u64::from_le_bytes(b[8..16].try_into().unwrap()) as usize;
    let payload = &b[24 + json_len..];
    let json = String::from_utf8(b[24..24 + json_len].to_vec()).unwrap();
    let rebuild = |ver: &str| -> Vec<u8> {
        let j = json.replacen("\"version\":1", &format!("\"version\":{ver}"), 1);
        let mut v = b[..24].to_vec();
        v[8..16].copy_from_slice(&(j.len() as u64).to_le_bytes());
        v[16..24].copy_from_slice(&(payload.len() as u64).to_le_bytes());
        v.extend_from_slice(j.as_bytes());
        v.extend_from_slice(payload);
        v
    };
    let newer = rebuild("2");
    assert_eq!(
        decode_scene(&newer).unwrap_err().message("m.fettle"),
        "cannot open m.fettle: this project was saved by a newer Fettle (format version 2); this build supports up to 1. Update Fettle to open it."
    );
    let old = rebuild("0");
    assert_eq!(
        decode_scene(&old).unwrap_err().message("m.fettle"),
        "cannot open m.fettle: project format version 0 is not supported by this build (supports 1)."
    );
    assert!(matches!(decode_scene(&newer), Err(ProjectError::Newer(2))));
    assert!(matches!(
        decode_scene(&old),
        Err(ProjectError::Unsupported(0))
    ));
}

#[test]
fn hostile_corrupt_inputs_are_clean_errors() {
    let b = encode_scene(&complex_scene());
    // truncated/not a container
    assert!(matches!(decode_scene(&[]), Err(ProjectError::Corrupt)));
    assert!(matches!(decode_scene(&b[..10]), Err(ProjectError::Corrupt)));
    // bad magic
    let mut bad = b.clone();
    bad[0] = b'X';
    assert!(matches!(decode_scene(&bad), Err(ProjectError::Corrupt)));
    // truncated JSON
    assert!(matches!(decode_scene(&b[..60]), Err(ProjectError::Corrupt)));
    // bad JSON bytes in valid frame
    let mut bad_json = b.clone();
    let json_len = u64::from_le_bytes(b[8..16].try_into().unwrap()) as usize;
    for x in &mut bad_json[24..24 + json_len.min(10)] {
        *x = b'{';
    }
    assert!(matches!(
        decode_scene(&bad_json),
        Err(ProjectError::Corrupt)
    ));
    // missing/truncated payload
    let json_end = 24 + json_len;
    let payload_len = u64::from_le_bytes(b[16..24].try_into().unwrap()) as usize;
    assert!(matches!(
        decode_scene(&b[..json_end + payload_len / 2]),
        Err(ProjectError::Incomplete)
    ));
    // absurd declared payload length
    let mut absurd = b.clone();
    absurd[16..24].copy_from_slice(&(1u64 << 40).to_le_bytes());
    assert!(matches!(
        decode_scene(&absurd),
        Err(ProjectError::Impossible)
    ));
    // trailing bytes rejected
    let mut trail = b.clone();
    trail.push(0);
    assert!(matches!(decode_scene(&trail), Err(ProjectError::Corrupt)));
    // non-UTF8 JSON
    let mut nonutf = b.clone();
    nonutf[24] = 0xff;
    assert!(matches!(decode_scene(&nonutf), Err(ProjectError::Corrupt)));
    // absurd declared vertex count inside JSON
    let s = encode_scene(&complex_scene());
    let js = String::from_utf8_lossy(&s[24..]).replacen(
        "\"vertex_count\":8",
        "\"vertex_count\":999999999999",
        1,
    );
    let mut huge = s[..24].to_vec();
    huge[8..16].copy_from_slice(&((js.len()) as u64).to_le_bytes());
    // payload length stays old; huge count checked before payload length comparison
    huge.extend_from_slice(js.as_bytes());
    huge.extend_from_slice(&s[24 + json_len..]);
    // The container's payload length field must still match its trailing bytes.
    let dec = decode_scene(&huge);
    assert!(dec.is_err(), "absurd vertex count must be rejected");
}
