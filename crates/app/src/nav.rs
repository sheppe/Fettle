// SPDX-License-Identifier: MIT
//! Navigation presets and pure gesture resolution (Workstream A / D1–D2).

use eframe::egui::{Modifiers, PointerButton};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NavPreset {
    #[default]
    Fusion360,
    Blender,
    SolidWorks,
}

impl NavPreset {
    pub const ALL: [NavPreset; 3] = [
        NavPreset::Fusion360,
        NavPreset::Blender,
        NavPreset::SolidWorks,
    ];

    /// Stable id used in `settings.json` and serialization: `fusion|blender|solidworks`.
    pub fn id(&self) -> &'static str {
        match self {
            NavPreset::Fusion360 => "fusion",
            NavPreset::Blender => "blender",
            NavPreset::SolidWorks => "solidworks",
        }
    }

    /// User-facing menu/combo label.
    pub fn label(&self) -> &'static str {
        match self {
            NavPreset::Fusion360 => "Fusion 360",
            NavPreset::Blender => "Blender",
            NavPreset::SolidWorks => "SolidWorks",
        }
    }

    /// Unknown/missing ids fall back to the default preset (Fusion 360).
    pub fn from_id(s: &str) -> NavPreset {
        match s.trim().to_ascii_lowercase().as_str() {
            "blender" => NavPreset::Blender,
            "solidworks" => NavPreset::SolidWorks,
            _ => NavPreset::Fusion360,
        }
    }

    /// Exact viewport hover hint for the active preset.
    pub fn hint(&self) -> &'static str {
        match self {
            NavPreset::Fusion360 => {
                "Navigate: RMB orbit · MMB/wheel zoom · Shift+drag pan · F6 fit."
            }
            NavPreset::Blender => {
                "Navigate: MMB orbit · Shift+MMB pan · Ctrl+MMB zoom · wheel zoom · F6 fit."
            }
            NavPreset::SolidWorks => {
                "Navigate: MMB orbit · Ctrl+MMB pan · Shift+MMB zoom · wheel zoom · F6 fit."
            }
        }
    }

    /// Dialog hint sentence under the `Navigation preset` combo.
    pub fn describe(&self) -> &'static str {
        match self {
            NavPreset::Fusion360 => {
                "Orbit: right-drag · Pan: Shift + right-drag or Shift + middle-drag · Zoom: wheel or middle-drag · Select: left-click, drag = box select · Fit: F6, F, or double-click middle."
            }
            NavPreset::Blender => {
                "Orbit: middle-drag · Pan: Shift + middle-drag · Zoom: Ctrl + middle-drag or wheel · Select: left-click, drag = box select · Fit: F6, F, or double-click middle."
            }
            NavPreset::SolidWorks => {
                "Orbit: middle-drag · Pan: Ctrl + middle-drag · Zoom: Shift + middle-drag or wheel · Select: left-click, drag = box select · Fit: F6, F, or double-click middle."
            }
        }
    }
}

impl Serialize for NavPreset {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.id())
    }
}

impl<'de> Deserialize<'de> for NavPreset {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        Ok(NavPreset::from_id(&s))
    }
}

/// Camera/gesture action resolved from a preset + pointer chord.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NavAction {
    Orbit,
    Pan,
    ZoomDrag,
    SetPivot,
    Fit,
    None,
}

/// Pure gesture resolver. `dragged` distinguishes a drag from a click/release.
/// LMB is always `None` in every preset (selection / gizmo / box select own it).
pub fn resolve_nav(
    preset: NavPreset,
    button: PointerButton,
    mods: Modifiers,
    dragged: bool,
) -> NavAction {
    if button == PointerButton::Primary {
        return NavAction::None;
    }
    if !dragged {
        // Shift + MMB click without drag sets the orbit pivot in every preset.
        if button == PointerButton::Middle && mods.shift {
            return NavAction::SetPivot;
        }
        return NavAction::None;
    }
    let shift = mods.shift;
    let ctrl = mods.ctrl || mods.command;
    match preset {
        NavPreset::Fusion360 => match button {
            PointerButton::Secondary => {
                if shift {
                    NavAction::Pan
                } else {
                    NavAction::Orbit
                }
            }
            PointerButton::Middle => {
                if shift {
                    NavAction::Pan
                } else {
                    NavAction::ZoomDrag
                }
            }
            PointerButton::Primary => NavAction::None,
            _ => NavAction::None,
        },
        NavPreset::Blender => match button {
            PointerButton::Middle => {
                if shift {
                    NavAction::Pan
                } else if ctrl {
                    NavAction::ZoomDrag
                } else {
                    NavAction::Orbit
                }
            }
            _ => NavAction::None,
        },
        NavPreset::SolidWorks => match button {
            PointerButton::Middle => {
                if ctrl {
                    NavAction::Pan
                } else if shift {
                    NavAction::ZoomDrag
                } else {
                    NavAction::Orbit
                }
            }
            _ => NavAction::None,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(shift: bool, ctrl: bool) -> Modifiers {
        Modifiers {
            shift,
            ctrl,
            ..Default::default()
        }
    }

    #[test]
    fn nav_resolve_matrix() {
        use NavAction::*;
        use PointerButton::{Middle, Primary, Secondary};
        let plain = m(false, false);
        let shift = m(true, false);
        let ctrl = m(false, true);

        // Fusion 360 (user scheme, default)
        assert_eq!(
            resolve_nav(NavPreset::Fusion360, Primary, plain, true),
            None
        );
        assert_eq!(
            resolve_nav(NavPreset::Fusion360, Primary, shift, true),
            None
        );
        assert_eq!(
            resolve_nav(NavPreset::Fusion360, Secondary, plain, true),
            Orbit
        );
        assert_eq!(
            resolve_nav(NavPreset::Fusion360, Secondary, shift, true),
            Pan
        );
        assert_eq!(
            resolve_nav(NavPreset::Fusion360, Middle, plain, true),
            ZoomDrag
        );
        assert_eq!(resolve_nav(NavPreset::Fusion360, Middle, shift, true), Pan);
        assert_eq!(
            resolve_nav(NavPreset::Fusion360, Middle, shift, false),
            SetPivot
        );
        assert_eq!(
            resolve_nav(NavPreset::Fusion360, Secondary, plain, false),
            None
        );
        assert_eq!(
            resolve_nav(NavPreset::Fusion360, Secondary, shift, false),
            None
        );

        // Blender
        assert_eq!(resolve_nav(NavPreset::Blender, Primary, plain, true), None);
        assert_eq!(resolve_nav(NavPreset::Blender, Middle, plain, true), Orbit);
        assert_eq!(resolve_nav(NavPreset::Blender, Middle, shift, true), Pan);
        assert_eq!(
            resolve_nav(NavPreset::Blender, Middle, ctrl, true),
            ZoomDrag
        );
        assert_eq!(
            resolve_nav(NavPreset::Blender, Secondary, plain, true),
            None
        );
        assert_eq!(resolve_nav(NavPreset::Blender, Middle, ctrl, false), None);

        // SolidWorks
        assert_eq!(
            resolve_nav(NavPreset::SolidWorks, Primary, plain, true),
            None
        );
        assert_eq!(
            resolve_nav(NavPreset::SolidWorks, Middle, plain, true),
            Orbit
        );
        assert_eq!(resolve_nav(NavPreset::SolidWorks, Middle, ctrl, true), Pan);
        assert_eq!(
            resolve_nav(NavPreset::SolidWorks, Middle, shift, true),
            ZoomDrag
        );
        assert_eq!(
            resolve_nav(NavPreset::SolidWorks, Secondary, plain, true),
            None
        );

        // Shift+MMB click pivot in every preset; LMB never reacts to modifiers.
        for p in NavPreset::ALL {
            assert_eq!(resolve_nav(p, Middle, shift, false), SetPivot);
            assert_eq!(resolve_nav(p, Primary, shift, true), None);
            assert_eq!(resolve_nav(p, Primary, ctrl, true), None);
        }
    }

    #[test]
    fn nav_preset_serde_round_trip_and_defaults() {
        for p in NavPreset::ALL {
            let s = serde_json::to_string(&p).unwrap();
            assert_eq!(s, format!("\"{}\"", p.id()));
            let back: NavPreset = serde_json::from_str(&s).unwrap();
            assert_eq!(back, p);
        }
        assert_eq!(NavPreset::default(), NavPreset::Fusion360);
        assert_eq!(NavPreset::from_id("fusion"), NavPreset::Fusion360);
        assert_eq!(NavPreset::from_id("blender"), NavPreset::Blender);
        assert_eq!(NavPreset::from_id("solidworks"), NavPreset::SolidWorks);
        assert_eq!(NavPreset::from_id("unknown-vendor"), NavPreset::Fusion360);
        let unknown: NavPreset = serde_json::from_str("\"tinkercad\"").unwrap();
        assert_eq!(unknown, NavPreset::Fusion360);
        // labels / copy non-empty and distinct
        assert_eq!(NavPreset::Fusion360.label(), "Fusion 360");
        assert_eq!(NavPreset::Blender.label(), "Blender");
        assert_eq!(NavPreset::SolidWorks.label(), "SolidWorks");
        assert!(NavPreset::Fusion360.hint().contains("RMB orbit"));
        assert!(NavPreset::Fusion360.describe().contains("right-drag"));
        assert!(NavPreset::SolidWorks.hint().contains("Shift+MMB zoom"));
    }
}
