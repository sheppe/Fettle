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
//! Usage: pair_probe <file.stl> [--cap N] [--max-shells N] [--pairs-out FILE]
//!        pair_probe --predicate-check    (D-F14-10 thickness_ready truth table)
//! Prints one JSON object on stdout. `--pairs-out` additionally writes the raw
//! pair list [(face_a, face_b)] with the f32-bit vertex coordinates of every
//! face involved, so callers can tell which pairs touch vertices that did not
//! exist in another mesh (phase3-fix14 "split adds no new pairs" evidence).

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

fn predicate_check() {
    // Independent truth table for fettle_geom::thickness_ready (D-F14-10) and
    // strict_watertight, from the tester's own binary.
    let valid = fettle_geom::Diagnostics {
        triangles: 12,
        volume: 1.0,
        ..fettle_geom::Diagnostics::default()
    };
    let mut rows: Vec<serde_json::Value> = Vec::new();
    let mut push = |name: &str, d: &fettle_geom::Diagnostics, want_tr: bool, want_strict: bool| {
        let tr = fettle_geom::thickness_ready(d);
        let st = fettle_geom::strict_watertight(d);
        rows.push(json!({
            "case": name, "thickness_ready": tr, "strict_watertight": st,
            "want_thickness_ready": want_tr, "want_strict_watertight": want_strict,
            "ok": tr == want_tr && st == want_strict,
        }));
    };
    push("valid", &valid, true, true);
    let mut nmv = valid.clone();
    nmv.non_manifold_vertices = 1;
    push("nm_vertex_only", &nmv, true, false);
    let mut nmv_si = nmv.clone();
    nmv_si.self_intersections = 5;
    nmv_si.self_intersections_checked = true;
    push("nm_vertex_plus_pairs", &nmv_si, true, false);
    let mut si = valid.clone();
    si.self_intersections = 5;
    si.self_intersections_checked = true;
    push("pairs_only", &si, true, true);
    for (name, mut f) in [
        ("triangles_zero", (|d: &mut fettle_geom::Diagnostics| d.triangles = 0) as fn(&mut fettle_geom::Diagnostics)),
        ("boundary_edges", |d: &mut fettle_geom::Diagnostics| d.boundary_edges = 1),
        ("non_manifold_edges", |d: &mut fettle_geom::Diagnostics| d.non_manifold_edges = 1),
        ("inconsistent_edges", |d: &mut fettle_geom::Diagnostics| d.inconsistent_edges = 1),
        ("degenerate_triangles", |d: &mut fettle_geom::Diagnostics| d.degenerate_triangles = 1),
        ("volume_zero", |d: &mut fettle_geom::Diagnostics| d.volume = 0.0),
        ("volume_negative", |d: &mut fettle_geom::Diagnostics| d.volume = -1.0),
    ] {
        let mut d = valid.clone();
        f(&mut d);
        push(name, &d, false, false);
    }
    let all_ok = rows.iter().all(|r| r["ok"].as_bool() == Some(true));
    println!("{}", json!({"predicate_check": "thickness_ready", "all_ok": all_ok, "rows": rows}));
    if !all_ok {
        std::process::exit(1);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--predicate-check") {
        predicate_check();
        return;
    }
    let path = match args.first() {
        Some(p) if !p.starts_with("--") => p.clone(),
        _ => {
            eprintln!("usage: pair_probe <file.stl> [--cap N] [--max-shells N]");
            std::process::exit(2);
        }
    };
    let cap = arg_num(&args, "--cap", 200_000);
    let max_shells = arg_num(&args, "--max-shells", 40);
    let pairs_out: Option<String> = args
        .iter()
        .position(|a| a == "--pairs-out")
        .and_then(|i| args.get(i + 1).cloned());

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

    if let Some(po) = &pairs_out {
        // Raw pair list + f32-bit vertex coordinates of every face involved.
        let mut ids: Vec<u32> = pairs.iter().flat_map(|&(a, b)| [a, b]).collect();
        ids.sort_unstable();
        ids.dedup();
        let mut face_bits = serde_json::Map::new();
        for &f in &ids {
            if let Some(t) = mesh.tris.get(f as usize) {
                let mut bits: Vec<u32> = Vec::with_capacity(9);
                for &vi in t {
                    if let Some(pos) = mesh.positions.get(vi as usize) {
                        bits.push((pos.x as f32).to_bits());
                        bits.push((pos.y as f32).to_bits());
                        bits.push((pos.z as f32).to_bits());
                    }
                }
                face_bits.insert(f.to_string(), json!(bits));
            }
        }
        let all_vertex_bits: Vec<[u32; 3]> = mesh
            .positions
            .iter()
            .map(|p| [(p.x as f32).to_bits(), (p.y as f32).to_bits(), (p.z as f32).to_bits()])
            .collect();
        let pj = json!({
            "path": path,
            "triangles": mesh.tris.len(),
            "vertices": mesh.positions.len(),
            "pair_count": pairs.len(),
            "capped": pairs.len() >= cap,
            "pairs": pairs.iter().map(|&(a, b)| json!([a, b])).collect::<Vec<_>>(),
            "face_vertex_bits": face_bits,
            "all_vertex_bits": all_vertex_bits,
        });
        let _ = std::fs::write(po, serde_json::to_string(&pj).unwrap_or_default());
    }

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
        // D-F14-10 predicate: library fn + tester's inline copy (must agree).
        "thickness_ready": fettle_geom::thickness_ready(&d),
        "thickness_ready_expr": d.triangles > 0
            && d.degenerate_triangles == 0
            && d.boundary_edges == 0
            && d.non_manifold_edges == 0
            && d.inconsistent_edges == 0
            && d.volume > 0.0,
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
