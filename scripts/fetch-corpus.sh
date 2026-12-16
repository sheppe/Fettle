#!/usr/bin/env bash
# Fetch a reproducible sample of real-world models from Thingi10K into corpus/real/.
#
# Source: Thingi10K (https://ten-thousand-models.appspot.com), the
# Eurographics SGP 2017 dataset of Thingiverse models. The public API returns
# per-file metadata (including the original Thingiverse license) and links to
# the raw STL on the Hugging Face mirror of the dataset.
#
# Provenance and per-model license notes are written to corpus/MANIFEST.md;
# corpus/real/manifest.json is consumed by `fettle-bench repair`.
#
# Usage: scripts/fetch-corpus.sh [--count N] [--max-faces N]
# The selection (sorted file ids, face-count filter) is deterministic so a
# re-run fetches the same sample.
set -euo pipefail

REPO_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$REPO_DIR"

exec python3 - "$@" <<'PY'
import concurrent.futures
import hashlib
import json
import os
import sys
import time
import urllib.error
import urllib.parse
import urllib.request

API = "https://ten-thousand-models.appspot.com/api/v2"
QUERY = "is solid"
COUNT = 200
MAX_FACES = 60000
MIN_FACES = 24

args = sys.argv[1:]
i = 0
while i < len(args):
    if args[i] == "--count":
        COUNT = int(args[i + 1]); i += 2
    elif args[i] == "--max-faces":
        MAX_FACES = int(args[i + 1]); i += 2
    else:
        print(f"unknown argument: {args[i]}", file=sys.stderr)
        sys.exit(2)

OUT = os.path.join(os.getcwd(), "corpus", "real")
os.makedirs(OUT, exist_ok=True)
for fn in os.listdir(OUT):
    if fn.endswith((".stl", ".obj")):
        os.remove(os.path.join(OUT, fn))
MANIFEST_MD = os.path.join(os.getcwd(), "corpus", "MANIFEST.md")
MANIFEST_JSON = os.path.join(OUT, "manifest.json")


def get_json(url, timeout=30):
    req = urllib.request.Request(url, headers={"User-Agent": "fettle-corpus-fetch/0.1"})
    with urllib.request.urlopen(req, timeout=timeout) as r:
        return json.loads(r.read().decode("utf-8"))


def write_blocker(msg):
    with open(MANIFEST_MD, "w", encoding="utf-8") as f:
        f.write("# Corpus provenance — real downloads\n\n")
        f.write("**Status: BLOCKED — no real models downloaded.**\n\n")
        f.write(f"Source: Thingi10K (`{API}`), query `{QUERY}`.\n\n")
        f.write(f"Blocker: {msg}\n\n")
        f.write("The synthetic corpus (`scripts/gen-defects.sh`) remains usable; "
                "no downloads were fabricated.\n")


try:
    qurl = API + "/query?q=" + urllib.parse.quote(QUERY)
    result = get_json(qurl).get("result", [])
    ids = sorted(int(x) for x in result)
except Exception as e:  # network unavailable, API changed, etc.
    write_blocker(f"query failed: {e!r}")
    print(f"BLOCKED: Thingi10K query failed: {e!r}", file=sys.stderr)
    sys.exit(1)

print(f"Thingi10K query '{QUERY}' returned {len(ids)} file ids; selecting up to {COUNT} "
      f"with {MIN_FACES} <= faces <= {MAX_FACES} ...")


def meta_for(fid):
    try:
        return fid, get_json(f"{API}/model/{fid}")
    except Exception as e:
        return fid, {"_error": repr(e)}


# Fetch metadata in parallel, preserving sorted-id order for determinism.
metas = {}
with concurrent.futures.ThreadPoolExecutor(max_workers=12) as ex:
    for fid, meta in ex.map(meta_for, ids[:4000]):
        metas[fid] = meta

def link_ext(url):
    path = urllib.parse.urlparse(url).path.lower()
    if path.endswith(".stl"):
        return "stl"
    if path.endswith(".obj"):
        return "obj"
    return None


selected = []
# Over-select to absorb mirror gaps (some Thingi10K files 404 on the mirror);
# we keep the first COUNT successful downloads in sorted file-id order.
for fid in ids:
    m = metas.get(fid)
    if not m or "_error" in m:
        continue
    nf = int(m.get("num_faces", 0))
    link = m.get("link", "")
    if nf < MIN_FACES or nf > MAX_FACES or not link or link_ext(link) is None:
        continue
    selected.append(m)
    if len(selected) >= COUNT + 80:
        break

print(f"selected {len(selected)} candidate models (target {COUNT})")


def download(meta):
    fid = meta["file_id"]
    ext = link_ext(meta["link"]) or "stl"
    path = os.path.join(OUT, f"{fid}.{ext}")
    url = meta["link"]
    for attempt in range(3):
        try:
            req = urllib.request.Request(url, headers={"User-Agent": "fettle-corpus-fetch/0.1"})
            h = hashlib.sha256()
            size = 0
            with urllib.request.urlopen(req, timeout=120) as r, open(path + ".part", "wb") as f:
                while True:
                    chunk = r.read(1 << 20)
                    if not chunk:
                        break
                    f.write(chunk)
                    h.update(chunk)
                    size += len(chunk)
            os.replace(path + ".part", path)
            meta = dict(meta)
            meta["local_path"] = f"real/{fid}.{ext}"
            meta["format"] = ext
            meta["size_bytes"] = size
            meta["sha256"] = h.hexdigest()
            return meta, None
        except Exception as e:
            err = repr(e)
            time.sleep(1.5 * (attempt + 1))
    return None, {"file_id": fid, "error": err}


ok = []
failed = []
with concurrent.futures.ThreadPoolExecutor(max_workers=8) as ex:
    for idx, (meta, err) in enumerate(ex.map(download, selected)):
        if meta is not None:
            ok.append(meta)
            if (len(ok) + len(failed)) % 25 == 0:
                print(f"  downloaded {len(ok)} / {len(selected)}")
        else:
            failed.append(err)

# Order deterministically by file id and keep exactly COUNT successful models.
ok.sort(key=lambda m: m["file_id"])
if len(ok) > COUNT:
    for m in ok[COUNT:]:
        try:
            os.remove(os.path.join(OUT, os.path.basename(m["local_path"])))
        except OSError:
            pass
    ok = ok[:COUNT]

entries = []
for m in ok:
    entries.append({
        "id": f"real_{m['file_id']}",
        "file_id": m["file_id"],
        "path": m["local_path"],
        "format": m.get("format", "stl"),
        "num_faces": m.get("num_faces"),
        "num_vertices": m.get("num_vertices"),
        "thing_id": m.get("thing_id"),
        "name": m.get("Name"),
        "author": m.get("Author"),
        "license": m.get("License"),
        "source_url": m.get("link"),
        "sha256": m.get("sha256"),
        "size_bytes": m.get("size_bytes"),
    })

with open(MANIFEST_JSON, "w", encoding="utf-8") as f:
    json.dump({
        "source": "Thingi10K",
        "query": QUERY,
        "selection": {"count_requested": COUNT, "min_faces": MIN_FACES, "max_faces": MAX_FACES},
        "models": entries,
        "failed": failed,
    }, f, indent=2)

licenses = {}
for m in ok:
    lic = m.get("License") or "unknown"
    licenses[lic] = licenses.get(lic, 0) + 1

with open(MANIFEST_MD, "w", encoding="utf-8") as f:
    f.write("# Corpus provenance — real downloads\n\n")
    f.write(f"- Source: Thingi10K (https://ten-thousand-models.appspot.com), query `{QUERY}`\n")
    f.write(f"- Dataset mirror: Hugging Face `Thingi10K/Thingi10K` (`raw_meshes/<file_id>.stl`)\n")
    f.write(f"- Fetched: {time.strftime('%Y-%m-%d %H:%M:%S UTC', time.gmtime())}\n")
    f.write(f"- Selection: first {COUNT} sorted file ids with {MIN_FACES} <= faces <= {MAX_FACES}\n")
    f.write(f"- Downloaded: {len(ok)} models ({sum(m.get('size_bytes', 0) for m in ok) / 1e6:.1f} MB); failed: {len(failed)}\n")
    f.write("- Reproducibility: deterministic selection; re-running downloads the same file ids.\n")
    f.write("- `corpus/` is gitignored; models are not redistributed in the Fettle repository.\n\n")
    f.write("## License notes\n\n")
    f.write("Thingi10K preserves each Thingiverse file's original license metadata. "
            "Licenses vary per model (see table) and the original author retains copyright. "
            "Models are downloaded locally for benchmarking/research only and are not committed. "
            "Any redistribution must honor the per-model license.\n\n")
    for lic, n in sorted(licenses.items(), key=lambda kv: (-kv[1], kv[0])):
        f.write(f"- {n:3d} × {lic}\n")
    f.write("\n## Models\n\n")
    f.write("| file_id | name | author | license | faces | thing_id | sha256 (12) |\n")
    f.write("|---:|---|---|---|---:|---:|---|\n")
    def esc(s):
        return str(s if s is not None else "").replace("|", "\\|").replace("\n", " ").strip()
    for m in ok:
        f.write(f"| {m['file_id']} | {esc(m.get('Name'))} | {esc(m.get('Author'))} | {esc(m.get('License'))} "
                f"| {m.get('num_faces')} | {m.get('thing_id')} | {str(m.get('sha256'))[:12]} |\n")
    if failed:
        f.write("\n## Failed downloads\n\n")
        for e in failed:
            f.write(f"- file_id {e.get('file_id')}: {e.get('error')}\n")

print(f"downloaded {len(ok)} models to {OUT}; failed {len(failed)}")
print(f"wrote {MANIFEST_MD} and {MANIFEST_JSON}")
PY
