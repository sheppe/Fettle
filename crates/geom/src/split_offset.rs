// SPDX-License-Identifier: MIT
//! Bounded, STL-durable split-vertex offsets (D-F13-7).
//!
//! Bowtie/pinch fan splits copy a vertex and move the copy slightly so exact
//! re-welding after binary-STL (f32) export does not merge it back. The old
//! unbounded `1 + 0.25*new_vertices` growth is replaced by a fixed ladder:
//! zero offset if it could survive (it cannot when f32 coordinates equal the
//! original), then the smallest constant factor (0.25x `diag * 1e-4`, i.e.
//! 0.25 of the historical base epsilon) that rounds to distinct f32
//! coordinates and does not collide with any existing/planned vertex. The
//! ladder is capped at 8x the base epsilon, so offsets remain bounded.

use crate::hash::FxHashSet;
use crate::vec::Vec3;

/// Historical base split offset scale (fraction of bbox diagonal).
pub const SPLIT_OFFSET_BASE_SCALE: f64 = 1e-4;
/// Deterministic bounded multiplier ladder in increasing order.
pub const SPLIT_OFFSET_FACTORS: [f64; 7] = [0.0, 0.25, 0.5, 1.0, 2.0, 4.0, 8.0];

#[inline]
fn round_f32(x: f64) -> f32 {
    x as f32
}

#[inline]
pub fn exact_key(p: Vec3) -> [u64; 3] {
    let f = |x: f64| if x == 0.0 { 0 } else { x.to_bits() };
    [f(p.x), f(p.y), f(p.z)]
}

#[inline]
pub fn f32_key(p: Vec3) -> [u32; 3] {
    let f = |x: f64| {
        let r = round_f32(x);
        if r == 0.0 { 0 } else { r.to_bits() }
    };
    [f(p.x), f(p.y), f(p.z)]
}

/// Existing + planned vertex positions for collision and f32 durability
/// checks during bowtie/pinch splitting.
pub struct SplitOffsetIndex {
    exact: FxHashSet<[u64; 3]>,
    f32: FxHashSet<[u32; 3]>,
}

impl SplitOffsetIndex {
    pub fn from_positions(positions: &[Vec3]) -> Self {
        let mut exact = FxHashSet::default();
        let mut f32 = FxHashSet::default();
        exact.reserve(positions.len());
        f32.reserve(positions.len());
        for &p in positions {
            exact.insert(exact_key(p));
            f32.insert(f32_key(p));
        }
        Self { exact, f32 }
    }

    /// Candidate offsets in deterministic ladder order that survive the
    /// binary-STL f32 round-trip and do not collide with already-reserved or
    /// existing positions. Does not reserve anything, so callers can validate
    /// pair safety before committing the chosen candidate (D-F14-4).
    pub fn candidate_offsets(&self, base: Vec3, dir: Vec3, diag: f64) -> Vec<Vec3> {
        if !diag.is_finite() || diag <= 0.0 || !base.is_finite() || !dir.is_finite() {
            return Vec::new();
        }
        let base_f32 = f32_key(base);
        let base_exact = exact_key(base);
        let unit = if dir.length_sq() > 0.0 {
            dir.normalized()
        } else {
            Vec3::new(1.0, 1.0, 1.0).normalized()
        };
        let mut out = Vec::new();
        for factor in SPLIT_OFFSET_FACTORS {
            let candidate = base + unit * (diag * SPLIT_OFFSET_BASE_SCALE * factor);
            if !candidate.is_finite() {
                continue;
            }
            let k32 = f32_key(candidate);
            if k32 == base_f32 || self.f32.contains(&k32) {
                continue;
            }
            let ke = exact_key(candidate);
            if ke == base_exact || self.exact.contains(&ke) {
                continue;
            }
            out.push(candidate);
        }
        out
    }

    /// Reserve a previously validated candidate so subsequent split vertices
    /// cannot collide with it.
    pub fn reserve(&mut self, p: Vec3) {
        self.exact.insert(exact_key(p));
        self.f32.insert(f32_key(p));
    }

    /// Choose and reserve the smallest bounded durable offset for a copied
    /// fan vertex. Returns `None` when every ladder step collides.
    pub fn place(&mut self, base: Vec3, dir: Vec3, diag: f64) -> Option<Vec3> {
        let candidate = self.candidate_offsets(base, dir, diag).into_iter().next()?;
        self.reserve(candidate);
        Some(candidate)
    }
}
