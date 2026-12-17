// SPDX-License-Identifier: MIT
//! Build checks for Fettle: `cargo xtask layers`.
//!
//! Enforces the layering rule from PLAN.md: the core crates stay UI-agnostic.
//! No crate other than a UI shell (a crate named `*-app`, `*-ui`, `*-shell`,
//! `*-desktop` or `app`) may depend — directly or transitively — on a UI
//! toolkit (`egui`, `eframe`, `wgpu`, `winit`, ...) or on a UI shell crate.

use serde_json::Value;
use std::collections::{HashMap, HashSet, VecDeque};
use std::process::Command;

const FORBIDDEN_UI_CRATES: &[&str] = &[
    "egui",
    "eframe",
    "egui-wgpu",
    "egui_wgpu",
    "egui_extras",
    "egui_glow",
    "epaint",
    "wgpu",
    "wgpu-core",
    "wgpu-hal",
    "winit",
];

fn is_ui_shell_name(name: &str) -> bool {
    name == "app"
        || name.ends_with("-app")
        || name.ends_with("-ui")
        || name.ends_with("-shell")
        || name.ends_with("-desktop")
}

fn is_ui_shell(pkg: &Value) -> bool {
    let name = pkg.get("name").and_then(|v| v.as_str()).unwrap_or("");
    if is_ui_shell_name(name) {
        return true;
    }
    pkg.pointer("/metadata/fettle/role")
        .and_then(|v| v.as_str())
        .is_some_and(|r| r == "ui-shell")
}

/// Pure check over `cargo metadata` JSON. Returns (checked core crates,
/// violations).
fn check_layers(meta: &Value) -> Result<(Vec<String>, Vec<String>), String> {
    let packages = meta
        .get("packages")
        .and_then(|v| v.as_array())
        .ok_or("metadata has no packages")?;
    let members: HashSet<String> = meta
        .get("workspace_members")
        .and_then(|v| v.as_array())
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(|s| s.to_string()))
                .collect()
        })
        .ok_or("metadata has no workspace_members")?;
    let nodes = meta
        .pointer("/resolve/nodes")
        .and_then(|v| v.as_array())
        .ok_or("metadata has no resolve.nodes (run without --no-deps)")?;

    let mut id_to_name: HashMap<String, String> = HashMap::new();
    let mut id_to_shell: HashMap<String, bool> = HashMap::new();
    for p in packages {
        let id = p
            .get("id")
            .and_then(|v| v.as_str())
            .ok_or("package without id")?
            .to_string();
        let name = p
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("?")
            .to_string();
        id_to_name.insert(id.clone(), name);
        id_to_shell.insert(id.clone(), is_ui_shell(p));
    }

    let mut adj: HashMap<String, Vec<String>> = HashMap::new();
    for n in nodes {
        let id = n
            .get("id")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let deps: Vec<String> = n
            .get("deps")
            .and_then(|v| v.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|d| d.get("pkg").and_then(|v| v.as_str()).map(|s| s.to_string()))
                    .collect()
            })
            .unwrap_or_default();
        adj.insert(id, deps);
    }

    let mut checked = Vec::new();
    let mut violations = Vec::new();

    for id in &members {
        if id_to_shell.get(id).copied().unwrap_or(false) {
            continue;
        }
        let name = id_to_name.get(id).cloned().unwrap_or_else(|| id.clone());
        checked.push(name.clone());
        // BFS transitive dependencies.
        let mut seen: HashSet<String> = HashSet::new();
        let mut queue: VecDeque<String> = VecDeque::new();
        if let Some(deps) = adj.get(id) {
            for d in deps {
                queue.push_back(d.clone());
            }
        }
        while let Some(dep) = queue.pop_front() {
            if !seen.insert(dep.clone()) {
                continue;
            }
            let dep_name = id_to_name.get(&dep).cloned().unwrap_or_else(|| dep.clone());
            let is_ws_shell =
                members.contains(&dep) && id_to_shell.get(&dep).copied().unwrap_or(false);
            if is_ws_shell {
                violations.push(format!(
                    "crate `{name}` (core) depends on UI shell crate `{dep_name}`"
                ));
            }
            if FORBIDDEN_UI_CRATES.contains(&dep_name.as_str()) {
                violations.push(format!(
                    "crate `{name}` (core) depends on UI crate `{dep_name}`"
                ));
            }
            if let Some(next) = adj.get(&dep) {
                for d in next {
                    if !seen.contains(d) {
                        queue.push_back(d.clone());
                    }
                }
            }
        }
    }
    checked.sort();
    violations.sort();
    violations.dedup();
    Ok((checked, violations))
}

fn main() {
    let output = Command::new("cargo")
        .args(["metadata", "--format-version", "1"])
        .output()
        .expect("failed to run cargo metadata");
    if !output.status.success() {
        eprintln!(
            "xtask layers: cargo metadata failed:\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
        std::process::exit(2);
    }
    let meta: Value = serde_json::from_slice(&output.stdout).expect("invalid metadata JSON");
    match check_layers(&meta) {
        Ok((checked, violations)) => {
            if violations.is_empty() {
                println!(
                    "xtask layers: OK — {} core crate(s) checked, no UI dependencies ({}).",
                    checked.len(),
                    checked.join(", ")
                );
                println!(
                    "  rule: core crates must not depend on egui/eframe/wgpu/winit or UI shell crates"
                );
            } else {
                eprintln!("xtask layers: FAIL — layering violations:");
                for v in &violations {
                    eprintln!("  - {v}");
                }
                std::process::exit(1);
            }
        }
        Err(e) => {
            eprintln!("xtask layers: error: {e}");
            std::process::exit(2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn detects_egui_dependency_in_core_crate() {
        let meta = json!({
            "packages": [
                {"id": "core", "name": "fettle-geom", "metadata": {}},
                {"id": "egui", "name": "egui", "metadata": {}}
            ],
            "workspace_members": ["core"],
            "resolve": {"nodes": [
                {"id": "core", "deps": [{"pkg": "egui"}]},
                {"id": "egui", "deps": []}
            ]}
        });
        let (_, v) = check_layers(&meta).unwrap();
        assert_eq!(v.len(), 1);
        assert!(v[0].contains("fettle-geom"));
    }

    #[test]
    fn allows_ui_shell_dependency_but_blocks_core_depending_on_shell() {
        let meta = json!({
            "packages": [
                {"id": "core", "name": "fettle-geom", "metadata": {}},
                {"id": "app", "name": "fettle-app", "metadata": {}},
                {"id": "egui", "name": "egui", "metadata": {}}
            ],
            "workspace_members": ["core", "app"],
            "resolve": {"nodes": [
                {"id": "core", "deps": []},
                {"id": "app", "deps": [{"pkg": "core"}, {"pkg": "egui"}]},
                {"id": "egui", "deps": []}
            ]}
        });
        let (checked, v) = check_layers(&meta).unwrap();
        assert_eq!(checked, vec!["fettle-geom".to_string()]);
        assert!(v.is_empty(), "{v:?}");
    }

    #[test]
    fn clean_workspace_passes() {
        let meta = json!({
            "packages": [{"id": "p", "name": "fettle-repair", "metadata": {}}],
            "workspace_members": ["p"],
            "resolve": {"nodes": [{"id": "p", "deps": []}]}
        });
        let (checked, v) = check_layers(&meta).unwrap();
        assert_eq!(checked.len(), 1);
        assert!(v.is_empty());
    }
}
