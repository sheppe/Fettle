// SPDX-License-Identifier: MIT
//! Indexed triangle mesh and axis-aligned bounding box.

use crate::vec::Vec3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
    pub min: Vec3,
    pub max: Vec3,
}

impl Default for Aabb {
    fn default() -> Self {
        Self::empty()
    }
}

impl Aabb {
    #[inline]
    pub const fn empty() -> Self {
        Self {
            min: Vec3::new(f64::INFINITY, f64::INFINITY, f64::INFINITY),
            max: Vec3::new(f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY),
        }
    }
    pub fn from_points<'a>(pts: impl IntoIterator<Item = &'a Vec3>) -> Self {
        let mut b = Self::empty();
        for &p in pts {
            b.expand_point(p);
        }
        b
    }
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.min.x > self.max.x || self.min.y > self.max.y || self.min.z > self.max.z
    }
    #[inline]
    pub fn expand_point(&mut self, p: Vec3) {
        self.min = self.min.min(p);
        self.max = self.max.max(p);
    }
    #[inline]
    pub fn expand_aabb(&mut self, o: &Aabb) {
        if !o.is_empty() {
            self.min = self.min.min(o.min);
            self.max = self.max.max(o.max);
        }
    }
    #[inline]
    pub fn center(&self) -> Vec3 {
        (self.min + self.max) * 0.5
    }
    #[inline]
    pub fn extents(&self) -> Vec3 {
        self.max - self.min
    }
    #[inline]
    pub fn max_extent(&self) -> f64 {
        if self.is_empty() {
            return 0.0;
        }
        let e = self.extents();
        e.x.max(e.y).max(e.z)
    }
    #[inline]
    pub fn diagonal(&self) -> f64 {
        if self.is_empty() {
            return 0.0;
        }
        self.extents().length()
    }
    #[inline]
    pub fn overlaps(&self, o: &Aabb) -> bool {
        self.min.x <= o.max.x
            && self.max.x >= o.min.x
            && self.min.y <= o.max.y
            && self.max.y >= o.min.y
            && self.min.z <= o.max.z
            && self.max.z >= o.min.z
    }
    #[inline]
    pub fn overlaps_tol(&self, o: &Aabb, tol: f64) -> bool {
        self.min.x - tol <= o.max.x
            && self.max.x + tol >= o.min.x
            && self.min.y - tol <= o.max.y
            && self.max.y + tol >= o.min.y
            && self.min.z - tol <= o.max.z
            && self.max.z + tol >= o.min.z
    }
}

/// Indexed triangle mesh. Positions are f64 millimetres; winding is CCW seen
/// from outside for a correctly oriented solid.
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub positions: Vec<Vec3>,
    pub tris: Vec<[u32; 3]>,
}

impl Mesh {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn with_capacity(verts: usize, tris: usize) -> Self {
        Self {
            positions: Vec::with_capacity(verts),
            tris: Vec::with_capacity(tris),
        }
    }
    pub fn is_empty(&self) -> bool {
        self.tris.is_empty()
    }
    pub fn bbox(&self) -> Aabb {
        let mut b = Aabb::empty();
        for t in &self.tris {
            for &i in t {
                if let Some(p) = self.positions.get(i as usize) {
                    b.expand_point(*p);
                }
            }
        }
        b
    }
    pub fn bbox_all(&self) -> Aabb {
        Aabb::from_points(self.positions.iter())
    }
    pub fn triangle_area(&self, t: [u32; 3]) -> f64 {
        triangle_area(
            self.positions[t[0] as usize],
            self.positions[t[1] as usize],
            self.positions[t[2] as usize],
        )
    }
    pub fn triangle_normal(&self, t: [u32; 3]) -> Vec3 {
        let a = self.positions[t[0] as usize];
        let b = self.positions[t[1] as usize];
        let c = self.positions[t[2] as usize];
        (b - a).cross(c - a).normalized()
    }
    /// Signed volume via the divergence theorem (sum of signed tetrahedra).
    /// Positive for outward-facing (CCW) closed shells.
    pub fn signed_volume(&self) -> f64 {
        let mut v = 0.0;
        for t in &self.tris {
            let (Some(&a), Some(&b), Some(&c)) = (
                self.positions.get(t[0] as usize),
                self.positions.get(t[1] as usize),
                self.positions.get(t[2] as usize),
            ) else {
                continue;
            };
            v += a.dot(b.cross(c));
        }
        v / 6.0
    }
    pub fn surface_area(&self) -> f64 {
        self.tris.iter().map(|&t| self.triangle_area(t)).sum()
    }
    /// Compact positions to only referenced vertices, remapping triangles.
    pub fn compacted(&self) -> Mesh {
        let mut remap = vec![u32::MAX; self.positions.len()];
        let mut positions = Vec::new();
        let mut tris = Vec::with_capacity(self.tris.len());
        for t in &self.tris {
            let mut nt = [0u32; 3];
            let mut ok = true;
            for k in 0..3 {
                let idx = t[k] as usize;
                if idx >= self.positions.len() {
                    ok = false;
                    break;
                }
                if remap[idx] == u32::MAX {
                    remap[idx] = positions.len() as u32;
                    positions.push(self.positions[idx]);
                }
                nt[k] = remap[idx];
            }
            if ok {
                tris.push(nt);
            }
        }
        Mesh { positions, tris }
    }
}

#[inline]
pub fn triangle_area(a: Vec3, b: Vec3, c: Vec3) -> f64 {
    0.5 * (b - a).cross(c - a).length()
}

#[inline]
pub fn triangle_area_sq(a: Vec3, b: Vec3, c: Vec3) -> f64 {
    0.25 * (b - a).cross(c - a).length_sq()
}
