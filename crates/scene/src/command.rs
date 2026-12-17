// SPDX-License-Identifier: MIT
//! Validated script commands (all lengths already converted to millimetres).

use crate::model::Rgb;
use fettle_geom::Vec3;
use std::path::PathBuf;

#[derive(Clone, Debug)]
pub enum PrimSpec {
    Box {
        size: [f64; 3],
    },
    Wedge {
        size: [f64; 3],
    },
    Cylinder {
        radius: f64,
        height: f64,
        segments: usize,
    },
    Cone {
        radius: f64,
        top_radius: f64,
        height: f64,
        segments: usize,
    },
    Sphere {
        radius: f64,
        segments: usize,
        rings: usize,
    },
    Torus {
        major_radius: f64,
        minor_radius: f64,
        segments: usize,
        tube_segments: usize,
    },
}

impl PrimSpec {
    pub fn kind_key(&self) -> &'static str {
        match self {
            PrimSpec::Box { .. } => "Box",
            PrimSpec::Wedge { .. } => "Wedge",
            PrimSpec::Cylinder { .. } => "Cylinder",
            PrimSpec::Cone { .. } => "Cone",
            PrimSpec::Sphere { .. } => "Sphere",
            PrimSpec::Torus { .. } => "Torus",
        }
    }
    pub fn kind_lower(&self) -> &'static str {
        match self {
            PrimSpec::Box { .. } => "box",
            PrimSpec::Wedge { .. } => "wedge",
            PrimSpec::Cylinder { .. } => "cylinder",
            PrimSpec::Cone { .. } => "cone",
            PrimSpec::Sphere { .. } => "sphere",
            PrimSpec::Torus { .. } => "torus",
        }
    }
}

#[derive(Clone, Debug)]
pub enum BoolOpSpec {
    Merge,
    Subtract,
    Intersect,
}

impl BoolOpSpec {
    pub fn label(&self) -> &'static str {
        match self {
            BoolOpSpec::Merge => "Merge",
            BoolOpSpec::Subtract => "Subtract",
            BoolOpSpec::Intersect => "Intersect",
        }
    }
    pub fn lower(&self) -> &'static str {
        match self {
            BoolOpSpec::Merge => "merge",
            BoolOpSpec::Subtract => "subtract",
            BoolOpSpec::Intersect => "intersect",
        }
    }
    pub fn to_ops(&self) -> fettle_ops::booleans::BoolKind {
        match self {
            BoolOpSpec::Merge => fettle_ops::booleans::BoolKind::Merge,
            BoolOpSpec::Subtract => fettle_ops::booleans::BoolKind::Subtract,
            BoolOpSpec::Intersect => fettle_ops::booleans::BoolKind::Intersect,
        }
    }
}

#[derive(Clone, Debug)]
pub enum PlaneSpec {
    Axis { axis: String, offset_mm: f64 },
    PointNormal { point: Vec3, normal: Vec3 },
}

#[derive(Clone, Debug)]
pub enum EmbossPlacement {
    Named(String),
    Plane { point: Vec3, normal: Vec3 },
}

#[derive(Clone, Debug)]
pub enum SettleFace {
    Named(String),
    Index(usize),
}

#[derive(Clone, Debug)]
pub enum SimplifySpec {
    Ratio(f64),
    Target(usize),
}

#[derive(Clone, Debug)]
pub enum RotateSpec {
    Axis { axis: Vec3, label: Option<String> }, // label Some("x"|"y"|"z") or None for vector
    Euler([f64; 3]),
}

#[derive(Clone, Debug)]
pub enum Command {
    Import {
        path_display: String,
        path: PathBuf,
        name: Option<String>,
    },
    Add {
        spec: PrimSpec,
        name: Option<String>,
        at_mm: Option<Vec3>,
    },
    Repair {
        targets: Option<Vec<String>>,
        thickness_mm: f64,
    },
    Duplicate {
        targets: Option<Vec<String>>,
    },
    Delete {
        targets: Option<Vec<String>>,
    },
    Select {
        targets: SelectSpec,
    },
    Move {
        by_mm: Vec3,
        targets: Option<Vec<String>>,
    },
    Rotate {
        rotation: RotateSpec,
        degrees: f64,
        targets: Option<Vec<String>>,
    },
    Scale {
        factors: [f64; 3],
        targets: Option<Vec<String>>,
    },
    Snap {
        mode: SnapMode,
        step_mm: f64,
        to: Option<String>,
        targets: Option<Vec<String>>,
    },
    Group {
        targets: Option<Vec<String>>,
        name: Option<String>,
    },
    Ungroup {
        target: Option<String>,
    },
    Boolean {
        op: BoolOpSpec,
        targets: Option<Vec<String>>,
        name: Option<String>,
    },
    Cut {
        plane: PlaneSpec,
        keep: String, // top | bottom | both
        target: Option<String>,
    },
    Hollow {
        thickness_mm: f64,
        target: Option<String>,
    },
    Simplify {
        spec: SimplifySpec,
        target: Option<String>,
    },
    Emboss {
        text: String,
        font_path: PathBuf,
        font_display: String,
        size_mm: f64,
        depth_mm: f64,
        raised: bool,
        placement: EmbossPlacement,
        target: Option<String>,
    },
    Settle {
        face: Option<SettleFace>,
        target: Option<String>,
    },
    Lithophane {
        image_path: PathBuf,
        image_display: String,
        width_mm: f64,
        height_mm: f64,
        min_thickness_mm: f64,
        max_thickness_mm: f64,
        resolution_mm: f64,
        invert: bool,
        name: Option<String>,
    },
    SetColor {
        color: Rgb,
        targets: Option<Vec<String>>,
    },
    Rename {
        target: Option<String>,
        name: String,
    },
    SetVisible {
        visible: bool,
        targets: Option<Vec<String>>,
    },
    Undo,
    Redo,
    Save {
        path: PathBuf,
        display_path: String,
    },
    Open {
        path: PathBuf,
        display_path: String,
    },
    Export {
        path: PathBuf,
        display_path: String,
        targets: Option<Vec<String>>,
    },
}

impl Command {
    pub fn cmd_name(&self) -> &'static str {
        match self {
            Command::Import { .. } => "import",
            Command::Add { spec, .. } => {
                let _ = spec;
                "add"
            }
            Command::Repair { .. } => "repair",
            Command::Duplicate { .. } => "duplicate",
            Command::Delete { .. } => "delete",
            Command::Select { .. } => "select",
            Command::Move { .. } => "move",
            Command::Rotate { .. } => "rotate",
            Command::Scale { .. } => "scale",
            Command::Snap { .. } => "snap",
            Command::Group { .. } => "group",
            Command::Ungroup { .. } => "ungroup",
            Command::Boolean { .. } => "boolean",
            Command::Cut { .. } => "cut",
            Command::Hollow { .. } => "hollow",
            Command::Simplify { .. } => "simplify",
            Command::Emboss { .. } => "emboss",
            Command::Settle { .. } => "settle",
            Command::Lithophane { .. } => "lithophane",
            Command::SetColor { .. } => "set-color",
            Command::Rename { .. } => "rename",
            Command::SetVisible { .. } => "set-visible",
            Command::Undo => "undo",
            Command::Redo => "redo",
            Command::Save { .. } => "save",
            Command::Open { .. } => "open",
            Command::Export { .. } => "export",
        }
    }
}

#[derive(Clone, Debug)]
pub enum SnapMode {
    Grid,
    Vertex,
    Centre,
}

#[derive(Clone, Debug)]
pub enum SelectSpec {
    List(Vec<String>),
    All,
    Last,
    Clear,
}

pub fn vector(a: [f64; 3]) -> Vec3 {
    Vec3::new(a[0], a[1], a[2])
}
