#!/usr/bin/env python3
"""Phase 2 hostile `.fettle` verification against the documented container:
magic b'FETTLEP1' | u64 LE json_len | u64 LE payload_len | JSON | payload.
Generates corrupt variants from a real Fettle-saved project and feeds each to
`fettle run` (open command) expecting clean exit-2 errors, no panic/hang.
"""
from __future__ import annotations

import argparse
import json
import struct
import subprocess
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[1]
MAGIC = b"FETTLEP1"


def split_container(data):
    if len(data) < 24 or data[:8] != MAGIC:
        raise ValueError("not a valid FETTLEP1 container")
    jl, pl = struct.unpack_from("<QQ", data, 8)
    js = data[24:24 + jl]
    payload = data[24 + jl:24 + jl + pl]
    return js, payload


def build(js_bytes, payload, json_len=None, payload_len=None, magic=MAGIC, trailing=b""):
    jl = len(js_bytes) if json_len is None else json_len
    pl = len(payload) if payload_len is None else payload_len
    return magic + struct.pack("<QQ", jl, pl) + js_bytes + payload + trailing


def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("--valid", required=True, help="valid .fettle saved by fettle run")
    ap.add_argument("--cli", default=str(REPO / "target/release/fettle"))
    ap.add_argument("--outdir", default=str(HERE / "results/phase2-round2/hostile_fettle"))
    ap.add_argument("--out", default=str(HERE / "results/phase2-round2/fettle_hostile.json"))
    args = ap.parse_args(argv)
    cli = Path(args.cli)
    outdir = Path(args.outdir).resolve()
    outdir.mkdir(parents=True, exist_ok=True)
    valid = Path(args.valid).read_bytes()
    js, payload = split_container(valid)
    doc = json.loads(js)

    variants = {}
    variants["empty"] = (b"", 2, "corrupt or truncated")
    variants["truncated"] = (valid[: max(1, len(valid) // 2)], 2, "incomplete")
    variants["bad_magic"] = (build(js, payload, magic=b"BADMAGIC"), 2, "corrupt or truncated")
    variants["bad_json"] = (build(b"{not valid json", payload), 2, "corrupt or truncated")
    bad_utf8 = js[:20] + b"\xff\xfe\x00" + js[20:]
    variants["non_utf8"] = (build(bad_utf8, payload), 2, "corrupt or truncated")
    variants["truncated_payload"] = (build(js, payload[: max(1, len(payload) // 2)]), 2, "incomplete")
    variants["missing_payload"] = (build(js, b"", payload_len=len(payload)), 2, "incomplete")
    variants["absurd_json_len"] = (build(js, payload, json_len=10**18), 2, "impossible")
    variants["absurd_payload_len"] = (build(js, payload, payload_len=2**63), 2, "impossible")
    variants["trailing_bytes"] = (build(js, payload, trailing=b"JUNK"), 2, "corrupt or truncated")

    def rebuild_doc(mut):
        d = json.loads(js)
        mut(d)
        return json.dumps(d, separators=(",", ":")).encode()

    variants["newer_version"] = (build(rebuild_doc(lambda d: d.__setitem__("version", 2)), payload), 2,
                                 "newer Fettle (format version 2)")
    variants["older_version"] = (build(rebuild_doc(lambda d: d.__setitem__("version", 0)), payload), 2,
                                 "format version 0 is not supported")
    variants["unknown_format"] = (build(rebuild_doc(lambda d: d.__setitem__("format", "other-project")), payload), 2,
                                  "corrupt or truncated")

    def absurd_vertex(d):
        try:
            d["scene"]["objects"][0]["mesh"]["vertex_count"] = 10**15
        except Exception:
            d["objects"] = [{"mesh": {"vertex_count": 10**15}}]
    variants["absurd_vertex_count"] = (build(rebuild_doc(absurd_vertex), payload), 2, "impossible")

    results = []
    failures = []
    work = outdir / "_scripts"
    work.mkdir(exist_ok=True)
    for name, (data, expected_exit, expected_msg) in variants.items():
        fpath = outdir / f"{name}.fettle"
        fpath.write_bytes(data)
        spath = work / f"open_{name}.json"
        spath.write_text(json.dumps({"version": 1, "unit": "mm",
                                     "commands": [{"cmd": "open", "path": str(fpath)}]}))
        t0 = time.monotonic()
        try:
            p = subprocess.run([str(cli), "run", str(spath)], cwd=str(REPO),
                               capture_output=True, text=True, timeout=20)
            rc, out, err, timed_out = p.returncode, p.stdout, p.stderr, False
        except subprocess.TimeoutExpired:
            rc, out, err, timed_out = None, "", "timeout", True
        elapsed = (time.monotonic() - t0) * 1000.0
        combined = (out + err).lower()
        panicked = "panicked" in combined or "rust_backtrace" in combined
        clean = (expected_msg.lower() in combined)
        ok = (rc == expected_exit and not timed_out and not panicked and clean)
        rec = {"name": name, "file": str(fpath), "exit": rc,
               "expected_exit": expected_exit, "timed_out": timed_out,
               "panicked": panicked, "message_match": clean,
               "expected_message_substr": expected_msg,
               "stderr": err.strip()[-300:], "stdout_tail": out.strip()[-200:],
               "elapsed_ms": round(elapsed, 1), "ok": ok}
        results.append(rec)
        if not ok:
            failures.append(rec)
    out = {"schema": "fettle.verify.fettle_hostile/1",
           "valid_source": args.valid, "fixtures_total": len(results),
           "fixtures_passed": sum(1 for r in results if r["ok"]),
           "failures": len(failures), "results": results}
    op = Path(args.out)
    op.parent.mkdir(parents=True, exist_ok=True)
    op.write_text(json.dumps(out, indent=2) + "\n")
    for r in results:
        print(f"{'PASS' if r['ok'] else 'FAIL'} {r['name']:22s} exit={r['exit']} {r['elapsed_ms']:.0f}ms "
              f"msg={r['message_match']} panic={r['panicked']}")
        if not r["ok"]:
            print("   stderr:", r["stderr"][:200])
    print(f"HOSTILE FETTLE: {out['fixtures_passed']}/{out['fixtures_total']} passed")
    return 0 if not failures else 1


if __name__ == "__main__":
    sys.exit(main())
