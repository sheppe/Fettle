#!/usr/bin/env python3
# SPDX-License-Identifier: MIT
"""Summarize fettle-bench `all` output for GitHub Actions (CI-BENCH-1).

Usage:
    bench-ci-summary.py <bench-log> <exit-code>
    bench-ci-summary.py --selftest

Reads the bench log (stdout/stderr combined is fine), strictly extracts the
VERDICT, GATE CRITERIA lines, and G2 perf medians, writes a concise markdown
summary to $GITHUB_STEP_SUMMARY when set, and emits GitHub workflow annotations:
  - pass: one ::notice:: carrying VERDICT + gate lines + G2 medians/thresholds
  - fail: one ::error:: with the verdict/context plus one ::error:: per FAIL line

The bench log is treated as untrusted text: only exact bench line shapes are
selected, whitespace/control characters are collapsed, backticks are removed
from summary markdown, and annotation data is escaped (%/CR/LF)."""
from __future__ import annotations

import os
import re
import sys
import tempfile
from dataclasses import dataclass

MAX_LOG_BYTES = 8 * 1024 * 1024
MAX_LINE_CHARS = 240

VERDICT_RE = re.compile(r"^VERDICT: (PASS|FAIL)$")
GATE_G2_RE = re.compile(
    r"G2 Perf p50 @ (1M|2M|5M) tris\s+(PASS|FAIL)\s+([0-9.]+) ms .* threshold <= ([0-9]+) ms"
)
G2_SUMMARY_RE = re.compile(
    r"G2 Perf\b.*~100k <=([0-9]+)s.*~1M <=([0-9]+)s.*~2M <=([0-9]+)s.*~5M <=([0-9]+)s"
)
PERF_ROW_RE = re.compile(
    r"^  (100k|1M|2M|5M)\s+(\d+)\s+[0-9.]+\s+\d+\s+([0-9.]+)\s+[0-9.]+\s+"
    r"[0-9.]+/[0-9.]+\s+(?:true|false)\s+(PASS|FAIL)\s*$"
)


@dataclass
class Parsed:
    verdict: str
    gate_lines: list[str]
    g2_buckets: list[str]


def clean_line(text: str) -> str:
    """Collapse control/whitespace and bound length for safe display."""
    chars = []
    for ch in text:
        if ch == "\t" or ch == " ":
            chars.append(" ")
        elif ch.isprintable():
            chars.append(ch)
        else:
            chars.append(" ")
    out = re.sub(r" +", " ", "".join(chars)).strip()
    if len(out) > MAX_LINE_CHARS:
        out = out[: MAX_LINE_CHARS - 3] + "..."
    return out


def escape_annotation(text: str) -> str:
    """Escape a GitHub workflow-command annotation message."""
    return (
        text.replace("%", "%25")
        .replace("\r", "%0D")
        .replace("\n", "%0A")
    )


def clean_markdown_inline(text: str) -> str:
    return clean_line(text).replace("`", "'")


def parse_log(raw: str) -> Parsed | None:
    lines = raw.splitlines()
    verdict = None
    for line in lines:
        m = VERDICT_RE.match(line.rstrip("\r"))
        if m:
            verdict = m.group(1)
            break
    if verdict is None:
        return None
    gate_lines: list[str] = []
    for i, line in enumerate(lines):
        if line.strip() != "GATE CRITERIA":
            continue
        for nxt in lines[i + 1 :]:
            if not nxt.startswith("  "):
                break
            cleaned = clean_line(nxt)
            if cleaned:
                gate_lines.append(cleaned)
            if len(gate_lines) >= 40:
                break
        break
    if not gate_lines:
        return None

    thresholds: dict[str, int] = {}
    for line in gate_lines:
        m = GATE_G2_RE.search(line)
        if m:
            thresholds[m.group(1)] = int(m.group(4))
    for line in lines:
        m = G2_SUMMARY_RE.search(line)
        if m:
            for label, sec in zip(("100k", "1M", "2M", "5M"), m.groups()):
                thresholds.setdefault(label, int(sec) * 1000)

    rows: dict[str, tuple[str, str]] = {}
    for line in lines:
        m = PERF_ROW_RE.match(line.rstrip("\r"))
        if m and m.group(1) in ("100k", "1M", "2M", "5M"):
            rows[m.group(1)] = (m.group(3), m.group(4))
    g2_buckets: list[str] = []
    for label in ("100k", "1M", "2M", "5M"):
        if label not in rows:
            continue
        median, gate = rows[label]
        thr = thresholds.get(label)
        if thr is None:
            g2_buckets.append(f"{label}: median {median} ms ({gate})")
        else:
            g2_buckets.append(
                f"{label}: median {median} ms / threshold <= {thr} ms ({gate})"
            )
    return Parsed(verdict=verdict, gate_lines=gate_lines, g2_buckets=g2_buckets)


def format_message(parsed: Parsed, exit_code: int) -> str:
    parts = [f"VERDICT: {parsed.verdict} (exit {exit_code})", "GATE CRITERIA"]
    parts.extend(parsed.gate_lines)
    if parsed.g2_buckets:
        parts.append("G2 buckets:")
        parts.extend(parsed.g2_buckets)
    return "\n".join(parts)


def annotations(parsed: Parsed, exit_code: int) -> list[str]:
    passed = parsed.verdict == "PASS" and exit_code == 0
    msg = format_message(parsed, exit_code)
    if passed:
        return [f"::notice title=fettle-bench::{escape_annotation(msg)}"]
    errors = [f"::error title=fettle-bench verdict::{escape_annotation(msg)}"]
    for line in parsed.gate_lines:
        if re.search(r"\bFAIL\b", line):
            errors.append(
                f"::error title=fettle-bench gate::{escape_annotation(line)}"
            )
    return errors


def write_step_summary(parsed: Parsed, exit_code: int) -> bool:
    path = os.environ.get("GITHUB_STEP_SUMMARY", "").strip()
    if not path:
        return True
    lines = [
        "### fettle-bench",
        "",
        f"**VERDICT: {parsed.verdict}** (exit {exit_code})",
        "",
        "**GATE CRITERIA**",
        "",
    ]
    for gate in parsed.gate_lines:
        lines.append(f"- `{clean_markdown_inline(gate)}`")
    if parsed.g2_buckets:
        lines.extend(["", "**G2 buckets**", ""])
        for bucket in parsed.g2_buckets:
            lines.append(f"- `{clean_markdown_inline(bucket)}`")
    lines.append("")
    try:
        with open(path, "a", encoding="utf-8") as fh:
            fh.write("\n".join(lines))
    except OSError as exc:
        print(f"bench-ci-summary: cannot write step summary: {exc}", file=sys.stderr)
        return False
    return True


def summarize_from_text(raw: str, exit_code: int) -> tuple[list[str], Parsed | None]:
    parsed = parse_log(raw)
    if parsed is None:
        return [], None
    return annotations(parsed, exit_code), parsed


def run_file(log_path: str, exit_code: int, *, emit_annotations: bool = True) -> int:
    try:
        with open(log_path, "rb") as fh:
            data = fh.read(MAX_LOG_BYTES + 1)
    except OSError as exc:
        print(f"bench-ci-summary: cannot read log: {exc}", file=sys.stderr)
        return 2
    if len(data) > MAX_LOG_BYTES:
        print("bench-ci-summary: log exceeds size limit", file=sys.stderr)
        return 2
    raw = data.decode("utf-8", errors="replace")
    ann, parsed = summarize_from_text(raw, exit_code)
    if parsed is None:
        print(
            "bench-ci-summary: missing or malformed VERDICT/GATE CRITERIA in bench log",
            file=sys.stderr,
        )
        return 2
    if emit_annotations:
        for line in ann:
            print(line)
    return 0 if write_step_summary(parsed, exit_code) else 2


def selftest() -> int:
    import contextlib
    import io

    checks = 0

    def check(condition: bool, name: str) -> None:
        nonlocal checks
        if not condition:
            raise AssertionError(name)
        checks += 1

    pass_raw = "\n".join(
        [
            "fettle-bench all — corpus corpus — 2026-12-31T00:00:00Z — commit test",
            "VERDICT: PASS",
            "GATE CRITERIA",
            "  G1 Repair watertight       PASS  310/310 (100.0%)   threshold >=90%  (generated defect cases only)",
            "     volume error <=1%       PASS  310/310 (100.0%)   ground-truth cases",
            "  G2 Perf p50 @ 1M tris     PASS  3354.3 ms (1002252 tris; 3 reps + 1 warm-up, end-to-end STL read+repair+write)  threshold <= 5000 ms",
            "  G2 Perf p50 @ 2M tris     PASS  6794.5 ms (1997568 tris; 3 reps + 1 warm-up, end-to-end STL read+repair+write)  threshold <= 10000 ms",
            "  G3 Booleans (30 pairs)     PASS  merge 30/30 (100.0%), subtract 30/30 (100.0%)  threshold >=80% each",
            "  G4 Honesty                 PASS  controls unchanged 30/30 (100.0%) (PASS)",
            "  P1-B End-to-end pipeline   PASS  310/310 (100.0%)  threshold >=90%",
            "",
            "  label        tris  warmup ms   reps     p50 ms     p95 ms      min/max ms       wt   gate",
            "  100k        99372      304.2      3      284.4      293.8     277.2/293.8     true   PASS",
            "  1M        1002252     3367.9      3     3354.3     3364.2   3287.7/3364.2     true   PASS",
            "  2M        1997568     6879.4      3     6794.5     6989.1   6743.8/6989.1     true   PASS",
            "  5M        4992300     7939.8      3     7589.4     7895.7   7401.0/7895.7     true   PASS",
            "  G2 Perf  ~100k <=5s (3 reps): PASS | ~1M <=5s: PASS | ~2M <=10s: PASS | ~5M <=30s: PASS  (3 reps each + 1 warm-up)",
        ]
    )

    # Selftest diagnostics must never become public workflow annotations: capture
    # anything the selftest path prints and verify no line is a raw command.
    captured = io.StringIO()
    with contextlib.redirect_stdout(captured):
        ann, parsed = summarize_from_text(pass_raw, 0)
        check(
            parsed is not None and bool(ann) and all(a.startswith("::notice ") for a in ann),
            "pass annotations are notices",
        )
        check(
            "VERDICT: PASS" in ann[0] and "G2 Perf p50 @ 1M tris" in ann[0],
            "pass notice carries verdict and G2",
        )
        check(
            "100k: median 284.4 ms / threshold <= 5000 ms (PASS)" in ann[0],
            "pass notice carries G2 buckets",
        )

        fail_raw = pass_raw.replace("VERDICT: PASS", "VERDICT: FAIL").replace(
            "  G2 Perf p50 @ 1M tris     PASS", "  G2 Perf p50 @ 1M tris     FAIL"
        ).replace(
            "  G2 Perf p50 @ 2M tris     PASS", "  G2 Perf p50 @ 2M tris     FAIL"
        )
        fail_raw = fail_raw.replace(
            "  P1-B End-to-end pipeline   PASS  310/310 (100.0%)  threshold >=90%",
            "  P1-B End-to-end pipeline   PASS  310/310 (100.0%)  threshold >=90%\n  G2 Perf p50 @ 3M tris     FAIL  1.0 ms  threshold <= 1 ms",
        )
        ann, parsed = summarize_from_text(fail_raw, 1)
        check(parsed is not None, "fail log parses")
        gate_errors = [a for a in ann if a.startswith("::error title=fettle-bench gate::")]
        check(len(gate_errors) == 3, "fail emits one gate error per FAIL line")
        check(all("FAIL" in a for a in gate_errors), "gate errors identify FAIL")
        check(
            any("VERDICT: FAIL (exit 1)" in a for a in ann),
            "fail emits verdict context error",
        )

        # Hostile control/percent text must not create a new workflow command.
        hostile = fail_raw.replace(
            "  G2 Perf p50 @ 3M tris     FAIL  1.0 ms  threshold <= 1 ms",
            "  G2 Perf p50 @ 3M tris     FAIL  1.0 ms %0A::error pwn",
        )
        ann, parsed = summarize_from_text(hostile, 1)
        check(parsed is not None, "hostile log parses")
        check(all("\n" not in line and "\r" not in line for line in ann), "no raw newlines")
        check(
            any("%250A::error pwn" in line for line in ann),
            "hostile workflow command is escaped",
        )
        # Missing/garbled logs are rejected, not summarized.
        ann, parsed = summarize_from_text("no verdict here\n", 1)
        check(parsed is None and not ann, "garbled log rejected")

        # Ensure selftest never writes a real step summary and run_file can
        # suppress annotation output for selftest-only invocations.
        saved = os.environ.pop("GITHUB_STEP_SUMMARY", None)
        try:
            with tempfile.TemporaryDirectory() as td:
                log = os.path.join(td, "pass.log")
                with open(log, "w", encoding="utf-8") as fh:
                    fh.write(pass_raw)
                os.environ["GITHUB_STEP_SUMMARY"] = os.path.join(td, "summary.md")
                rc = run_file(log, 0, emit_annotations=False)
                check(rc == 0, "selftest run_file exits 0")
                summary = open(
                    os.environ["GITHUB_STEP_SUMMARY"], encoding="utf-8"
                ).read()
                check(
                    "VERDICT: PASS" in summary and "G2 buckets" in summary,
                    "selftest run_file writes step summary",
                )
        finally:
            os.environ.pop("GITHUB_STEP_SUMMARY", None)
            if saved is not None:
                os.environ["GITHUB_STEP_SUMMARY"] = saved

    checks_after_body = checks
    final_line = f"bench-ci-summary selftest: PASS ({checks_after_body + 1} checks)"
    selftest_stdout = captured.getvalue() + final_line + "\n"
    bad_lines = [
        line
        for line in selftest_stdout.splitlines()
        if re.match(r"^\s*(::|%3[Aa]%3[Aa])", line)
    ]
    if bad_lines:
        preview = [line[:60].replace("::", "~:~") for line in bad_lines]
        raise AssertionError(f"selftest stdout contains workflow command lines: {preview}")
    checks += 1
    assert checks == checks_after_body + 1
    print(final_line)
    return 0


def main(argv: list[str]) -> int:
    if len(argv) == 2 and argv[1] == "--selftest":
        return selftest()
    if len(argv) != 3:
        print(
            "usage: bench-ci-summary.py <bench-log> <exit-code> | --selftest",
            file=sys.stderr,
        )
        return 2
    try:
        exit_code = int(argv[2])
    except ValueError:
        print("bench-ci-summary: exit code must be an integer", file=sys.stderr)
        return 2
    if not 0 <= exit_code <= 255:
        print("bench-ci-summary: exit code out of range", file=sys.stderr)
        return 2
    return run_file(argv[1], exit_code)


if __name__ == "__main__":
    sys.exit(main(sys.argv))
