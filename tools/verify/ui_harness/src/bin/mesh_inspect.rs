// SPDX-License-Identifier: MIT
//! Tester utility: kernel + geometry inspection of an exported mesh file.
//! Prints one JSON object. Used by `phase3_fix9_gate.py` to validate CLI
//! outputs independently of the CLI's own report.
//!
//! Usage: mesh_inspect <file.stl>

use serde_json::json;

fn main() {
    let path = match std::env::args().nth(1) {
        Some(p) => p,
        None => {
            eprintln!("usage: mesh_inspect <file.stl>");
            std::process::exit(2);
        }
    };
    let bytes = match std::fs::read(&path) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("read error: {e}");
            std::process::exit(2);
        }
    };
    let soup = match fettle_io::stl::read(&bytes) {
        Ok(m) => m,
        Err(e) => {
            println!("{}", json!({ "path": path, "parse_error": e.to_string() }));
            std::process::exit(1);
        }
    };
    // STL is a triangle soup; weld before kernel import (as the app does).
    let (mesh, _weld) = fettle_geom::weld_exact(&soup);
    let d = fettle_geom::diagnose(&mesh);
    let strict = fettle_geom::strict_watertight(&d);
    let v = fettle_kernel::validate(&mesh);
    let i = fettle_kernel::inspect(&mesh);
    let out = json!({
        "path": path,
        "triangles": mesh.tris.len(),
        "strict_watertight": strict,
        "diagnostics_watertight": d.watertight,
        "volume": mesh.signed_volume(),
        "boundary_edges": d.boundary_edges,
        "non_manifold_edges": d.non_manifold_edges,
        "non_manifold_vertices": d.non_manifold_vertices,
        "inconsistent_edges": d.inconsistent_edges,
        "degenerate_triangles": d.degenerate_triangles,
        "inverted_shells": d.inverted_shells,
        "geom_self_intersections_checked": d.self_intersections_checked,
        "geom_self_intersections": d.self_intersections,
        "kernel_validate_ok": v.is_ok(),
        "kernel_validate_err": v.err().map(|e| e.to_string()),
        "kernel_inspect_ok": i.is_ok(),
        "kernel_inspect_err": i.as_ref().err().map(|e| e.to_string()),
        "kernel_self_intersecting": i.as_ref().ok().map(|x| x.self_intersecting),
        "kernel_volume": i.as_ref().ok().map(|x| x.volume),
        "kernel_tris": i.as_ref().ok().map(|x| x.tris),
    });
    println!("{out}");
}
