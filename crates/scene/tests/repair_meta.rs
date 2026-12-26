// SPDX-License-Identifier: MIT
//! DR8-T3 (D-F8-1): `deep_offer` predicate inputs on `RepairMeta`.

use fettle_scene::engine::RepairMeta;

fn meta(
    status: &str,
    remaining: usize,
    after_watertight: bool,
    kernel_ok: Option<bool>,
) -> RepairMeta {
    RepairMeta {
        before_tris: 100,
        before_watertight: false,
        before_volume: 100.0,
        after_tris: 100,
        after_watertight,
        after_volume: 100.0,
        status: status.to_string(),
        found: 1,
        fixed: 1,
        remaining,
        warnings: 0,
        remaining_category: None,
        item_lines: Vec::new(),
        result_line: String::new(),
        kernel_ok,
    }
}

#[test]
fn clean_watertight_kernel_accepted_results_do_not_offer_deep_repair() {
    for status in ["clean", "checked", "repaired", "flagged"] {
        for kernel in [Some(true), None] {
            let m = meta(status, 0, true, kernel);
            assert!(!m.deep_offer(), "{status} kernel={kernel:?}");
        }
    }
}

#[test]
fn every_unclean_outcome_offers_deep_repair() {
    // Blocking issues remain (meshes with remaining > 0).
    assert!(meta("partially_repaired", 1, true, Some(true)).deep_offer());
    assert!(meta("repaired", 1, true, None).deep_offer());
    // Non-watertight residue even with a zero issue counter (dragon-head class).
    assert!(meta("partially_repaired", 0, false, None).deep_offer());
    assert!(meta("clean", 0, false, Some(true)).deep_offer());
    // Status alone says partial / could-not.
    assert!(meta("partially_repaired", 0, true, Some(true)).deep_offer());
    assert!(meta("could_not_repair", 0, true, Some(true)).deep_offer());
    // Kernel validation rejected the result.
    assert!(meta("repaired", 0, true, Some(false)).deep_offer());
    // Unknown/failed status is not a clean outcome either.
    assert!(meta("failed", 0, true, None).deep_offer());
    // Kernel validation skipped (None) is not treated as rejection.
    assert!(!meta("repaired", 0, true, None).deep_offer());
}
