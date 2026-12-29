// SPDX-License-Identifier: MIT
//! Tester geometry probe for phase3-fix13 (independent of the repair report).
//!
//! Reads an STL, welds it, reports `fettle_geom::diagnose` facts, the
//! **ungated** self-intersection pair count via `find_intersecting_pairs`
//! (the same BVH query the repair check uses, without the `diagnose`
//! triangle gate, so it measures the true pair count on any mesh size), and
//! a per-shell summary (triangle count, signed volume) from
//! `face_components`.
//!
//! Usage: pair_probe <file.stl> [--cap N] [--max-shells N]
//! Prints one JSON object on stdout.

use std::time::Instant;

use fettle_geom::{
    diagnose, face_components, find_intersecting_pairs, strict_watertight, weld_exact,
};
use serde_json::json;

fn arg_num(args: &[String], flag: &str, default: usize) -> usize {
    args.iter()
        .position(|a| a == flag)
        .and_then(|i| args.get(i + 1))
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(default)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let path = match args.first() {
        Some(p) if !p.starts_with("--") => p.clone(),
        _ => {
            eprintln!("usage: pair_probe <file.stl> [--cap N] [--max-shells N]");
            std::process::exit(2);
        }
    };
    let cap = arg_num(&args, "--cap", 200_000);
    let max_shells = arg_num(&args, "--max-shells", 40);

    let t0 = Instant::now();
    let bytes = match std::fs::read(&path) {
        Ok(b) => b,
        Err(e) => {
            println!("{}", json!({"path": path, "read_error": e.to_string()}));
            std::process::exit(2);
        }
    };
    let soup = match fettle_io::stl::read(&bytes) {
        Ok(m) => m,
        Err(e) => {
            println!("{}", json!({"path": path, "parse_error": e.to_string()}));
            std::process::exit(1);
        }
    };
    let (mesh, _weld) = weld_exact(&soup);
    let t_weld = t0.elapsed().as_secs_f64();

    let d = diagnose(&mesh);
    let strict = strict_watertight(&d);
    let volume = fettle_geom::Mesh::signed_volume(&mesh);

    // Ungated pair count (no 50k triangle gate; capped at `cap`).
    let t1 = Instant::now();
    let pairs = find_intersecting_pairs(&mesh, None, cap);
    let pair_elapsed = t1.elapsed().as_secs_f64();
    let mut faces: Vec<u32> = Vec::with_capacity(pairs.len() * 2);
    let (mut bx0, mut by0, mut bz0) = (f64::INFINITY, f64::INFINITY, f64::INFINITY);
    let (mut bx1, mut by1, mut bz1) = (f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    for &(a, b) in &pairs {
        faces.push(a);
        faces.push(b);
        for fi in [a, b] {
            if let Some(t) = mesh.tris.get(fi as usize) {
                for &vi in t {
                    if let Some(p) = mesh.positions.get(vi as usize) {
                        bx0 = bx0.min(p.x);
                        by0 = by0.min(p.y);
                        bz0 = bz0.min(p.z);
                        bx1 = bx1.max(p.x);
                        by1 = by1.max(p.y);
                        bz1 = bz1.max(p.z);
                    }
                }
            }
        }
    }
    faces.sort_unstable();
    faces.dedup();
    let pair_faces_bbox = if pairs.is_empty() {
        serde_json::Value::Null
    } else {
        json!([[bx0, by0, bz0], [bx1, by1, bz1]])
    };

    // Per-shell summary (face-connected components, like the repair pipeline).
    let (ncomp, comp_of) = face_components(&mesh);
    let mut per_shell: Vec<(usize, f64)> = vec![(0usize, 0.0f64); ncomp];
    for (fi, &ci) in comp_of.iter().enumerate() {
        let (cnt, vol) = &mut per_shell[ci as usize];
        *cnt += 1;
        if let Some(t) = mesh.tris.get(fi) {
            if let (Some(&a), Some(&b), Some(&c)) = (
                mesh.positions.get(t[0] as usize),
                mesh.positions.get(t[1] as usize),
                mesh.positions.get(t[2] as usize),
            ) {
                *vol += a.dot(b.cross(c)) / 6.0;
            }
        }
    }
    per_shell.sort_by(|a, b| b.0.cmp(&a.0));
    let shells: Vec<serde_json::Value> = per_shell
        .iter()
        .take(max_shells)
        .map(|(n, v)| json!({"triangles": n, "signed_volume": v}))
        .collect();
    let negative_shells = per_shell.iter().filter(|(_, v)| *v < 0.0).count();

    let out = json!({
        "path": path,
        "bytes": bytes.len(),
        "triangles": mesh.tris.len(),
        "vertices": mesh.positions.len(),
        "input_vertices": soup.positions.len(),
        // diagnose() at the built code pin (gated check may report checked=false above its bound)
        "diag": {
            "triangles": d.triangles,
            "shells": d.shells,
            "inverted_shells": d.inverted_shells,
            "self_intersections": d.self_intersections,
            "self_intersections_checked": d.self_intersections_checked,
            "watertight": d.watertight,
            "boundary_edges": d.boundary_edges,
            "non_manifold_edges": d.non_manifold_edges,
            "non_manifold_vertices": d.non_manifold_vertices,
            "inconsistent_edges": d.inconsistent_edges,
            "degenerate_triangles": d.degenerate_triangles,
            "duplicate_faces": d.duplicate_faces,
            "loose_vertices": d.loose_vertices,
            "volume": d.volume,
        },
        "strict_watertight": strict,
        "signed_volume": volume,
        // ungated pair count via fettle_geom::find_intersecting_pairs
        "pairs": {
            "count": pairs.len(),
            "cap": cap,
            "capped": pairs.len() >= cap,
            "distinct_faces": faces.len(),
            "elapsed_s": pair_elapsed,
            "faces_bbox": pair_faces_bbox,
        },
        "shell_stats": {
            "components": ncomp,
            "negative_volume_shells": negative_shells,
            "shells": shells,
        },
        "timing": {"weld_s": t_weld, "pairs_s": pair_elapsed, "total_s": t0.elapsed().as_secs_f64()},
    });
    println!("{out}");
}
