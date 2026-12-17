#![no_main]
// SPDX-License-Identifier: MIT
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    // Parser must return Ok or Err on arbitrary bytes: no panic, hang, or
    // unbounded allocation.
    let _ = fettle_io::threemf::read_ex(data, &fettle_io::threemf::ThreeMfLimits::default());
});
