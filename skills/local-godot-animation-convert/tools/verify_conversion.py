#!/usr/bin/env python3
"""Independent key-level verifier for the modapp animation conversion.

Re-parses the Godot sources with godot_text only (none of the
converter's channel code) and re-derives, per converted clip, the
expected channel identities and (frame, value) key maps from the
conversion law in RECORD-C P1. Compares them against the frozen
clips byte-content (parsed back as JSON). Also re-derives cubic /
eased / bezier tangents and the SpriteFrames exposure cells.

Usage: verify_conversion.py <pck_root> <out_root>
Exit 0 iff every check passes.
"""

from __future__ import annotations

import json
import math
import os
import sys
from fractions import Fraction

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from godot_text import Num, Ref, parse_godot_text

TOL = 1e-9


def frac(num) -> Fraction:
    raw = getattr(num, "raw", None)
    return Fraction(raw) if raw is not None else Fraction(float(num))


def f32(fr: Fraction) -> Fraction:
    import struct
    return Fraction(struct.unpack("f", struct.pack("f", float(fr)))[0])


def as_list(v):
    if isinstance(v, list):
        return v
    if (isinstance(v, Ref) and v.kind.startswith("ctor:Packed")
            and v.kind.endswith("Array")):
        return list(v.data)
    return []


def ctor(v, name):
    if isinstance(v, Ref) and v.kind == f"ctor:{name}":
        return list(v.data)
    return None


def name_str(key):
    if isinstance(key, Ref) and key.kind == "strname":
        return str(key.data)
    if isinstance(key, str) and key.startswith("@strname:"):
        return key[len("@strname:"):]
    return str(key)


class SF:
    def __init__(self, root, rel):
        self.rel = rel
        with open(os.path.join(root, rel), encoding="utf-8") as fh:
            self.gf = parse_godot_text(fh.read())
        self.subs = self.gf.sub_resources
        self.root = self.gf.resource_section
        self.header_type = None
        for sec in self.gf.sections:
            if sec.kind in ("gd_scene", "gd_resource"):
                self.header_type = sec.attrs.get("type")
        self.ext_paths = {}
        for sec in self.gf.sections:
            if sec.kind == "ext_resource" and "id" in sec.attrs:
                self.ext_paths[str(sec.attrs["id"])] = sec.attrs.get("path", "")

    def anim_by_lib_name(self):
        """(library key, animation name) -> animation props.

        Library keys mirror the converter: "@root" for a root
        AnimationLibrary, else the library's sub-resource id.
        Keying by name alone is wrong: one file routinely holds
        several libraries whose animations share names (RESET).
        """
        out = {}
        libs = []
        if self.root is not None and self.header_type == "AnimationLibrary":
            libs.append(("@root", self.root.props.get("_data", {})))
        for sid, sec in self.subs.items():
            if sec.attrs.get("type") == "AnimationLibrary":
                libs.append((str(sid), sec.props.get("_data", {})))
        for lib_key, data in libs:
            if isinstance(data, dict):
                for nm, ref in data.items():
                    if isinstance(ref, Ref) and ref.kind == "sub":
                        sub = self.subs.get(str(ref.data))
                        if sub is not None:
                            out[(lib_key, name_str(nm))] = sub.props
        return out

    def sprite_by_sub_name(self):
        """(sub_id, animation name) -> SpriteFrames animation entry.

        One file can hold several SpriteFrames resources whose
        animations share names; keying by name alone conflates
        them.
        """
        out = {}
        secs = [(str(sid), sec.props) for sid, sec in self.subs.items()
                if sec.attrs.get("type") == "SpriteFrames"]
        if self.root is not None and self.header_type == "SpriteFrames":
            secs.append(("@root", self.root.props))
        for sid, props in secs:
            for entry in props.get("animations", []) or []:
                if isinstance(entry, dict):
                    out[(sid, name_str(entry.get("name", "default")))] = entry
        return out


def tracks_of(props):
    idxs = sorted({int(k.split("/")[1]) for k in props
                   if k.startswith("tracks/")
                   and k.split("/")[1].isdigit()})
    for i in idxs:
        pre = f"tracks/{i}/"
        path_ref = props.get(pre + "path")
        path = (str(path_ref.data) if isinstance(path_ref, Ref)
                else str(path_ref or ""))
        keys = props.get(pre + "keys")
        yield {
            "type": str(props.get(pre + "type", "value")),
            "path": path,
            "interp": int(props.get(pre + "interp", 1)),
            "enabled": bool(props.get(pre + "enabled", True)),
            "keys": keys if isinstance(keys, dict) else {},
        }


def close(a, b):
    if isinstance(a, list) and isinstance(b, list):
        return len(a) == len(b) and all(close(x, y) for x, y in zip(a, b))
    if isinstance(a, (int, float)) and isinstance(b, (int, float)):
        return abs(float(a) - float(b)) <= TOL
    return a == b


def ease_derivs(p: float):
    """Endpoint derivative multipliers of Godot's Math::ease,
    as multiples of the segment secant: p > 1 -> (0, p);
    0 < p < 1 -> (1/p, 0); p < -1 -> (0, 0); -1 < p < 0 ->
    (-p, -p) (midpoint-slope approximation for the out-in
    form, whose endpoint derivatives are infinite)."""
    if p > 1.0:
        return 0.0, p
    if 0.0 < p < 1.0:
        return 1.0 / p, 0.0
    if p < -1.0:
        return 0.0, 0.0
    return -p, -p


def expected_channels(props, sf, rate, tier=1):
    """Re-derive expected channels: {(kind,name,prop): {frame: value}}.

    Also returns (n_events, n_disabled, n_composite, tangents) where
    tangents maps (ident, frame) -> {"in":..,"out":..} for cubic keys.
    At rate tier 3 the effective key times are the stored float32
    values of the printed literals.
    """
    chans: dict = {}
    tangents: dict = {}
    n_events = n_disabled = n_composite = 0
    trs = list(tracks_of(props))
    # Negative-time re-basing (law v2 addendum): the clip's frames
    # are shifted by -min(key time) over the convertible tracks,
    # in the tier's time basis. Derived here from the source with
    # the same classification conditions as the emit pass below.
    basis_times: list[Fraction] = []
    for tr in trs:
        if tr["type"] in ("method", "animation") or not tr["enabled"]:
            continue
        if tr["type"] == "bezier":
            ts0 = [frac(t) for t in as_list(tr["keys"].get("times", []))]
            if ts0 and as_list(tr["keys"].get("points", [])):
                basis_times.extend(ts0)
            continue
        if tr["type"] != "value":
            continue
        vals0 = tr["keys"].get("values", [])
        if not isinstance(vals0, list) or not vals0:
            continue
        v0 = vals0[0]
        if (ctor(v0, "Vector2") is not None
                or ctor(v0, "Color") is not None
                or ctor(v0, "Rect2") is not None
                or isinstance(v0, (Num, bool)) or isinstance(v0, str)
                or (isinstance(v0, Ref) and v0.kind in ("strname", "ext"))):
            basis_times.extend(
                frac(t) for t in as_list(tr["keys"].get("times", [])))
    if tier == 3:
        basis_times = [f32(t) for t in basis_times]
    shift = -min(basis_times) if basis_times and min(basis_times) < 0 \
        else Fraction(0)
    for tr in trs:
        if tr["type"] in ("method", "animation"):
            n_events += len(as_list(tr["keys"].get("times", [])))
            continue
        if not tr["enabled"]:
            n_disabled += 1
            continue
        node, prop = (tr["path"].split(":", 1) + [""])[:2] \
            if ":" in tr["path"] else (tr["path"], "")
        full = tr["path"]
        if tr["type"] == "bezier":
            times = [frac(t) for t in as_list(tr["keys"].get("times", []))]
            if tier == 3:
                times = [f32(t) for t in times]
            if not times:
                n_composite += 1
                continue
            flat = [float(x) for x in as_list(tr["keys"].get("points", []))]
            pts = [tuple(flat[i:i + 5]) for i in range(0, len(flat) - 4, 5)]
            vals = [p[0] for p in pts]
            ident = ("parameter", full, "value")
            m = chans.setdefault(ident, {})
            ts = [float(t) for t in times]
            for i, (t, v) in enumerate(zip(times, vals)):
                m[int(round((t + shift) * rate))] = v
                tg = {}
                if pts[i][3] != 0:
                    tg["out"] = (pts[i][4] / pts[i][3]) / rate
                if pts[i][1] != 0:
                    tg["in"] = (pts[i][2] / pts[i][1]) / rate
                if tg:
                    tangents[(ident, int(round((t + shift) * rate)))] = tg
            continue
        if tr["type"] != "value":
            n_composite += 1
            continue
        times = [frac(t) for t in as_list(tr["keys"].get("times", []))]
        if tier == 3:
            times = [f32(t) for t in times]
        trans = [float(t) for t in as_list(tr["keys"].get("transitions", []))]
        while len(trans) < len(times):
            trans.append(1.0)
        values = tr["keys"].get("values", [])
        if not isinstance(values, list) or not values:
            n_composite += 1
            continue
        v0 = values[0]
        blueprints = None
        a2 = ctor(v0, "Vector2")
        if prop == "position" and a2 is not None:
            blueprints = [("joint", node, "translation",
                           [[float(ctor(v, "Vector2")[0]),
                             float(ctor(v, "Vector2")[1]), 0.0]
                            for v in values])]
        elif prop == "scale" and a2 is not None:
            blueprints = [("joint", node, "scale",
                           [[float(ctor(v, "Vector2")[0]),
                             float(ctor(v, "Vector2")[1]), 1.0]
                            for v in values])]
        elif prop == "rotation" and isinstance(v0, Num):
            blueprints = [("joint", node, "rotation",
                           [[0.0, 0.0, math.sin(float(v) / 2),
                             math.cos(float(v) / 2)] for v in values])]
        elif ctor(v0, "Color") is not None:
            blueprints = [("parameter", f"{full}:{s}", "value",
                           [float(ctor(v, "Color")[i]) for v in values])
                          for i, s in enumerate("rgba")]
        elif a2 is not None:
            blueprints = [("parameter", f"{full}:x", "value",
                           [float(ctor(v, "Vector2")[0]) for v in values]),
                          ("parameter", f"{full}:y", "value",
                           [float(ctor(v, "Vector2")[1]) for v in values])]
        elif ctor(v0, "Rect2") is not None:
            def rect(v):
                args = ctor(v, "Rect2")
                if len(args) == 4:
                    return [float(x) for x in args]
                p = ctor(args[0], "Vector2")
                s = ctor(args[1], "Vector2")
                return [float(p[0]), float(p[1]), float(s[0]), float(s[1])]
            blueprints = [("parameter", f"{full}:{nm}", "value",
                           [rect(v)[i] for v in values])
                          for i, nm in enumerate(
                              ("position.x", "position.y",
                               "size.x", "size.y"))]
        elif isinstance(v0, (Num, bool)):
            blueprints = [("parameter", full, "value",
                           [float(1.0 if v else 0.0) if isinstance(v, bool)
                            else float(v) for v in values])]
        elif isinstance(v0, str) or (isinstance(v0, Ref)
                                     and v0.kind == "strname"):
            blueprints = [("part_set", full, "set",
                           [str(v.data) if isinstance(v, Ref) else str(v)
                            for v in values])]
        elif isinstance(v0, Ref) and v0.kind == "ext":
            blueprints = [("part_set", full, "set",
                           [sf.ext_paths.get(str(v.data), "")
                            for v in values])]
        if blueprints is None:
            n_composite += 1
            continue
        ts = [float(t) for t in times]
        frames = [int(round((t + shift) * rate)) for t in times]
        update = tr["keys"].get("update", 0)
        update = int(update) if isinstance(update, Num) else 0
        for kind, nm, pp, vals in blueprints:
            ident = (kind, nm, pp)
            m = chans.setdefault(ident, {})
            for f, v in zip(frames, vals):
                m[f] = v
            # Tangents for cubic-interp tracks (Catmull-Rom) and
            # eased segments on linear tracks.
            if update != 1 and tr["interp"] == 2 and len(vals) > 1:
                is_rot = (kind, pp) == ("joint", "rotation")
                for i in range(len(vals)):
                    lo = max(i - 1, 0)
                    hi = min(i + 1, len(vals) - 1)
                    dt = ts[hi] - ts[lo]
                    if dt == 0:
                        continue
                    if is_rot:
                        thetas = [float(x) for x in values]
                        w = (thetas[hi] - thetas[lo]) / dt
                        half = thetas[i] / 2
                        k = 0.5 * w / rate
                        tg = [0.0, 0.0, k * math.cos(half),
                              -k * math.sin(half)]
                    elif isinstance(vals[0], list):
                        tg = [(vals[hi][j] - vals[lo][j]) / dt / rate
                              for j in range(len(vals[0]))]
                    else:
                        tg = (vals[hi] - vals[lo]) / dt / rate
                    tangents[(ident, frames[i])] = {"in": tg, "out": tg}
            elif update != 1 and tr["interp"] == 1 and len(vals) > 1:
                is_rot = (kind, pp) == ("joint", "rotation")
                for i in range(len(vals) - 1):
                    p = trans[i]
                    if p in (0.0, -1.0, 1.0):
                        continue  # step / exactly linear / linear
                    dt = ts[i + 1] - ts[i]
                    if dt == 0:
                        continue
                    d0, d1 = ease_derivs(p)
                    if is_rot:
                        thetas = [float(x) for x in values]
                        sec_th = (thetas[i + 1] - thetas[i]) / dt / rate

                        def qt(w, th):
                            k = 0.5 * w
                            return [0.0, 0.0, k * math.cos(th / 2),
                                    -k * math.sin(th / 2)]
                        start = qt(sec_th * d0, thetas[i])
                        end = qt(sec_th * d1, thetas[i + 1])
                    elif isinstance(vals[0], list):
                        sec = [(vals[i + 1][j] - vals[i][j]) / dt / rate
                               for j in range(len(vals[0]))]
                        start = [s * d0 for s in sec]
                        end = [s * d1 for s in sec]
                    else:
                        sec = (vals[i + 1] - vals[i]) / dt / rate
                        start = sec * d0
                        end = sec * d1
                    tangents.setdefault((ident, frames[i]), {})["out"] = start
                    tangents.setdefault((ident, frames[i + 1]),
                                        {})["in"] = end
    return chans, n_events, n_disabled, n_composite, tangents


def main(argv):
    pck_root, out_root = argv[1], argv[2]
    index = json.load(open(os.path.join(out_root, "index.json")))
    problems = []
    n_clips = n_channels = n_keys = 0
    sf_cache: dict[str, SF] = {}

    def get_sf(rel):
        if rel not in sf_cache:
            sf_cache[rel] = SF(pck_root, rel)
        return sf_cache[rel]

    for entry in index["clips"]:
        n_clips += 1
        sf = get_sf(entry["source_file"])
        clip = json.load(open(os.path.join(out_root, entry["clip"])))
        rate = clip["rate"]["num"] // clip["rate"]["den"] \
            if clip["rate"]["den"] == 1 else None
        if rate is None:
            # Sprite lcm rates are integers by construction; a
            # fractional rate is out of this verifier's scope.
            problems.append(f"{entry['clip']}: non-integer rate")
            continue
        sidecar = json.load(open(os.path.join(out_root, entry["sidecar"])))
        if entry["library"].startswith("sprites:"):
            exp_map = sf.sprite_by_sub_name()
            src = exp_map.get((entry["library"][len("sprites:"):],
                               entry["animation"]))
            if src is None:
                problems.append(f"{entry['clip']}: sprite source not found")
                continue
            speed = frac(src["speed"]) if isinstance(src.get("speed"), Num) \
                else Fraction(5)
            bounds = [Fraction(0)]
            assets = []
            for fr in src.get("frames", []):
                d = frac(fr["duration"]) if isinstance(fr.get("duration"), Num) \
                    else Fraction(1)
                bounds.append(bounds[-1] + d / speed)
                tex = fr.get("texture")
                if isinstance(tex, Ref) and tex.kind == "ext":
                    assets.append(sf.ext_paths.get(str(tex.data), ""))
                elif isinstance(tex, Ref) and tex.kind == "sub":
                    sub = sf.subs.get(str(tex.data))
                    if sub is not None and sub.attrs.get("type") == "AtlasTexture":
                        atlas = sub.props.get("atlas")
                        assets.append(sf.ext_paths.get(str(atlas.data), "")
                                      if isinstance(atlas, Ref) else "")
                    else:
                        assets.append("")
                else:
                    assets.append("")
            fb = [int(b * rate) for b in bounds]
            cells = []
            keys = {}
            for i, a in enumerate(assets):
                if fb[i + 1] == fb[i]:
                    continue
                cells.append({"asset": a, "start": fb[i], "end": fb[i + 1] - 1})
                keys[fb[i]] = a
            got_cells = clip["exposure"][0]["cells"]
            if got_cells != cells:
                problems.append(f"{entry['clip']}: exposure cells differ")
            got_keys = {k["frame"]: k["value"]
                        for k in clip["channels"][0]["keys"]}
            if got_keys != keys:
                problems.append(f"{entry['clip']}: part_set keys differ")
            continue
        anims = sf.anim_by_lib_name()
        props = anims.get((entry["library"], entry["animation"]))
        if props is None:
            problems.append(f"{entry['clip']}: source animation not found")
            continue
        exp, n_ev, n_dis, n_comp, exp_tan = expected_channels(
            props, sf, rate, tier=sidecar.get("rate_tier", 1))
        got = {}
        got_tan = {}
        for ch in clip["channels"]:
            t = ch["target"]
            ident = (t["kind"], t["name"], t["property"])
            got[ident] = {k["frame"]: k["value"] for k in ch["keys"]}
            for k in ch["keys"]:
                tg = {}
                if "in_tangent" in k:
                    tg["in"] = k["in_tangent"]
                if "out_tangent" in k:
                    tg["out"] = k["out_tangent"]
                if tg:
                    got_tan[(ident, k["frame"])] = tg
            n_channels += 1
            n_keys += len(ch["keys"])
        if set(got) != set(exp):
            problems.append(
                f"{entry['clip']}: channel identity sets differ: "
                f"missing {sorted(set(exp) - set(got))[:3]} "
                f"extra {sorted(set(got) - set(exp))[:3]}")
            continue
        bad = 0
        for ident in exp:
            if set(got[ident]) != set(exp[ident]):
                problems.append(f"{entry['clip']}: {ident} frame sets differ")
                bad += 1
                continue
            for f, v in exp[ident].items():
                if not close(got[ident][f], v):
                    problems.append(
                        f"{entry['clip']}: {ident} frame {f} value differs")
                    bad += 1
                    break
        if bad:
            continue
        downgraded = {(tuple(d["channel"]), d["segment_start_frame"])
                      for d in sidecar.get("downgraded_segments", [])}
        for (ident, f), tg in exp_tan.items():
            g = got_tan.get((ident, f), {})
            frames_sorted = sorted(exp[ident])
            ki = frames_sorted.index(f)
            for side in ("in", "out"):
                if side == "in" and f == frames_sorted[0]:
                    continue  # first key carries no in tangent
                if side == "out" and f == frames_sorted[-1]:
                    continue  # last key carries no out tangent
                seg_start = f if side == "out" else frames_sorted[ki - 1]
                if (ident, seg_start) in downgraded:
                    continue  # segment downgraded to linear by the law
                if side in tg and not close(g.get(side), tg[side]):
                    problems.append(
                        f"{entry['clip']}: {ident} frame {f} {side} "
                        "tangent differs")
        if len(sidecar["events"]) != n_ev:
            problems.append(f"{entry['clip']}: sidecar event count "
                            f"{len(sidecar['events'])} != source {n_ev}")
        if len(sidecar["disabled_tracks"]) != n_dis:
            problems.append(f"{entry['clip']}: sidecar disabled count "
                            f"{len(sidecar['disabled_tracks'])} != source {n_dis}")
        if len(sidecar["composite_tracks"]) != n_comp:
            problems.append(f"{entry['clip']}: sidecar composite count "
                            f"{len(sidecar['composite_tracks'])} != source {n_comp}")
    print(f"clips verified: {n_clips}, channels: {n_channels}, "
          f"keys: {n_keys}, problems: {len(problems)}")
    for p in problems[:25]:
        print("PROBLEM", p)
    print("VERIFY " + ("PASS" if not problems else "FAIL"))
    return 0 if not problems else 1


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
