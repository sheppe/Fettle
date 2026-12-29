// SPDX-License-Identifier: MIT
//! Bounded STL-durable split offsets (D-F13-7).

use fettle_geom::Vec3;
use fettle_geom::split_offset::{SplitOffsetIndex, f32_key};

#[test]
fn split_offset_ladder_is_bounded_minimal_and_f32_durable() {
    let base = Vec3::new(10.0, 20.0, 30.0);
    let positions = vec![base, Vec3::new(50.0, 20.0, 30.0)];
    let mut idx = SplitOffsetIndex::from_positions(&positions);
    let diag = 40.0;
    let dir = Vec3::new(0.0, 0.0, 1.0);
    let unit = diag * 1e-4 * 0.25;
    let p1 = idx.place(base, dir, diag).expect("first placement");
    assert!(p1 != base, "zero/same-f32 offset must never be chosen");
    assert!((p1 - base).length() > 0.0);
    assert!(
        ((p1 - base).length() - unit).abs() < 1e-12,
        "smallest ladder rung is 0.25x base epsilon, got {}",
        (p1 - base).length()
    );
    assert_ne!(f32_key(p1), f32_key(base));
    // Reusing the same base/direction must collide and escalate one rung,
    // still bounded by 8x the base epsilon.
    let p2 = idx.place(base, dir, diag).expect("second placement");
    assert!(
        ((p2 - base).length() - unit * 2.0).abs() < 1e-12,
        "collision must bump to 0.5x epsilon, got {}",
        (p2 - base).length()
    );
    assert_ne!(f32_key(p2), f32_key(p1));
    assert!(p2 != base);
    assert!((p2 - base).length() <= diag * 1e-4 * 8.0);
}

#[test]
fn split_offset_rejects_non_finite_or_returns_none_when_ladder_exhausted() {
    let base = Vec3::ZERO;
    let mut idx = SplitOffsetIndex::from_positions(&[base]);
    assert!(
        idx.place(
            Vec3::new(f64::NAN, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            10.0
        )
        .is_none()
    );
    assert!(idx.place(base, Vec3::new(1.0, 0.0, 0.0), 0.0).is_none());
    // Exhaust the 6 nonzero rungs along one direction; next must be None.
    for _ in 0..6 {
        assert!(idx.place(base, Vec3::new(1.0, 0.0, 0.0), 10.0).is_some());
    }
    assert!(idx.place(base, Vec3::new(1.0, 0.0, 0.0), 10.0).is_none());
}
