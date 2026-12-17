#![no_main]
// SPDX-License-Identifier: MIT
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    // Repair pipeline: arbitrary bytes -> STL parse (binary or ASCII) ->
    // real fettle_repair pipeline -> in-memory STL + 3MF export. No disk I/O,
    // and a size cap keeps execution cheap. Unreadable input just returns.
    if data.len() > 256 * 1024 {
        return;
    }
    let Ok((mesh, _warnings)) = fettle_io::stl::read_ex(data) else {
        return;
    };
    if mesh.tris.is_empty() || mesh.tris.len() > 20_000 {
        return;
    }
    let opts = fettle_repair::RepairOptions {
        // Keep the fuzzer fast: run the full repair pipeline without the
        // expensive external-kernel validation pass.
        validate_with_kernel: false,
        ..Default::default()
    };
    let out = fettle_repair::repair_with_options(&mesh, &opts);
    let _stl = fettle_io::stl::write_binary(&out.mesh);
    if !out.mesh.tris.is_empty() {
        let _3mf = fettle_io::threemf::write(&out.mesh, None);
    }
});
