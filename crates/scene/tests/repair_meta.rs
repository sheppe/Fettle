// SPDX-License-Identifier: MIT
//! DR8-T3 (D-F8-1): `deep_offer` predicate inputs on `RepairMeta`.

use fettle_scene::engine::RepairMeta;

fn meta(
    status: &str,
    remaining: usize,
    after_watertight: bool,
    kernel_rejected: bool,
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
        kernel_rejected,
        self_intersections_checked: true,
    }
}

#[test]
fn clean_watertight_kernel_accepted_results_do_not_offer_deep_repair() {
    for status in ["clean", "checked", "repaired", "flagged"] {
        let m = meta(status, 0, true, false);
        assert!(!m.deep_offer(), "{status}");
    }
}

#[test]
fn every_unclean_outcome_offers_deep_repair() {
    // Blocking issues remain (meshes with remaining > 0).
    assert!(meta("partially_repaired", 1, true, false).deep_offer());
    assert!(meta("repaired", 1, true, false).deep_offer());
    // Non-watertight residue even with a zero issue counter (dragon-head class).
    assert!(meta("partially_repaired", 0, false, false).deep_offer());
    assert!(meta("clean", 0, false, false).deep_offer());
    // Status alone says partial / could-not.
    assert!(meta("partially_repaired", 0, true, false).deep_offer());
    assert!(meta("could_not_repair", 0, true, false).deep_offer());
    // Kernel validation ran and rejected the result (D-F8-8).
    assert!(meta("repaired", 0, true, true).deep_offer());
    // Unknown/failed status is not a clean outcome either.
    assert!(meta("failed", 0, true, false).deep_offer());
    // Kernel validation skipped (false, not rejected) with clean diagnostics.
    assert!(!meta("repaired", 0, true, false).deep_offer());
}
