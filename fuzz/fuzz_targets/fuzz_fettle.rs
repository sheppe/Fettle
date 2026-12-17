#![no_main]
// SPDX-License-Identifier: MIT
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    // .fettle loader: any bytes must produce a clean Ok/Err, never panic,
    // hang, or allocate based on unverified declared lengths.
    let _ = fettle_scene::project::decode_scene(data);
});
