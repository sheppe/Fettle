// SPDX-License-Identifier: MIT
//! D-F9-1/D-F9-2 scene-layer boolean notes and named operand errors.

use fettle_geom::{Mesh, Vec3};
use fettle_ops::primitives;
use fettle_scene::command::{BoolOpSpec, Command, PrimSpec};
use fettle_scene::engine::Engine;

fn tmp_path(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("fettle-scene-bool-{tag}-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    dir
}

fn write_stl(path: &std::path::Path, mesh: &Mesh) {
    std::fs::write(path, fettle_io::stl::write_binary(mesh)).unwrap();
}

fn overlapping_cubes_shifted(by: Vec3) -> Mesh {
    let a = primitives::box_mesh([10.0, 10.0, 10.0]).unwrap();
    let mut b = primitives::box_mesh([10.0, 10.0, 10.0]).unwrap();
    for p in &mut b.positions {
        *p += by;
    }
    let base = a.positions.len() as u32;
    let mut positions = a.positions.clone();
    positions.extend(b.positions.iter().copied());
    let mut tris = a.tris.clone();
    tris.extend(
        b.tris
            .iter()
            .map(|t| [t[0] + base, t[1] + base, t[2] + base]),
    );
    Mesh { positions, tris }
}

#[test]
fn boolean_success_with_inherited_residue_sets_exact_note() {
    let dir = tmp_path("note");
    let stl = dir.join("dirty.stl");
    write_stl(&stl, &overlapping_cubes_shifted(Vec3::new(3.0, 4.0, 2.5)));
    let mut engine = Engine::new();
    engine
        .execute(&Command::Import {
            path_display: "dirty.stl".into(),
            path: stl.clone(),
            name: Some("dirty".into()),
        })
        .unwrap();
    engine
        .execute(&Command::Add {
            spec: PrimSpec::Box {
                size: [10.0, 10.0, 10.0],
            },
            name: Some("Far Box".into()),
            at_mm: Some(Vec3::new(100.0, 0.0, 0.0)),
        })
        .unwrap();
    let out = engine
        .execute(&Command::Boolean {
            op: BoolOpSpec::Merge,
            targets: Some(vec!["dirty".into(), "Far Box".into()]),
            name: None,
        })
        .expect("inherited self-intersections must succeed");
    assert_eq!(
        out.notes,
        vec!["Note: the result inherits self-intersections from \"dirty\".".to_string()]
    );
    assert_eq!(out.extra_lines, out.notes);
    assert!(out.result.starts_with("Boolean: Merge (2 operands)"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn boolean_open_operand_error_names_object_and_reason() {
    let dir = tmp_path("open");
    let stl = dir.join("sheet.stl");
    let sheet = Mesh {
        positions: vec![
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(20.0, 0.0, 0.0),
            Vec3::new(0.0, 20.0, 0.0),
        ],
        tris: vec![[0, 1, 2]],
    };
    write_stl(&stl, &sheet);
    let mut engine = Engine::new();
    engine
        .execute(&Command::Import {
            path_display: "sheet.stl".into(),
            path: stl.clone(),
            name: Some("sheet".into()),
        })
        .unwrap();
    engine
        .execute(&Command::Add {
            spec: PrimSpec::Box {
                size: [10.0, 10.0, 10.0],
            },
            name: Some("Box 1".into()),
            at_mm: None,
        })
        .unwrap();
    let err = engine
        .execute(&Command::Boolean {
            op: BoolOpSpec::Subtract,
            targets: Some(vec!["sheet".into(), "Box 1".into()]),
            name: None,
        })
        .expect_err("open sheet cannot be a boolean operand");
    assert_eq!(
        err.message,
        "\"sheet\" is not a closed solid — repair it before subtracting."
    );
    assert_eq!(err.reason, Some(fettle_ops::OpReason::OperandNotClosed));
    let _ = std::fs::remove_dir_all(&dir);
}
