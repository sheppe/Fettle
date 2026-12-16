#!/usr/bin/env python3
"""Independent 3MF (OPC zip + XML) validator for Fettle Phase 1 (stdlib only).

Validates package integrity (zip safety, content types, relationships, model
part, geometry, build items + transforms, colour resources, pid/pindex usage)
and can emit a strict-OPC verdict for "Fettle-written 3MF is valid OPC".

Parsing is XML namespace-agnostic (element local names are matched), so
foreign namespace prefixes are handled. The geometry loader applies build-item
and component transforms (3MF 12-value transform: row-major 4x3; transformed
point uses the standard 3MF convention x' = m00*x + m10*y + m20*z + m30 ...).

Exit codes: 0 = valid integrity, 1 = invalid, 2 = usage / IO error.
Usage: check_3mf.py <file.3mf> [--json] [--strict-opc]
                    [--max-uncompressed-mb N] [--max-ratio R]
"""
from __future__ import annotations

import argparse
import json
import math
import posixpath
import sys
import zipfile
import xml.etree.ElementTree as ET
from collections import Counter
from pathlib import Path

CORE_NS = "http://schemas.microsoft.com/3dmanufacturing/core/2015/02"
RELS_NS = "http://schemas.openxmlformats.org/package/2006/relationships"
CT_NS = "http://schemas.openxmlformats.org/package/2006/content-types"
MODEL_REL_SUFFIX = "/3dmodel"
MODEL_CT_SUFFIX = "3dmanufacturing-3dmodel+xml"
ALLOWED_UNITS = {"micron", "millimeter", "centimeter", "inch", "foot", "meter"}
COLOR_RE = __import__("re").compile(r"^#[0-9A-Fa-f]{6}([0-9A-Fa-f]{2})?$")
DEFAULT_MAX_UNCOMPRESSED_MB = 512
DEFAULT_MAX_RATIO = 100.0


def local(tag):
    if "}" in tag:
        return tag.split("}", 1)[1]
    if ":" in tag:
        return tag.split(":", 1)[1]
    return tag


def attr_local(elem, name, default=None):
    for k, v in elem.attrib.items():
        if local(k) == name:
            return v
    return default


def _parse_float(s, what="number"):
    if s is None:
        raise ValueError(f"missing {what}")
    v = float(s)
    if not math.isfinite(v):
        raise ValueError(f"non-finite {what}: {s!r}")
    return v


def _parse_int(s, what="integer"):
    if s is None:
        raise ValueError(f"missing {what}")
    v = int(str(s).strip())
    return v


def _bad_entry_name(name):
    n = name.replace("\\", "/")
    if not n or n.startswith("/") or ":" in n.split("/")[0]:
        return "absolute or drive-prefixed entry"
    parts = n.split("/")
    if any(p == ".." for p in parts):
        return "path traversal ('..') entry"
    if "\x00" in name:
        return "NUL in entry name"
    return None


def _norm_part(name):
    n = name.replace("\\", "/").lstrip("/")
    return posixpath.normpath(n)


def validate_3mf(path, strict_opc=False,
                 max_uncompressed_mb=DEFAULT_MAX_UNCOMPRESSED_MB,
                 max_ratio=DEFAULT_MAX_RATIO):
    """Returns (public_result_dict, geometry_dict_or_None)."""
    path = Path(path)
    res = {
        "schema": "fettle.verify.3mf/1",
        "path": str(path),
        "valid": False,
        "strict_opc": bool(strict_opc),
        "errors": [],
        "warnings": [],
        "parts": [],
        "content_types": {"defaults": {}, "overrides": {}},
        "relationships": [],
        "model_parts": [],
        "unit": "millimeter",
        "unit_explicit": False,
        "objects": [],
        "object_count": 0,
        "object_mesh_count": 0,
        "object_triangle_count": 0,
        "build_items": [],
        "build_item_count": 0,
        "build_triangle_count": 0,
        "colors": {"basematerials": [], "colorgroups": [],
                   "pid_usage": {}, "pindex_usage": {}},
        "ignored_parts": [],
        "ignored_model_elements": {},
    }
    errors = res["errors"]
    warnings = res["warnings"]
    max_uncompressed = max_uncompressed_mb * 1024 * 1024
    geometry = None

    if not path.is_file():
        errors.append(f"file not found: {path}")
        return res, None

    try:
        zf = zipfile.ZipFile(path, "r")
    except zipfile.BadZipFile as exc:
        errors.append(f"not a valid zip/OPC package: {exc}")
        return res, None
    except Exception as exc:
        errors.append(f"cannot open zip: {exc}")
        return res, None

    with zf:
        infos = zf.infolist()
        names = [zi.filename for zi in infos]
        seen = set()
        total_uncompressed = 0
        by_name = {}
        for zi in infos:
            bad = _bad_entry_name(zi.filename)
            if bad:
                errors.append(f"unsafe zip entry {zi.filename!r}: {bad}")
            if zi.filename in seen:
                warnings.append(f"duplicate zip entry: {zi.filename}")
            seen.add(zi.filename)
            by_name[zi.filename] = zi
            if zi.flag_bits & 0x1:
                errors.append(f"encrypted zip entry not allowed: {zi.filename}")
            total_uncompressed += zi.file_size
            res["parts"].append({
                "name": zi.filename,
                "compress_size": zi.compress_size,
                "file_size": zi.file_size,
                "compression_ratio": round(zi.file_size / max(zi.compress_size, 1), 2),
            })
            ratio = zi.file_size / max(zi.compress_size, 1)
            if zi.file_size > 10 * 1024 * 1024 and ratio > max_ratio:
                errors.append(
                    f"zip bomb guard: entry {zi.filename!r} expands "
                    f"{zi.file_size / 1e6:.1f} MB at ratio {ratio:.0f}x")
            if errors:
                break
        if not errors:
            if total_uncompressed > max_uncompressed:
                errors.append(
                    f"zip bomb guard: total uncompressed size "
                    f"{total_uncompressed / 1e6:.1f} MB exceeds {max_uncompressed_mb} MB")
        if not infos:
            errors.append("empty zip package")
        if errors:
            return res, None

        def read_part(name):
            try:
                return zf.read(name)
            except Exception as exc:
                errors.append(f"cannot read part {name}: {exc}")
                return None

        def parse_xml_part(name):
            raw = read_part(name)
            if raw is None:
                return None
            try:
                return ET.fromstring(raw)
            except Exception as exc:
                errors.append(f"malformed XML in {name}: {exc}")
                return None

        # ---- [Content_Types].xml
        ct_name = None
        for n in names:
            if n.lower() == "[content_types].xml":
                ct_name = n
                break
        defaults, overrides = {}, {}
        if ct_name is None:
            errors.append("missing [Content_Types].xml")
        else:
            ct_root = parse_xml_part(ct_name)
            if ct_root is not None:
                if local(ct_root.tag) != "Types":
                    errors.append(f"[Content_Types].xml root is {local(ct_root.tag)!r}, expected Types")
                for ch in ct_root:
                    ln = local(ch.tag)
                    if ln == "Default":
                        ext = (attr_local(ch, "Extension") or "").lower()
                        ctype = attr_local(ch, "ContentType") or ""
                        if ext:
                            defaults[ext] = ctype
                    elif ln == "Override":
                        pn = _norm_part(attr_local(ch, "PartName") or "")
                        ctype = attr_local(ch, "ContentType") or ""
                        if pn:
                            overrides[pn] = ctype
        res["content_types"] = {"defaults": defaults, "overrides": overrides}
        if ct_name is not None:
            if "rels" not in defaults:
                msg = "content types missing Default for rels"
                (errors if strict_opc else warnings).append(msg)
            if "xml" not in defaults:
                msg = "content types missing Default for xml"
                (errors if strict_opc else warnings).append(msg)

        # ---- _rels/.rels
        rels_name = next((n for n in names if n.lower() == "_rels/.rels"), None)
        rels = []
        if rels_name is None:
            errors.append("missing _rels/.rels")
        else:
            rel_root = parse_xml_part(rels_name)
            if rel_root is not None:
                if local(rel_root.tag) != "Relationships":
                    errors.append("_rels/.rels root is not Relationships")
                for ch in rel_root:
                    if local(ch.tag) != "Relationship":
                        continue
                    target = attr_local(ch, "Target") or ""
                    typ = attr_local(ch, "Type") or ""
                    mode = attr_local(ch, "TargetMode") or "Internal"
                    rid = attr_local(ch, "Id") or ""
                    rels.append({"id": rid, "type": typ, "target": target, "mode": mode})
                    if mode != "External":
                        part = _norm_part(target)
                        if part not in by_name:
                            errors.append(f"relationship target missing: {target}")
                        else:
                            # check content type declared for part
                            ext = part.rsplit(".", 1)[-1].lower() if "." in part else ""
                            if part not in overrides and ext not in defaults:
                                msg = f"part not declared in [Content_Types].xml: {part}"
                                (errors if strict_opc else warnings).append(msg)
        res["relationships"] = rels

        # ---- identify model parts
        model_parts = []
        for rel in rels:
            if rel["mode"] != "External" and rel["type"].rstrip("/").lower().endswith(MODEL_REL_SUFFIX):
                p = _norm_part(rel["target"])
                if p not in model_parts:
                    model_parts.append(p)
        for p, ct in overrides.items():
            if MODEL_CT_SUFFIX in ct.lower() and p not in model_parts:
                model_parts.append(p)
        if not model_parts:
            # conventional fallback is reported but not trusted as OPC
            if "3D/3dmodel.model" in by_name:
                model_parts.append("3D/3dmodel.model")
                msg = "no 3dmodel relationship; using conventional 3D/3dmodel.model"
                (errors if strict_opc else warnings).append(msg)
            else:
                errors.append("no 3D model part referenced by relationships or content types")
        for p in model_parts:
            if p not in by_name:
                errors.append(f"model part listed but missing from zip: {p}")
        res["model_parts"] = model_parts
        if model_parts and model_parts[0] in by_name:
            p0 = model_parts[0]
            ct = overrides.get(p0)
            if ct is None:
                msg = f"model part has no Content_Types Override: {p0}"
                (errors if strict_opc else warnings).append(msg)
            elif MODEL_CT_SUFFIX not in ct.lower():
                errors.append(f"model part content type unexpected: {ct}")
        if strict_opc:
            default_rels = defaults.get("rels", "").lower()
            if "relationships+xml" not in default_rels:
                errors.append(f"Default rels content type unexpected: {default_rels!r}")
            for rel in rels:
                if rel["mode"] != "External" and "3dmodel" in rel["type"].lower():
                    if not rel["target"].startswith("/") and rel["target"] not in by_name:
                        errors.append(f"model relationship target malformed: {rel['target']}")

        # ---- ignored / unknown parts
        model_set = set(model_parts)
        for zi in infos:
            n = zi.filename
            if n in (ct_name, rels_name) or n in model_set:
                continue
            if n.lower().endswith(".rels"):
                continue
            ext = n.rsplit(".", 1)[-1].lower() if "." in n else ""
            declared = n in overrides or ext in defaults
            res["ignored_parts"].append({
                "name": n, "declared_content_type": overrides.get(n, defaults.get(ext)),
                "declared": declared,
                "uncompressed_size": zi.file_size,
            })

        if errors:
            return res, None

        # ---- parse model part(s)
        model_units = []
        geo_objects = {}
        geo_build = []
        total_objects = 0
        total_obj_tris = 0
        mesh_objects = 0
        for mp in model_parts:
            root = parse_xml_part(mp)
            if root is None:
                continue
            if local(root.tag) != "model":
                errors.append(f"model part {mp} root is {local(root.tag)!r}, expected model")
                continue
            ns = root.tag[1:].split("}", 1)[0] if root.tag.startswith("{") else ""
            if ns != CORE_NS:
                msg = f"model part {mp} namespace is {ns!r}, expected 3MF core namespace"
                (errors if strict_opc else warnings).append(msg)
            unit = attr_local(root, "unit") or "millimeter"
            if res["unit_explicit"] is False and attr_local(root, "unit") is not None:
                res["unit_explicit"] = True
                res["unit"] = unit
            elif attr_local(root, "unit") is not None and not model_units:
                res["unit"] = unit
            model_units.append(unit)
            if unit not in ALLOWED_UNITS:
                errors.append(f"invalid unit {unit!r}")
            resources = None
            build = None
            for ch in root:
                ln = local(ch.tag)
                if ln == "resources":
                    resources = ch
                elif ln == "build":
                    build = ch
                elif ln in ("metadata",):
                    pass
                else:
                    res["ignored_model_elements"][ln] = res["ignored_model_elements"].get(ln, 0) + 1

            # colour resources and object ids need a first pass
            resource_ids = {}
            if resources is not None:
                for ch in resources:
                    ln = local(ch.tag)
                    oid = attr_local(ch, "id")
                    if ln in ("basematerials", "object", "colorgroup", "texture2d", "texture3d", "composite"):
                        if oid is None:
                            errors.append(f"<{ln}> missing id attribute")
                            continue
                        try:
                            oid_i = int(oid)
                        except ValueError:
                            errors.append(f"<{ln}> invalid id {oid!r}")
                            continue
                        if oid_i in resource_ids:
                            errors.append(f"duplicate resource id {oid_i}")
                        resource_ids[oid_i] = ln
            color_counts = {1: 0, 2: 0}
            for ch in (resources if resources is not None else []):
                ln = local(ch.tag)
                oid = attr_local(ch, "id")
                try:
                    oid_i = int(oid) if oid is not None else None
                except ValueError:
                    oid_i = None
                if ln == "basematerials":
                    bases = []
                    for b in ch:
                        if local(b.tag) != "base":
                            continue
                        name = attr_local(b, "name") or ""
                        dc = attr_local(b, "displaycolor") or ""
                        if dc and not COLOR_RE.match(dc):
                            warnings.append(f"basematerials base displaycolor malformed: {dc!r}")
                        bases.append({"name": name, "displaycolor": dc})
                    res["colors"]["basematerials"].append({"id": oid_i, "bases": bases})
                    if oid_i is not None:
                        color_counts[oid_i] = len(bases)
                elif ln == "colorgroup":
                    cols = []
                    for c in ch:
                        if local(c.tag) != "color":
                            continue
                        col = attr_local(c, "color") or ""
                        if col and not COLOR_RE.match(col):
                            warnings.append(f"colorgroup color malformed: {col!r}")
                        cols.append(col)
                    res["colors"]["colorgroups"].append({"id": oid_i, "colors": cols})
                    if oid_i is not None:
                        color_counts[oid_i] = len(cols)
                elif ln == "object":
                    obj = {
                        "id": oid_i,
                        "name": attr_local(ch, "name"),
                        "type": attr_local(ch, "type"),
                        "pid": None, "pindex": 0,
                        "vertices": 0, "triangles": 0,
                        "components": [],
                    }
                    pid_raw = attr_local(ch, "pid")
                    if pid_raw is not None:
                        try:
                            obj["pid"] = int(pid_raw)
                            res["colors"]["pid_usage"][str(obj["pid"])] = \
                                res["colors"]["pid_usage"].get(str(obj["pid"]), 0) + 1
                        except ValueError:
                            errors.append(f"object id {oid_i}: bad pid {pid_raw!r}")
                    pindex_raw = attr_local(ch, "pindex")
                    if pindex_raw is not None:
                        try:
                            obj["pindex"] = int(pindex_raw)
                            res["colors"]["pindex_usage"][str(obj["pindex"])] = \
                                res["colors"]["pindex_usage"].get(str(obj["pindex"]), 0) + 1
                        except ValueError:
                            errors.append(f"object id {oid_i}: bad pindex {pindex_raw!r}")
                    verts = []
                    tris = []
                    mesh_el = None
                    comp_el = None
                    for sub in ch:
                        sl = local(sub.tag)
                        if sl == "mesh":
                            mesh_el = sub
                        elif sl == "components":
                            comp_el = sub
                        elif sl not in ("metadatagroup",):
                            res["ignored_model_elements"][sl] = res["ignored_model_elements"].get(sl, 0) + 1
                    if mesh_el is not None:
                        if comp_el is not None:
                            errors.append(f"object {oid_i}: has both mesh and components")
                        for sub in mesh_el:
                            sl = local(sub.tag)
                            if sl == "vertices":
                                for v in sub:
                                    if local(v.tag) != "vertex":
                                        continue
                                    try:
                                        verts.append((
                                            _parse_float(attr_local(v, "x"), "vertex x"),
                                            _parse_float(attr_local(v, "y"), "vertex y"),
                                            _parse_float(attr_local(v, "z"), "vertex z"),
                                        ))
                                    except ValueError as exc:
                                        errors.append(f"object {oid_i}: {exc}")
                                    if len(verts) > 20_000_000:
                                        errors.append(f"object {oid_i}: absurd vertex count")
                                        break
                            elif sl == "triangles":
                                for tr in sub:
                                    if local(tr.tag) != "triangle":
                                        continue
                                    try:
                                        v1 = _parse_int(attr_local(tr, "v1"), "v1")
                                        v2 = _parse_int(attr_local(tr, "v2"), "v2")
                                        v3 = _parse_int(attr_local(tr, "v3"), "v3")
                                    except ValueError as exc:
                                        errors.append(f"object {oid_i}: {exc}")
                                        continue
                                    if not (0 <= v1 < len(verts) and 0 <= v2 < len(verts)
                                            and 0 <= v3 < len(verts)):
                                        if not any("invalid triangle index" in e for e in errors[-5:]):
                                            errors.append(
                                                f"object {oid_i}: invalid triangle index "
                                                f"({v1},{v2},{v3}) with {len(verts)} vertices")
                                        continue
                                    tpid = attr_local(tr, "pid")
                                    tpindex = attr_local(tr, "pindex")
                                    if tpid is not None:
                                        try:
                                            tpid_i = int(tpid)
                                            res["colors"]["pid_usage"][str(tpid_i)] = \
                                                res["colors"]["pid_usage"].get(str(tpid_i), 0) + 1
                                            if tpid_i not in resource_ids or resource_ids[tpid_i] not in ("basematerials", "colorgroup"):
                                                errors.append(f"object {oid_i}: triangle pid {tpid_i} not a colour resource")
                                            elif tpindex is not None:
                                                idx = int(tpindex)
                                                res["colors"]["pindex_usage"][str(idx)] = \
                                                    res["colors"]["pindex_usage"].get(str(idx), 0) + 1
                                                if not (0 <= idx < color_counts.get(tpid_i, 0)):
                                                    errors.append(f"object {oid_i}: triangle pindex {idx} out of range for pid {tpid_i}")
                                        except ValueError:
                                            errors.append(f"object {oid_i}: bad triangle pid/pindex")
                                    tris.append((v1, v2, v3))
                            elif sl not in ("beamlattice",):
                                res["ignored_model_elements"][sl] = res["ignored_model_elements"].get(sl, 0) + 1
                        obj["vertices"] = len(verts)
                        obj["triangles"] = len(tris)
                        geo_objects[oid_i] = {"vertices": verts, "triangles": tris}
                        mesh_objects += 1
                        total_obj_tris += len(tris)
                    elif comp_el is not None:
                        for comp in comp_el:
                            if local(comp.tag) != "component":
                                continue
                            cid = attr_local(comp, "objectid")
                            tr_val = attr_local(comp, "transform")
                            try:
                                cid_i = int(cid)
                            except (TypeError, ValueError):
                                errors.append(f"object {oid_i}: bad component objectid {cid!r}")
                                continue
                            obj["components"].append({"objectid": cid_i, "transform": tr_val})
                            if cid_i not in resource_ids:
                                errors.append(f"object {oid_i}: component references missing object {cid_i}")
                    else:
                        warnings.append(f"object {oid_i}: no mesh or components")
                    if obj["pid"] is not None:
                        if obj["pid"] not in resource_ids or resource_ids[obj["pid"]] not in ("basematerials", "colorgroup"):
                            errors.append(f"object {oid_i}: pid {obj['pid']} is not a colour resource")
                        elif not (0 <= obj["pindex"] < color_counts.get(obj["pid"], 0)):
                            errors.append(f"object {oid_i}: pindex {obj['pindex']} out of range for pid {obj['pid']}")
                    if oid_i is not None:
                        geo_objects[oid_i] = geo_objects.get(oid_i, {"vertices": [], "triangles": []})
                    res["objects"].append(obj)
                    total_objects += 1
            # build items
            if build is not None:
                for item in build:
                    if local(item.tag) != "item":
                        continue
                    oid_raw = attr_local(item, "objectid")
                    tr_raw = attr_local(item, "transform")
                    try:
                        oid_i = int(oid_raw)
                    except (TypeError, ValueError):
                        errors.append(f"build item bad objectid {oid_raw!r}")
                        continue
                    if oid_i not in resource_ids or resource_ids[oid_i] != "object":
                        errors.append(f"build item references unknown object {oid_i}")
                    mat = identity_matrix()
                    explicit = tr_raw is not None
                    if explicit:
                        try:
                            mat = parse_transform(tr_raw)
                        except ValueError as exc:
                            errors.append(f"build item object {oid_i}: {exc}")
                    res["build_items"].append({
                        "objectid": oid_i,
                        "transform": tr_raw,
                        "transform_explicit": explicit,
                        "transform_matrix": mat,
                    })
                    geo_build.append({"objectid": oid_i, "matrix": mat})
                if len(build) == 0:
                    msg = f"model part {mp}: <build> has no items"
                    (errors if strict_opc else warnings).append(msg)
            else:
                msg = f"model part {mp}: missing <build> element"
                (errors if strict_opc else warnings).append(msg)

        # resolve build triangle count / validate component refs recursively
        def count_tris(obj_id, seen):
            if obj_id in seen or obj_id not in geo_objects:
                return 0
            seen = seen | {obj_id}
            og = geo_objects[obj_id]
            n = len(og["triangles"])
            for comp in next((o["components"] for o in res["objects"] if o["id"] == obj_id), []):
                n += count_tris(comp["objectid"], seen)
            return n

        build_tris = 0
        for bi in res["build_items"]:
            t = count_tris(bi["objectid"], set())
            bi["resolved_triangles"] = t
            build_tris += t
        res["build_triangle_count"] = build_tris
        res["build_item_count"] = len(res["build_items"])
        res["object_count"] = total_objects
        res["object_mesh_count"] = mesh_objects
        res["object_triangle_count"] = total_obj_tris

        # public JSON: objects already populated; strip huge internal geometry
        res["valid"] = len(errors) == 0
        geometry = {"objects": geo_objects, "build": geo_build,
                    "objects_meta": {o["id"]: o for o in res["objects"]}}
    return res, geometry


def identity_matrix():
    return [[1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0]]


def parse_transform(text):
    """Parse 3MF 12-value transform into column-vector 4x4 matrix.

    3MF values in order: m00 m01 m02 m10 m11 m12 m20 m21 m22 m30 m31 m32,
    with transformed point x' = m00*x + m10*y + m20*z + m30 (and y', z').
    """
    vals = [float(x) for x in str(text).split()]
    if len(vals) != 12:
        raise ValueError(f"transform must have 12 numbers, got {len(vals)}")
    if not all(math.isfinite(v) for v in vals):
        raise ValueError("transform contains non-finite value")
    m00, m01, m02, m10, m11, m12, m20, m21, m22, m30, m31, m32 = vals
    return [[m00, m10, m20, m30],
            [m01, m11, m21, m31],
            [m02, m12, m22, m32],
            [0.0, 0.0, 0.0, 1.0]]


def mat_mul(a, b):
    return [[sum(a[i][k] * b[k][j] for k in range(4)) for j in range(4)]
            for i in range(4)]


def transform_point(m, p):
    x, y, z = p
    return (m[0][0] * x + m[0][1] * y + m[0][2] * z + m[0][3],
            m[1][0] * x + m[1][1] * y + m[1][2] * z + m[1][3],
            m[2][0] * x + m[2][1] * y + m[2][2] * z + m[2][3])


def load_geometry(path, strict_opc=False, **kw):
    """Returns (validation_result, world_space_triangles)."""
    res, geo = validate_3mf(path, strict_opc=strict_opc, **kw)
    if not res["valid"] or geo is None:
        return res, []
    objects = geo["objects"]
    meta = geo["objects_meta"]
    world = []

    def emit(obj_id, parent_m, stack):
        if obj_id in stack or obj_id not in objects:
            return
        og = objects[obj_id]
        obj_meta = meta.get(obj_id, {})
        if og["triangles"]:
            verts = [transform_point(parent_m, p) for p in og["vertices"]]
            for a, b, c in og["triangles"]:
                world.append((verts[a], verts[b], verts[c]))
        for comp in obj_meta.get("components", []):
            cid = comp["objectid"]
            cm = parent_m
            if comp.get("transform"):
                try:
                    cm = mat_mul(parent_m, parse_transform(comp["transform"]))
                except ValueError:
                    continue
            emit(cid, cm, stack | {obj_id})

    for bi in geo["build"]:
        emit(bi["objectid"], bi["matrix"], set())
    return res, world


def main(argv=None):
    ap = argparse.ArgumentParser(description="Independent 3MF/OPC validator (stdlib only)")
    ap.add_argument("mesh", help="path to .3mf file")
    ap.add_argument("--json", action="store_true", help="emit JSON")
    ap.add_argument("--strict-opc", action="store_true",
                    help="require strict OPC conformance (content types, rels, namespace)")
    ap.add_argument("--max-uncompressed-mb", type=int, default=DEFAULT_MAX_UNCOMPRESSED_MB)
    ap.add_argument("--max-ratio", type=float, default=DEFAULT_MAX_RATIO)
    args = ap.parse_args(argv)
    p = Path(args.mesh)
    if not p.exists():
        res = {"schema": "fettle.verify.3mf/1", "path": str(p), "valid": False,
               "errors": [f"file not found: {p}"], "warnings": []}
        if args.json:
            print(json.dumps(res, indent=2, sort_keys=True))
        else:
            print(f"error: file not found: {p}", file=sys.stderr)
        return 2
    try:
        res, _ = validate_3mf(p, strict_opc=args.strict_opc,
                              max_uncompressed_mb=args.max_uncompressed_mb,
                              max_ratio=args.max_ratio)
    except Exception as exc:  # never traceback on hostile input
        res = {"schema": "fettle.verify.3mf/1", "path": str(p), "valid": False,
               "errors": [f"unhandled validator error: {type(exc).__name__}: {exc}"],
               "warnings": []}
    if args.json:
        print(json.dumps(res, indent=2, sort_keys=True))
    else:
        print(f"file: {res['path']}")
        print(f"valid: {res['valid']}  strict_opc: {res.get('strict_opc')}")
        print(f"unit: {res.get('unit')}  objects: {res.get('object_count')} "
              f"(meshes {res.get('object_mesh_count')}, triangles {res.get('object_triangle_count')})")
        print(f"build items: {res.get('build_item_count')}  "
              f"instanced triangles: {res.get('build_triangle_count')}")
        for bi in res.get("build_items", []):
            print(f"  build item objectid={bi.get('objectid')} "
                  f"transform={bi.get('transform')!r} tris={bi.get('resolved_triangles')}")
        col = res.get("colors", {})
        print(f"colors: basematerials={len(col.get('basematerials', []))} "
              f"colorgroups={len(col.get('colorgroups', []))} "
              f"pid_usage={col.get('pid_usage')}")
        if res.get("ignored_parts"):
            print("ignored parts:", [x["name"] for x in res["ignored_parts"]])
        for e in res.get("errors", []):
            print(f"ERROR: {e}")
        for w in res.get("warnings", []):
            print(f"WARN: {w}")
    if res.get("errors") and res.get("valid") is False:
        return 1
    return 0 if res.get("valid") else 1


if __name__ == "__main__":
    sys.exit(main())
