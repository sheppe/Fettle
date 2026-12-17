// SPDX-License-Identifier: MIT
//! Scans the human `fettle repair` report and JSON across the full local
//! corpus: no zero-count `Fixed:` clauses, D9 arithmetic holds, Result copy
//! matches the artifact verdict, and the 39160 / flipped_face_001 spotlights.
//! Skips cleanly when the corpus has not been generated (plain `cargo test`
//! without `scripts/gen-defects.sh`).

use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn bin_path() -> PathBuf {
    if let Ok(p) = std::env::var("FETTLE_SCAN_BIN") {
        return PathBuf::from(p);
    }
    let rel = root().join("target/release/fettle");
    if rel.exists() {
        rel
    } else {
        PathBuf::from(env!("CARGO_BIN_EXE_fettle"))
    }
}

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn zero_token_in_fixed(line: &str) -> bool {
    if !line.trim_start().starts_with("Fixed:") {
        return false;
    }
    for tok in line.split_whitespace() {
        let trimmed = tok.trim_matches(|c: char| !c.is_ascii_alphanumeric());
        if trimmed == "0" {
            return true;
        }
    }
    false
}

fn outcome_counts(issues: &[serde_json::Value]) -> (usize, usize, usize, usize, usize) {
    let mut fixed = 0;
    let mut partial = 0;
    let mut unfixed = 0;
    let mut flagged = 0;
    let mut unchanged = 0;
    for i in issues {
        match i["outcome"].as_str().unwrap_or("") {
            "fixed" => fixed += 1,
            "partial" => partial += 1,
            "unfixed" => unfixed += 1,
            "flagged" => flagged += 1,
            "unchanged" => unchanged += 1,
            other => panic!("unexpected outcome {other}"),
        }
    }
    (fixed, partial, unfixed, flagged, unchanged)
}

#[test]
fn corpus_reports_have_no_zero_fixed_clauses_and_honest_counts() {
    let root = root();
    let gen_manifest = root.join("corpus/generated/manifest.json");
    if !gen_manifest.exists() {
        eprintln!("skipping corpus scan: run scripts/gen-defects.sh to generate the corpus");
        return;
    }
    // Generated cases + controls
    let gm: serde_json::Value = serde_json::from_slice(&fs::read(&gen_manifest).unwrap()).unwrap();
    let mut files: Vec<PathBuf> = Vec::new();
    for c in gm["cases"].as_array().unwrap() {
        files.push(
            root.join("corpus/generated")
                .join(c["path"].as_str().unwrap()),
        );
    }
    let real_manifest = root.join("corpus/real/manifest.json");
    let real_present = real_manifest.exists();
    if real_present {
        let rm: serde_json::Value =
            serde_json::from_slice(&fs::read(&real_manifest).unwrap()).unwrap();
        for m in rm["models"].as_array().unwrap() {
            files.push(root.join("corpus").join(m["path"].as_str().unwrap()));
        }
    }
    let expected = if real_present { 540 } else { 340 };
    assert_eq!(files.len(), expected, "unexpected corpus size");

    let tmp = std::env::temp_dir().join(format!("fettle-scan-{}", std::process::id()));
    fs::create_dir_all(&tmp).unwrap();
    let json_path = tmp.join("r.json");
    let mut fixed_lines = 0usize;
    let mut spot_39160 = false;

    for (idx, path) in files.iter().enumerate() {
        assert!(path.exists(), "missing corpus file {}", path.display());
        let out = Command::new(bin_path())
            .args([
                "repair",
                path.to_str().unwrap(),
                "--json",
                json_path.to_str().unwrap(),
            ])
            .output()
            .unwrap();
        assert_ne!(
            out.status.code(),
            Some(2),
            "CLI error on {}",
            path.display()
        );
        let stdout = String::from_utf8_lossy(&out.stdout);
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            !stdout.contains("io error:") && !stderr.contains("os error"),
            "raw IO text leaked on {}: {stderr}",
            path.display()
        );
        for line in stdout.lines() {
            if line.trim_start().starts_with("Fixed:") {
                fixed_lines += 1;
                assert!(
                    !zero_token_in_fixed(line),
                    "zero-count Fixed clause in {}: {line}",
                    path.display()
                );
            }
        }
        // No failure/success contradiction in Result line
        let result_lines: Vec<&str> = stdout
            .lines()
            .filter(|l| l.starts_with("Result:"))
            .collect();
        assert_eq!(
            result_lines.len(),
            1,
            "one Result line on {}",
            path.display()
        );
        let result_line = result_lines[0];

        let d: serde_json::Value = serde_json::from_slice(&fs::read(&json_path).unwrap()).unwrap();
        let issues = d["issues"].as_array().unwrap();
        let (fixed, partial, unfixed, flagged, unchanged) = outcome_counts(issues);
        let res = &d["result"];
        assert_eq!(
            res["issues_found"].as_u64().unwrap() as usize,
            fixed + partial + unfixed + flagged,
            "issues_found arithmetic on {}",
            path.display()
        );
        assert_eq!(res["issues_fixed"].as_u64().unwrap() as usize, fixed);
        assert_eq!(
            res["issues_remaining"].as_u64().unwrap() as usize,
            partial + unfixed
        );
        assert_eq!(res["warnings"].as_u64().unwrap() as usize, unchanged);
        let strict = res["watertight"].as_bool().unwrap();
        let remaining = partial + unfixed;
        let status = res["status"].as_str().unwrap();
        if remaining > 0 {
            assert!(matches!(status, "partially_repaired" | "could_not_repair"));
            assert_eq!(
                out.status.code(),
                Some(1),
                "remaining issues must exit 1 on {}",
                path.display()
            );
            assert!(
                !result_line.contains("Result: Repaired"),
                "false Repaired on {}",
                path.display()
            );
            if strict {
                assert!(
                    result_line.contains("Mesh is watertight but not cleanly printable."),
                    "watertight residual copy on {}: {result_line}",
                    path.display()
                );
                assert!(
                    !result_line.contains("NOT watertight"),
                    "false NOT watertight on {}: {result_line}",
                    path.display()
                );
            } else {
                assert!(
                    result_line.contains("Mesh is NOT watertight."),
                    "non-watertight copy on {}: {result_line}",
                    path.display()
                );
            }
        }
        if status == "checked" {
            assert_eq!(fixed + partial + unfixed + flagged, 0);
            assert!(unchanged >= 1);
            assert!(
                result_line.starts_with("Result: Checked — ")
                    && result_line.contains(", 0 issues to fix. Mesh is watertight."),
                "checked Result copy on {}: {result_line}",
                path.display()
            );
        }
        if status == "clean" {
            assert_eq!(remaining, 0);
            assert!(result_line.starts_with("Result: Already clean — 0 issues found."));
        }
        if status == "flagged" {
            assert_eq!(remaining, 0);
            assert!(strict);
        }
        let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
        if name == "39160.stl" {
            spot_39160 = true;
            assert_eq!(status, "partially_repaired");
            assert!(strict);
            assert_eq!(res["issues_remaining"], 1);
            assert_eq!(res["issues_found"], 4);
            assert_eq!(res["issues_fixed"], 3);
            assert_eq!(d["post"]["self_intersections"], 1);
            assert_eq!(d["post"]["self_intersections_checked"], true);
            assert!(
                result_line.contains("4 found, 3 fixed, 1 remaining (self-intersection). Mesh is watertight but not cleanly printable."),
                "39160 Result copy: {result_line}"
            );
        }
        if name == "flipped_face_001.stl" {
            assert!(
                stdout.contains("Found 1 flipped face (warning)")
                    && stdout.contains("Fixed: reoriented 1 face.")
                    && stdout.contains("Result: Repaired — 1 found, 1 fixed, 0 remaining."),
                "flipped_face_001 copy: {stdout}"
            );
        }
        if idx % 100 == 0 {
            eprintln!("[corpus_scan] {}/{}", idx, files.len());
        }
    }
    let _ = fs::remove_file(&json_path);
    let _ = fs::remove_dir(&tmp);
    if real_present {
        assert!(spot_39160, "real/39160.stl was not in the scan set");
    }
    eprintln!(
        "[corpus_scan] scanned {} files, {} Fixed lines, 0 zero-count clauses",
        expected, fixed_lines
    );
}
