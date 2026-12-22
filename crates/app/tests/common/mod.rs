// SPDX-License-Identifier: MIT
//! Shared kittest helpers for the shell-pass widget labels.
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use fettle_app::FettleApp;

/// Add a primitive by the label users see: the onboarding chip when the scene
/// is empty, otherwise the toolbar "+ Add ▾" palette (closed menus don't exist
/// in the accessibility tree).
pub fn add_primitive(h: &mut Harness<'static, FettleApp>, name: &str) {
    if h.state().scene().objects.is_empty() && h.state().scene().groups.is_empty() {
        h.get_by_label(name).click();
        h.run();
        return;
    }
    h.get_by_label("+ Add ▾").click();
    h.run();
    h.get_by_label(&format!("Add {name}")).click();
    h.run();
}
