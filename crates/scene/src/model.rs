// SPDX-License-Identifier: MIT
//! Scene model: ordered objects with stable ids, non-destructive groups,
//! selection, colours, visibility, deterministic state digest.

use fettle_geom::{Aabb, Mat4, Mesh, Vec3};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub type ObjId = u64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgb(pub [u8; 3]);

impl Rgb {
    pub fn parse_hex(s: &str) -> Option<Rgb> {
        let h = s.strip_prefix('#')?;
        if h.len() != 6 || !h.chars().all(|c| c.is_ascii_hexdigit()) {
            return None;
        }
        let r = u8::from_str_radix(&h[0..2], 16).ok()?;
        let g = u8::from_str_radix(&h[2..4], 16).ok()?;
        let b = u8::from_str_radix(&h[4..6], 16).ok()?;
        Some(Rgb([r, g, b]))
    }
    pub fn to_hex(self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.0[0], self.0[1], self.0[2])
    }
    pub fn to_rgba(self) -> [u8; 4] {
        [self.0[0], self.0[1], self.0[2], 255]
    }
}

#[derive(Clone, Debug)]
pub struct Object {
    pub id: ObjId,
    pub name: String,
    /// Primitive kind / source label used in reports ("box", "import", ...).
    pub kind: String,
    pub parent: Option<ObjId>,
    pub mesh: Mesh,
    pub transform: Mat4,
    pub color: Option<Rgb>,
    pub visible: bool,
    /// Stable FNV-1a content digest of `mesh` (identity-space geometry only;
    /// excludes transform/colour/selection/visibility). Kept in sync by
    /// `Object::new` / `Object::set_mesh` / `refresh_mesh_cache`.
    pub mesh_digest: String,
    /// Cached local-space bbox of `mesh`, so `world_bbox()` is O(8) instead of
    /// O(vertices). Kept in sync by the same cache-refresh methods.
    pub local_bbox: Aabb,
}

impl Object {
    /// Construct an object and populate its derived mesh caches.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: ObjId,
        name: impl Into<String>,
        kind: impl Into<String>,
        parent: Option<ObjId>,
        mesh: Mesh,
        transform: Mat4,
        color: Option<Rgb>,
        visible: bool,
    ) -> Self {
        let local_bbox = mesh.bbox();
        let mesh_digest = mesh_digest(&mesh);
        Self {
            id,
            name: name.into(),
            kind: kind.into(),
            parent,
            mesh,
            transform,
            color,
            visible,
            mesh_digest,
            local_bbox,
        }
    }

    /// Replace the mesh and refresh its digest + local bbox caches.
    pub fn set_mesh(&mut self, mesh: Mesh) {
        self.mesh = mesh;
        self.refresh_mesh_cache();
    }

    /// Stable content digest of the identity-space mesh geometry.
    pub fn mesh_digest(&self) -> &str {
        &self.mesh_digest
    }

    /// Refresh derived mesh metadata after an intentional in-place mesh edit.
    pub fn refresh_mesh_cache(&mut self) {
        self.mesh_digest = mesh_digest(&self.mesh);
        self.local_bbox = self.mesh.bbox();
    }

    pub fn world_mesh(&self) -> Mesh {
        let positions = self
            .mesh
            .positions
            .iter()
            .map(|&p| self.transform.transform_point(p))
            .collect();
        let mut tris = self.mesh.tris.clone();
        if self.transform.determinant3() < 0.0 {
            for t in &mut tris {
                t.swap(1, 2);
            }
        }
        Mesh { positions, tris }
    }

    /// World-space bbox in O(8): transform the 8 corners of the cached local
    /// bbox when the transform is non-identity (affine transforms map axis
    /// aligned box extrema to corners).
    pub fn world_bbox(&self) -> Aabb {
        if self.local_bbox.is_empty() || self.transform.m == Mat4::IDENTITY.m {
            return self.local_bbox;
        }
        let lo = self.local_bbox.min;
        let hi = self.local_bbox.max;
        let mut bb = Aabb::empty();
        for x in [lo.x, hi.x] {
            for y in [lo.y, hi.y] {
                for z in [lo.z, hi.z] {
                    bb.expand_point(self.transform.transform_point(Vec3::new(x, y, z)));
                }
            }
        }
        bb
    }
}

#[derive(Clone, Debug)]
pub struct Group {
    pub id: ObjId,
    pub name: String,
    pub parent: Option<ObjId>,
    pub children: Vec<ObjId>,
    pub visible: bool,
}

#[derive(Clone, Debug)]
pub struct Scene {
    pub objects: Vec<Object>,
    pub groups: Vec<Group>,
    pub selection: Vec<ObjId>,
    pub next_id: ObjId,
    pub counters: BTreeMap<String, u32>,
}

impl Default for Scene {
    fn default() -> Self {
        Self {
            objects: Vec::new(),
            groups: Vec::new(),
            selection: Vec::new(),
            next_id: 1,
            counters: BTreeMap::new(),
        }
    }
}

impl Scene {
    pub fn alloc_id(&mut self) -> ObjId {
        let id = self.next_id;
        self.next_id += 1;
        id
    }
    pub fn object(&self, id: ObjId) -> Option<&Object> {
        self.objects.iter().find(|o| o.id == id)
    }
    pub fn object_mut(&mut self, id: ObjId) -> Option<&mut Object> {
        self.objects.iter_mut().find(|o| o.id == id)
    }
    pub fn group(&self, id: ObjId) -> Option<&Group> {
        self.groups.iter().find(|g| g.id == id)
    }
    pub fn group_mut(&mut self, id: ObjId) -> Option<&mut Group> {
        self.groups.iter_mut().find(|g| g.id == id)
    }
    pub fn is_group(&self, id: ObjId) -> bool {
        self.groups.iter().any(|g| g.id == id)
    }
    pub fn name_exists(&self, name: &str, except: Option<ObjId>) -> bool {
        self.objects
            .iter()
            .any(|o| o.name == name && Some(o.id) != except)
            || self
                .groups
                .iter()
                .any(|g| g.name == name && Some(g.id) != except)
    }
    pub fn any_name(&self, name: &str) -> Option<ObjId> {
        self.objects
            .iter()
            .find(|o| o.name == name)
            .map(|o| o.id)
            .or_else(|| self.groups.iter().find(|g| g.name == name).map(|g| g.id))
    }
    pub fn unique_name(&self, base: &str) -> String {
        if !self.name_exists(base, None) {
            return base.to_string();
        }
        let mut n = 2;
        loop {
            let candidate = format!("{base}_{n}");
            if !self.name_exists(&candidate, None) {
                return candidate;
            }
            n += 1;
        }
    }
    pub fn next_counter(&mut self, kind_key: &str) -> u32 {
        let c = self.counters.entry(kind_key.to_string()).or_insert(0);
        *c += 1;
        *c
    }
    /// Expand an id (object or group) to descendant object ids in order.
    pub fn expand_objects(&self, id: ObjId) -> Vec<ObjId> {
        if let Some(o) = self.object(id) {
            let _ = o;
            vec![id]
        } else if let Some(g) = self.group(id) {
            let mut out = Vec::new();
            for &c in &g.children {
                out.extend(self.expand_objects(c));
            }
            out
        } else {
            Vec::new()
        }
    }
    pub fn expand_ids(&self, ids: &[ObjId]) -> Vec<ObjId> {
        let mut out = Vec::new();
        for &id in ids {
            for oid in self.expand_objects(id) {
                if !out.contains(&oid) {
                    out.push(oid);
                }
            }
        }
        out
    }
    pub fn descendants_of_group(&self, gid: ObjId) -> Vec<ObjId> {
        self.group(gid)
            .map(|g| {
                let mut out = Vec::new();
                for &c in &g.children {
                    out.extend(self.expand_objects(c));
                }
                out
            })
            .unwrap_or_default()
    }
    pub fn detach_object(&mut self, id: ObjId) {
        if let Some(o) = self.object(id)
            && let Some(pid) = o.parent
            && let Some(g) = self.group_mut(pid)
        {
            g.children.retain(|&c| c != id);
        }
        if let Some(o) = self.object_mut(id) {
            o.parent = None;
        }
    }
    pub fn detach_group(&mut self, id: ObjId) {
        if let Some(g) = self.group_mut(id) {
            g.parent = None;
        }
        for g in &mut self.groups {
            g.children.retain(|&c| c != id);
        }
    }
    pub fn remove_objects(&mut self, ids: &[ObjId]) {
        let set: BTreeSet<ObjId> = ids.iter().copied().collect();
        for g in &mut self.groups {
            g.children.retain(|c| !set.contains(c));
        }
        self.objects.retain(|o| !set.contains(&o.id));
        self.selection.retain(|id| !set.contains(id));
    }
    /// Scene order object ids (objects vec order).
    pub fn all_object_ids(&self) -> Vec<ObjId> {
        self.objects.iter().map(|o| o.id).collect()
    }
    /// All visible object ids (explicitly visible and not inside a hidden group).
    pub fn visible_object_ids(&self) -> Vec<ObjId> {
        self.objects
            .iter()
            .filter(|o| o.visible && self.ancestors_visible(o.id))
            .map(|o| o.id)
            .collect()
    }
    pub fn ancestors_visible(&self, id: ObjId) -> bool {
        let mut cur = self
            .object(id)
            .and_then(|o| o.parent)
            .or_else(|| self.group(id).and_then(|g| g.parent));
        let mut guard = 0;
        while let Some(pid) = cur {
            if let Some(g) = self.group(pid) {
                if !g.visible {
                    return false;
                }
                cur = g.parent;
            } else {
                break;
            }
            guard += 1;
            if guard > 64 {
                break;
            }
        }
        true
    }
    /// Is `ancestor` an ancestor group of `id` (cycle guard)?
    pub fn is_ancestor(&self, ancestor: ObjId, mut id: ObjId) -> bool {
        let mut guard = 0;
        loop {
            let parent = self
                .object(id)
                .and_then(|o| o.parent)
                .or_else(|| self.group(id).and_then(|g| g.parent));
            match parent {
                Some(p) if p == ancestor => return true,
                Some(p) => id = p,
                None => return false,
            }
            guard += 1;
            if guard > 64 {
                return false;
            }
        }
    }

    /// Deterministic 64-bit FNV-1a digest over all scene state (units mm).
    /// Canonical content digest: objects, groups, transforms, colours,
    /// visibility and meshes only (excludes selection, counters and next_id).
    /// Used for UI ↔ headless seam comparisons.
    pub fn content_digest(&self) -> String {
        let mut h = Fnv::new();
        h.u64(self.objects.len() as u64);
        for o in &self.objects {
            h.u64(o.id);
            h.str(&o.name);
            h.str(&o.kind);
            h.opt_id(o.parent);
            h.bool(o.visible);
            match o.color {
                Some(c) => {
                    h.u8(1);
                    h.bytes(&c.0);
                }
                None => h.u8(0),
            }
            for row in &o.transform.m {
                for v in row {
                    h.u64(v.to_bits());
                }
            }
            h.u64(o.mesh.positions.len() as u64);
            for p in &o.mesh.positions {
                h.u64(p.x.to_bits());
                h.u64(p.y.to_bits());
                h.u64(p.z.to_bits());
            }
            h.u64(o.mesh.tris.len() as u64);
            for t in &o.mesh.tris {
                h.u64(t[0] as u64);
                h.u64(t[1] as u64);
                h.u64(t[2] as u64);
            }
        }
        h.u64(self.groups.len() as u64);
        for g in &self.groups {
            h.u64(g.id);
            h.str(&g.name);
            h.opt_id(g.parent);
            h.bool(g.visible);
            h.u64(g.children.len() as u64);
            for &c in &g.children {
                h.u64(c);
            }
        }
        format!("{:016x}", h.finish())
    }

    pub fn digest(&self) -> String {
        let mut h = Fnv::new();
        h.u64(self.next_id);
        h.u64(self.objects.len() as u64);
        for o in &self.objects {
            h.u64(o.id);
            h.str(&o.name);
            h.str(&o.kind);
            h.opt_id(o.parent);
            h.bool(o.visible);
            match o.color {
                Some(c) => {
                    h.u8(1);
                    h.bytes(&c.0);
                }
                None => h.u8(0),
            }
            for row in &o.transform.m {
                for v in row {
                    h.u64(v.to_bits());
                }
            }
            h.u64(o.mesh.positions.len() as u64);
            for p in &o.mesh.positions {
                h.u64(p.x.to_bits());
                h.u64(p.y.to_bits());
                h.u64(p.z.to_bits());
            }
            h.u64(o.mesh.tris.len() as u64);
            for t in &o.mesh.tris {
                h.u64(t[0] as u64);
                h.u64(t[1] as u64);
                h.u64(t[2] as u64);
            }
        }
        h.u64(self.groups.len() as u64);
        for g in &self.groups {
            h.u64(g.id);
            h.str(&g.name);
            h.opt_id(g.parent);
            h.bool(g.visible);
            h.u64(g.children.len() as u64);
            for &c in &g.children {
                h.u64(c);
            }
        }
        h.u64(self.selection.len() as u64);
        for &s in &self.selection {
            h.u64(s);
        }
        h.u64(self.counters.len() as u64);
        for (k, v) in &self.counters {
            h.str(k);
            h.u64(*v as u64);
        }
        format!("{:016x}", h.finish())
    }
}

pub struct Fnv(u64);

impl Default for Fnv {
    fn default() -> Self {
        Self::new()
    }
}

impl Fnv {
    pub fn new() -> Self {
        Fnv(0xcbf29ce484222325)
    }
    pub fn bytes(&mut self, b: &[u8]) {
        for &x in b {
            self.0 ^= x as u64;
            self.0 = self.0.wrapping_mul(0x100000001b3);
        }
    }
    pub fn u8(&mut self, x: u8) {
        self.bytes(&[x]);
    }
    pub fn u64(&mut self, x: u64) {
        self.bytes(&x.to_le_bytes());
    }
    pub fn bool(&mut self, b: bool) {
        self.u8(u8::from(b));
    }
    pub fn str(&mut self, s: &str) {
        self.u64(s.len() as u64);
        self.bytes(s.as_bytes());
    }
    pub fn opt_id(&mut self, v: Option<ObjId>) {
        match v {
            Some(id) => {
                self.u8(1);
                self.u64(id);
            }
            None => self.u8(0),
        }
    }
    pub fn finish(&self) -> u64 {
        self.0
    }
}

/// Deterministic mesh digest (for golden tests).
pub fn mesh_digest(mesh: &Mesh) -> String {
    let mut h = Fnv::new();
    h.u64(mesh.positions.len() as u64);
    for p in &mesh.positions {
        h.u64(p.x.to_bits());
        h.u64(p.y.to_bits());
        h.u64(p.z.to_bits());
    }
    h.u64(mesh.tris.len() as u64);
    for t in &mesh.tris {
        h.u64(t[0] as u64);
        h.u64(t[1] as u64);
        h.u64(t[2] as u64);
    }
    format!("{:016x}", h.finish())
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TransformDoc {
    pub m: [[f64; 4]; 4],
}

pub fn vec3(v: Vec3) -> [f64; 3] {
    [v.x, v.y, v.z]
}
