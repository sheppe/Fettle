#!/usr/bin/env bash
# Download the 10 real-world 3MF samples listed in docs/phase1/3mf-samples.json
# into corpus/3mf-samples/ (gitignored) with provenance and license notes.
# URLs are commit-pinned raw.githubusercontent.com links (BambuStudio,
# OrcaSlicer, PrusaSlicer; AGPL-3.0 sample files — keep local only).
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
exec python3 - "$@" <<'PY'
import hashlib, json, os, sys, time, urllib.request

SRC = "docs/phase1/3mf-samples.json"
OUT = "corpus/3mf-samples"
os.makedirs(OUT, exist_ok=True)
if not os.path.isfile(SRC):
    print(f"BLOCKED: {SRC} not found (researcher deliverable missing)", file=sys.stderr)
    sys.exit(1)
samples = json.load(open(SRC))
if isinstance(samples, dict):
    samples = samples.get("samples") or samples.get("files") or []
entries = []
failed = []
for i, s in enumerate(samples):
    name = s.get("name") or f"sample_{i+1}.3mf"
    url = s.get("url")
    if not url:
        failed.append({"name": name, "error": "no url"})
        continue
    path = os.path.join(OUT, os.path.basename(name))
    ok = False
    err = None
    for attempt in range(3):
        try:
            req = urllib.request.Request(url, headers={"User-Agent": "fettle-corpus-fetch/0.1"})
            h = hashlib.sha256()
            data_len = 0
            with urllib.request.urlopen(req, timeout=120) as r, open(path + ".part", "wb") as f:
                while True:
                    chunk = r.read(1 << 20)
                    if not chunk:
                        break
                    f.write(chunk)
                    h.update(chunk)
                    data_len += len(chunk)
            os.replace(path + ".part", path)
            entries.append({
                "name": os.path.basename(name),
                "path": f"3mf-samples/{os.path.basename(name)}",
                "url": url,
                "source": s.get("source", ""),
                "license": s.get("license", ""),
                "notes": s.get("notes", ""),
                "size_bytes": data_len,
                "sha256": h.hexdigest(),
            })
            print(f"  fetched {name} ({data_len} bytes)")
            ok = True
            break
        except Exception as e:
            err = repr(e)
            time.sleep(1.5 * (attempt + 1))
    if not ok:
        failed.append({"name": name, "url": url, "error": err})

manifest = {
    "source": SRC,
    "fetched_utc": time.strftime("%Y-%m-%d %H:%M:%S UTC", time.gmtime()),
    "samples": entries,
    "failed": failed,
}
json.dump(manifest, open(os.path.join(OUT, "manifest.json"), "w"), indent=2)
with open(os.path.join(OUT, "MANIFEST.md"), "w") as f:
    f.write("# 3MF real-world samples — provenance\n\n")
    f.write(f"- Source list: `{SRC}`\n- Fetched: {manifest['fetched_utc']}\n")
    f.write(f"- Downloaded: {len(entries)} / {len(samples)}; failed: {len(failed)}\n")
    f.write("- Sample files are AGPL-3.0 from BambuStudio/OrcaSlicer/PrusaSlicer repositories; kept in gitignored `corpus/` only, not redistributed.\n\n")
    f.write("| name | bytes | sha256 (16) | source | license |\n|---|---:|---|---|---|\n")
    for e in entries:
        f.write(f"| {e['name']} | {e['size_bytes']} | {e['sha256'][:16]} | {e['source']} | {e['license']} |\n")
    if failed:
        f.write("\n## Failed\n")
        for x in failed:
            f.write(f"- {x}\n")
print(f"downloaded {len(entries)}/{len(samples)} samples; failed {len(failed)}")
if failed:
    sys.exit(1)
PY
