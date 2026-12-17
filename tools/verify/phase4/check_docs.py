#!/usr/bin/env python3
"""Independent Phase 4 docs/community checker (P4-C + P4-D docs parts).
Checks relative markdown links, `make <target>` references, referenced files,
TODO/TBD/FIXME, community files, bug issue form fields, CHANGELOG sections,
README hero image, BETA_PLAN/RELEASE_CHECKLIST/release notes content.
Exit 0 pass / 1 fail. Optional --json <path>.
"""
from __future__ import annotations
import argparse, json, re, sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[2]
DOCS = ["README.md", "docs/user-guide.md", "docs/development.md",
        "CHANGELOG.md", "docs/releases/v1.0.0.md"]


def load_yaml(path):
    try:
        import yaml
        return yaml.safe_load(path.read_text())
    except ImportError:
        return None
    except Exception as e:
        raise ValueError(str(e))


def make_targets():
    t = set()
    p = REPO / "Makefile"
    if not p.is_file():
        return t
    for line in p.read_text().splitlines():
        m = re.match(r"^([A-Za-z0-9_.-]+)\s*:(?!=)", line)
        if m and not line.startswith("."):
            t.add(m.group(1))
        # .PHONY: a b c
        if line.startswith(".PHONY:"):
            t.update(line.split(":", 1)[1].split())
    return t


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--json")
    args = ap.parse_args()
    checks = []
    def chk(name, ok, detail=None):
        checks.append({"name": name, "ok": bool(ok), "detail": detail})
        print(("PASS" if ok else "FAIL"), name, "" if ok else json.dumps(detail, default=str)[:600])

    texts = {}
    missing_docs = []
    for rel in DOCS:
        p = REPO / rel
        if p.is_file():
            texts[rel] = p.read_text(errors="replace")
        else:
            missing_docs.append(rel)
    chk("required_docs_exist", not missing_docs, {"missing": missing_docs})

    # --- relative markdown links
    broken_links = []
    link_total = 0
    for rel, txt in texts.items():
        base = (REPO / rel).parent
        for m in re.finditer(r"!?\[[^\]]*\]\(([^)]+)\)", txt):
            raw = m.group(1).strip()
            target = raw.split()[0].strip("<>")
            if not target or target.startswith("#"):
                continue
            if re.match(r"^[a-zA-Z][a-zA-Z0-9+.-]*:", target):
                continue  # http/mailto/other scheme
            if target.startswith("/"):
                continue
            link_total += 1
            path_part = target.split("#", 1)[0].split("?", 1)[0]
            if not path_part:
                continue
            cand = (base / path_part).resolve()
            try:
                cand.relative_to(REPO.resolve())
                inside = True
            except Exception:
                inside = False
            if not inside or not cand.exists():
                broken_links.append({"doc": rel, "link": raw})
    chk("relative_markdown_links_resolve", not broken_links,
        {"links_checked": link_total, "broken": broken_links[:40], "broken_count": len(broken_links)})

    # --- make targets referenced in docs
    targets = make_targets()
    referenced = set()
    stop = {"it", "sure", "invalid", "sense", "the", "a", "an", "this", "that", "them",
            "your", "no", "not", "yes", "one", "both", "use", "with", "from", "into",
            "all", "any", "more", "most", "fewer", "less", "up", "out", "for"}
    for rel in ("README.md", "docs/user-guide.md", "docs/development.md"):
        txt = texts.get(rel, "")
        for m in re.finditer(r"\bmake\s+([A-Za-z0-9_.-]+)", txt):
            t = m.group(1)
            if t.startswith("-") or t in stop:
                continue
            referenced.add(t)
    missing_targets = sorted(t for t in referenced if t not in targets)
    chk("make_targets_in_docs_exist", not missing_targets,
        {"referenced": sorted(referenced), "missing": missing_targets,
         "makefile_targets": len(targets)})

    # --- referenced files exist (docs/, tools/, scripts/, assets/, packaging/)
    ref_missing = []
    ref_seen = set()
    path_re = re.compile(r"(?:^|[\s`'\"(])((?:docs|tools|scripts|assets|packaging|corpus)/[A-Za-z0-9_./-]+)")
    for rel, txt in texts.items():
        for m in path_re.finditer(txt):
            raw_tok = m.group(1)
            tok = raw_tok.rstrip(".,);:`'\"")
            tail = txt[m.end():m.end() + 2]
            if tok in ref_seen or "..." in tok or "*" in tok or "<" in tok or ">" in tok:
                continue
            # glob/brace references like docs/benchmarks/phase0-run2.* or {json,md}
            if raw_tok.endswith((".", "-", "/")) or tail.startswith(("*", "{")):
                continue
            ref_seen.add(tok)
            p = REPO / tok
            if not p.exists():
                # prose like "packaging/release-check targets" (no extension, not a path)
                last = tok.rstrip("/").rsplit("/", 1)[-1]
                if "." not in last:
                    continue
                ref_missing.append({"doc": rel, "ref": tok})
    # explicit required references
    for must in ("tools/verify/phase3-fix1/boxcyl.fettle",):
        if not (REPO / must).is_file():
            ref_missing.append({"doc": "(required)", "ref": must})
    chk("referenced_files_exist", not ref_missing,
        {"refs_checked": len(ref_seen), "missing": ref_missing[:40]})

    # --- TODO/TBD/FIXME
    todo_hits = []
    for rel, txt in texts.items():
        for i, line in enumerate(txt.splitlines(), 1):
            if re.search(r"\b(TODO|TBD|FIXME)\b", line):
                todo_hits.append({"doc": rel, "line": i, "text": line.strip()[:120]})
    chk("no_TODO_TBD_FIXME_in_docs", not todo_hits,
        {"hits": todo_hits[:30], "count": len(todo_hits)})

    # --- community files
    for rel in ("CONTRIBUTING.md", "CODE_OF_CONDUCT.md", "SECURITY.md",
                ".github/PULL_REQUEST_TEMPLATE.md"):
        chk(f"community_file_exists:{rel}", (REPO / rel).is_file())
    coc = (REPO / "CODE_OF_CONDUCT.md").read_text(errors="replace") if (REPO / "CODE_OF_CONDUCT.md").is_file() else ""
    chk("code_of_conduct_mentions_Contributor_Covenant", "Contributor Covenant" in coc, None)
    for rel in (".github/ISSUE_TEMPLATE/bug_report.yml",
                ".github/ISSUE_TEMPLATE/feature_request.yml",
                ".github/ISSUE_TEMPLATE/config.yml"):
        chk(f"issue_template_exists:{rel}", (REPO / rel).is_file())
    bug = REPO / ".github/ISSUE_TEMPLATE/bug_report.yml"
    if bug.is_file():
        btxt = bug.read_text(errors="replace")
        try:
            by = load_yaml(bug)
            chk("bug_report_yaml_parses", by is not None, None)
        except Exception as e:
            by = None
            chk("bug_report_yaml_parses", False, str(e))
        # crash yes/no: look for crash question and yes/no options in same textual block
        lines = btxt.splitlines()
        crash_idx = None
        crash_ok = False
        repair_ok = False
        for i, ln in enumerate(lines):
            if "crash" in ln.lower():
                crash_idx = i
                block = "\n".join(lines[i:i + 25]).lower()
                if ("yes" in block and "no" in block) or ("true" in block and "false" in block):
                    crash_ok = True
            if "repair" in ln.lower() and ("outcome" in ln.lower() or "result" in ln.lower()
                                           or "succeeded" in ln.lower() or "failed" in ln.lower()):
                pass
        # broader repair outcome detection anywhere in file
        low = btxt.lower()
        repair_ok = ("repair" in low and any(k in low for k in
                     ("outcome", "result", "succeeded", "failed", "repaired", "already clean", "could not repair")))
        chk("bug_report_has_crash_yes_no_field", crash_ok,
            {"note": "needs crash question with yes/no options"})
        chk("bug_report_has_repair_outcome_field", repair_ok, None)
    cfg = REPO / ".github/ISSUE_TEMPLATE/config.yml"
    if cfg.is_file():
        try:
            load_yaml(cfg); chk("issue_config_yaml_parses", True)
        except Exception as e:
            chk("issue_config_yaml_parses", False, str(e))

    # --- CHANGELOG sections
    cl = texts.get("CHANGELOG.md", "")
    chk("changelog_has_unreleased", "[Unreleased]" in cl, None)
    chk("changelog_has_0_1_0", "[0.1.0]" in cl, None)

    # --- README hero image
    readme = texts.get("README.md", "")
    imgs = re.findall(r"!\[[^\]]*\]\(([^)]+)\)", readme)
    hero = None
    if imgs:
        raw = imgs[0].strip().split()[0].strip("<>")
        if not re.match(r"^[a-z]+:", raw):
            p = (REPO / "README.md").parent / raw.split("#", 1)[0]
            if p.is_file() and p.stat().st_size > 0:
                hero = {"path": raw, "bytes": p.stat().st_size}
    chk("readme_hero_image_exists_nonempty", hero is not None,
        {"first_image": imgs[0] if imgs else None, "hero": hero})

    # --- beta/release kit docs
    for rel in ("docs/phase4/BETA_PLAN.md", "docs/RELEASE_CHECKLIST.md",
                "docs/releases/v1.0.0.md"):
        chk(f"doc_exists:{rel}", (REPO / rel).is_file())
    beta = (REPO / "docs/phase4/BETA_PLAN.md").read_text(errors="replace") \
        if (REPO / "docs/phase4/BETA_PLAN.md").is_file() else ""
    bl = beta.lower()
    chk("beta_plan_states_95pct_crash_free", "95%" in beta and "crash-free" in bl.replace(" ", "-") or ("95%" in beta and "crash free" in bl), None)
    chk("beta_plan_states_85pct_repair_success", "85%" in beta and "repair success" in bl, None)
    chk("beta_plan_states_P0_data_loss", "p0" in bl and ("data-loss" in bl or "data loss" in bl), None)
    chk("beta_plan_states_no_telemetry", "no telemetry" in bl, None)

    passed = all(c["ok"] for c in checks)
    out = {"schema": "fettle.verify.phase4_docs/1", "passed": passed,
           "checks": checks}
    if args.json:
        p = Path(args.json); p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(json.dumps(out, indent=2, default=str) + "\n")
    print(f"DOCS CHECK: {'PASS' if passed else 'FAIL'} — {sum(1 for c in checks if c['ok'])}/{len(checks)} checks")
    return 0 if passed else 1


if __name__ == "__main__":
    sys.exit(main())
