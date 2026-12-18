# anim_census.py — structural census of every animation artefact in a
# Godot extraction tree (Modification App, modapp-animation-rung-20261217).
# Stdlib only. Emits census.json and prints a summary. Route A of the
# lane's two-route census (route B: rg counts + scene-census.json).
from __future__ import annotations

import json
import os
import re
import sys
from collections import Counter
from fractions import Fraction

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from godot_text import Num, Ref, parse_godot_text, to_jsonable  # noqa: E402


def kind_of(v) -> str:
    if isinstance(v, bool):
        return "bool"
    if isinstance(v, (Num, int, float)):
        return "number"
    if isinstance(v, str):
        return "string"
    if isinstance(v, Ref):
        if v.kind.startswith("ctor:"):
            return v.kind
        return "ref:" + v.kind
    if isinstance(v, list):
        return "array"
    if isinstance(v, dict):
        return "dict"
    if v is None:
        return "null"
    return type(v).__name__


def packed_floats(v):
    """Return the float list of a PackedFloat32Array ctor Ref, else None."""
    if isinstance(v, Ref) and v.kind == "ctor:PackedFloat32Array":
        return list(v.data)
    if isinstance(v, list):
        return list(v)
    return None


def node_full_path(attrs: dict) -> str:
    name = str(attrs.get("name", ""))
    parent = attrs.get("parent")
    if parent is None:
        return name
    parent = str(parent)
    if parent == ".":
        return name
    return parent + "/" + name


def split_track_path(raw: str) -> tuple[str, str]:
    if ":" in raw:
        node, prop = raw.split(":", 1)
        return node, prop
    return raw, ""


def census_track(props: dict, idx: int, time_sink: list) -> dict:
    pre = f"tracks/{idx}/"
    t = {
        "index": idx,
        "type": props.get(pre + "type"),
        "enabled": props.get(pre + "enabled"),
        "interp": props.get(pre + "interp"),
        "loop_wrap": props.get(pre + "loop_wrap"),
    }
    path = props.get(pre + "path")
    if isinstance(path, Ref) and path.kind == "nodepath":
        t["path"] = path.data
        node, prop = split_track_path(str(path.data))
        t["node"] = node
        t["property"] = prop
    keys = props.get(pre + "keys")
    if isinstance(keys, dict):
        times = packed_floats(keys.get("times"))
        if times is not None:
            t["key_count"] = len(times)
            t["times"] = [float(x) for x in times]
            for x in times:
                if isinstance(x, Num):
                    time_sink.append(x.raw)
        if "update" in keys:
            t["update"] = keys["update"]
        trans = packed_floats(keys.get("transitions"))
        if trans is not None:
            t["transitions_non_one"] = sum(1 for x in trans if float(x) != 1.0)
        values = keys.get("values")
        if isinstance(values, list):
            t["value_kinds"] = [kind_of(v) for v in values]
            t["values"] = to_jsonable(values)
        points = packed_floats(keys.get("points"))
        if points is not None:
            t["bezier_points"] = len(points) // 5
            t["bezier_floats"] = len(points)
            t["points"] = [float(x) for x in points]
    else:
        t["key_count"] = 0
    return t


def census_animation(props: dict, time_sink: list) -> dict:
    anim: dict = {}
    length = props.get("length")
    if isinstance(length, Num):
        anim["length"] = float(length)
        time_sink.append(length.raw)
    elif length is not None:
        anim["length"] = to_jsonable(length)
    anim["loop_mode"] = props.get("loop_mode", 0)
    anim["step"] = to_jsonable(props.get("step"))
    idxs = sorted(
        {int(k.split("/")[1]) for k in props if k.startswith("tracks/") and k.split("/")[1].isdigit()}
    )
    anim["tracks"] = [census_track(props, i, time_sink) for i in idxs]
    return anim


def main() -> int:
    pck_root = sys.argv[1]
    out_path = sys.argv[2]
    census: dict = {
        "root": pck_root,
        "files": {"parsed": 0, "failed": []},
        "animations": [],
        "libraries": [],
        "sprite_frames": [],
        "animation_nodes": [],
        "players": [],
        "trees": [],
        "skeletons": [],
        "bones": [],
        "animated_sprites": [],
        "node_type_counts": {},
        "time_literals": {"count": 0, "decimal_places": {}, "denominators": {}},
        "track_property_histogram": {},
    }
    time_sink: list[str] = []
    node_counter: Counter = Counter()
    prop_hist: Counter = Counter()

    files = []
    for dirpath, _dirnames, filenames in os.walk(pck_root):
        for fn in sorted(filenames):
            if fn.endswith((".tscn", ".tres", ".res")):
                files.append(os.path.join(dirpath, fn))
    files.sort()

    for fpath in files:
        rel = os.path.relpath(fpath, pck_root)
        try:
            with open(fpath, "rb") as fh:
                raw = fh.read()
            if raw[:4] == b"RSRC":
                raise ValueError("binary resource (RSRC magic)")
            gf = parse_godot_text(raw.decode("utf-8"))
        except Exception as exc:  # census records, never skips silently
            census["files"]["failed"].append({"file": rel, "error": f"{type(exc).__name__}: {exc}"})
            continue
        census["files"]["parsed"] += 1
        subs = gf.sub_resources
        exts = gf.ext_resources

        def resolve_ext(ref):
            if isinstance(ref, Ref) and ref.kind == "ext":
                attrs = exts.get(str(ref.data), {})
                return {"type": attrs.get("type"), "path": attrs.get("path")}
            return None

        # Root resource type (.tres whose [resource] is the artefact).
        root_sec = gf.resource_section
        header_type = None
        for s in gf.sections:
            if s.kind in ("gd_resource", "gd_scene"):
                header_type = s.attrs.get("type")
        if root_sec is not None and header_type == "Animation":
            a = census_animation(root_sec.props, time_sink)
            a.update({"file": rel, "id": "@root", "library_names": []})
            census["animations"].append(a)
        if root_sec is not None and header_type == "SpriteFrames":
            census["sprite_frames"].append(
                {"file": rel, "id": "@root", "animations": sprite_anims(root_sec.props, exts)}
            )

        # Animation libraries first (name resolution for animations).
        lib_names: dict[str, list[str]] = {}
        if root_sec is not None and header_type == "AnimationLibrary":
            data = root_sec.props.get("_data", {})
            entry = {"file": rel, "id": "@root", "data": {}}
            if isinstance(data, dict):
                for name, ref in data.items():
                    if isinstance(ref, Ref) and ref.kind == "sub":
                        entry["data"][str(name)] = str(ref.data)
                        lib_names.setdefault(str(ref.data), []).append(str(name))
            census["libraries"].append(entry)
        for sid, sec in subs.items():
            if sec.attrs.get("type") == "AnimationLibrary":
                data = sec.props.get("_data", {})
                entry = {"file": rel, "id": sid, "data": {}}
                if isinstance(data, dict):
                    for name, ref in data.items():
                        if isinstance(ref, Ref) and ref.kind == "sub":
                            entry["data"][str(name)] = str(ref.data)
                            lib_names.setdefault(str(ref.data), []).append(str(name))
                census["libraries"].append(entry)

        for sid, sec in subs.items():
            stype = sec.attrs.get("type")
            if stype == "Animation":
                a = census_animation(sec.props, time_sink)
                a.update({"file": rel, "id": sid, "library_names": lib_names.get(sid, [])})
                census["animations"].append(a)
                for tr in a["tracks"]:
                    if "property" in tr:
                        prop_hist[f"{tr['type']}|{tr['property']}"] += 1
            elif stype == "SpriteFrames":
                census["sprite_frames"].append(
                    {"file": rel, "id": sid, "animations": sprite_anims(sec.props, exts)}
                )
            elif isinstance(stype, str) and stype.startswith("AnimationNode"):
                census["animation_nodes"].append(
                    {"file": rel, "id": sid, "type": stype, "detail": anim_node_detail(stype, sec.props)}
                )

        for sec in gf.nodes:
            ntype = sec.attrs.get("type")
            if ntype:
                node_counter[str(ntype)] += 1
            path = node_full_path(sec.attrs)
            props = sec.props
            if ntype == "AnimationPlayer":
                libs = {}
                raw_libs = props.get("libraries")
                if isinstance(raw_libs, dict):
                    for lname, ref in raw_libs.items():
                        if isinstance(ref, Ref) and ref.kind == "sub":
                            libs[str(lname)] = {"sub": str(ref.data)}
                        elif isinstance(ref, Ref) and ref.kind == "ext":
                            libs[str(lname)] = {"ext": resolve_ext(ref)}
                census["players"].append(
                    {
                        "file": rel,
                        "node": path,
                        "libraries": libs,
                        "autoplay": to_jsonable(props.get("autoplay")),
                        "root_node": to_jsonable(props.get("root_node")),
                    }
                )
            elif ntype == "AnimationTree":
                root_ref = props.get("tree_root")
                root_type = None
                if isinstance(root_ref, Ref) and root_ref.kind == "sub":
                    rsec = subs.get(str(root_ref.data))
                    root_type = rsec.attrs.get("type") if rsec else None
                elif isinstance(root_ref, Ref) and root_ref.kind == "ext":
                    root_type = (resolve_ext(root_ref) or {}).get("type")
                census["trees"].append(
                    {
                        "file": rel,
                        "node": path,
                        "root_type": root_type,
                        "anim_player": to_jsonable(props.get("anim_player")),
                        "param_props": sorted(k for k in props if k.startswith("parameters/")),
                    }
                )
            elif ntype == "Skeleton2D":
                census["skeletons"].append({"file": rel, "node": path})
            elif ntype == "Bone2D":
                census["bones"].append(
                    {
                        "file": rel,
                        "node": path,
                        "rest": to_jsonable(props.get("rest")),
                        "prop_keys": sorted(props.keys()),
                    }
                )
            elif ntype == "AnimatedSprite2D":
                frames_ref = props.get("sprite_frames")
                ref_desc = None
                if isinstance(frames_ref, Ref) and frames_ref.kind == "sub":
                    ref_desc = {"sub": str(frames_ref.data)}
                elif isinstance(frames_ref, Ref) and frames_ref.kind == "ext":
                    ref_desc = {"ext": resolve_ext(frames_ref)}
                census["animated_sprites"].append(
                    {
                        "file": rel,
                        "node": path,
                        "frames_ref": ref_desc,
                        "animation": to_jsonable(props.get("animation")),
                        "autoplay": to_jsonable(props.get("autoplay")),
                    }
                )

    census["node_type_counts"] = dict(node_counter)
    census["track_property_histogram"] = dict(prop_hist)
    dec_places: Counter = Counter()
    denoms: Counter = Counter()
    for raw in time_sink:
        census["time_literals"]["count"] += 1
        if "." in raw:
            dec_places[len(raw.split(".")[1].rstrip("0"))] += 1
        else:
            dec_places[0] += 1
        try:
            denoms[Fraction(raw).denominator] += 1
        except (ValueError, ZeroDivisionError):
            denoms["unparsed"] += 1
    census["time_literals"]["decimal_places"] = {str(k): v for k, v in sorted(dec_places.items())}
    census["time_literals"]["denominators"] = {str(k): v for k, v in sorted(denoms.items(), key=lambda kv: str(kv[0]))}

    totals = {
        "animations": len(census["animations"]),
        "animation_tracks": sum(len(a["tracks"]) for a in census["animations"]),
        "animation_keys": sum(t.get("key_count", 0) for a in census["animations"] for t in a["tracks"]),
        "libraries": len(census["libraries"]),
        "sprite_frames": len(census["sprite_frames"]),
        "sprite_animations": sum(len(s["animations"]) for s in census["sprite_frames"]),
        "animation_nodes": len(census["animation_nodes"]),
        "players": len(census["players"]),
        "trees": len(census["trees"]),
        "skeletons": len(census["skeletons"]),
        "bones": len(census["bones"]),
        "animated_sprites": len(census["animated_sprites"]),
    }
    census["totals"] = totals
    with open(out_path, "w", encoding="utf-8") as fh:
        json.dump(census, fh, indent=1, sort_keys=True)
    print(json.dumps(totals, indent=1, sort_keys=True))
    print("parse failures:", len(census["files"]["failed"]))
    for f in census["files"]["failed"]:
        print("  FAIL", f["file"], f["error"][:120])
    return 0


def sprite_anims(props: dict, exts: dict) -> list:
    out = []
    anims = props.get("animations")
    if isinstance(anims, list):
        for a in anims:
            if not isinstance(a, dict):
                continue
            frames = []
            for fr in a.get("frames", []) or []:
                if isinstance(fr, dict):
                    tex = fr.get("texture")
                    tex_path = None
                    if isinstance(tex, Ref) and tex.kind == "ext":
                        tex_path = exts.get(str(tex.data), {}).get("path")
                    frames.append({"duration": to_jsonable(fr.get("duration")), "texture": tex_path})
            out.append(
                {
                    "name": to_jsonable(a.get("name")),
                    "loop": a.get("loop"),
                    "speed": to_jsonable(a.get("speed")),
                    "frames": frames,
                }
            )
    return out


def anim_node_detail(stype: str, props: dict) -> dict:
    detail: dict = {"prop_keys": sorted(props.keys())}
    if stype == "AnimationNodeStateMachine":
        states = props.get("states")
        if isinstance(states, dict):
            detail["states"] = sorted(str(k) for k in states.keys())
        trans = props.get("transitions")
        if isinstance(trans, list):
            detail["transitions"] = len(trans)
    if "blend_point" in str(props.keys()):
        detail["blend_points"] = sum(1 for k in props if "/pos" in k)
    return detail


if __name__ == "__main__":
    raise SystemExit(main())
