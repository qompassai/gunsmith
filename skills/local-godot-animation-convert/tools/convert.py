#!/usr/bin/env python3
"""Godot animation extraction -> torogao-motion-clip/2 converter.

Implements the conversion law stated in RECORD-C (lane
modapp-animation-rung-20261217) P1: rate law over the closed rate
set with a 1e-4-frame snap tolerance, the channel law per value
class, Catmull-Rom finite-difference tangents for cubic tracks,
power-curve endpoint tangents for eased linear segments, bezier
handles carried as tangents, method/animation tracks and
disabled/composite tracks preserved in per-clip sidecars,
SpriteFrames carried as part_set channels plus an exposure
section. Freezing goes through torogao-format's own
motion-clip-check --freeze; nothing here writes a freeze block.

Usage:
  convert.py <pck_root> <out_root> <motion-clip-check> [work_root]
  convert.py --sentinel <motion-clip-check> <scratch_root>
"""

from __future__ import annotations

import hashlib
import json
import math
import os
import subprocess
import sys
from fractions import Fraction

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from godot_text import Num, Ref, parse_godot_text, to_jsonable

SESSION = "modapp-animation-rung-20261217"
COMPILER = "modapp-animation-rung-20261217"
BAND = "tier2-1e-6"
RATE_SET = [60, 120, 240, 1000, 3600, 10000, 60000]
SNAP_TOL = Fraction(1, 10000)  # frames
CLIP_FORMAT = "torogao-motion-clip/2"


def frac_of(num) -> Fraction:
    """Exact fraction of a parsed numeric literal's printed form."""
    raw = getattr(num, "raw", None)
    if raw is not None:
        return Fraction(raw)
    return Fraction(float(num)).limit_denominator(10**12)


def is_num(v) -> bool:
    return isinstance(v, Num)


def as_ctor(v, name):
    """Return the argument list if v is the named constructor."""
    if isinstance(v, Ref) and v.kind == f"ctor:{name}":
        return list(v.data)
    return None


def vec2_of(v):
    args = as_ctor(v, "Vector2")
    if args is not None and len(args) == 2 and all(is_num(a) for a in args):
        return (float(args[0]), float(args[1]))
    return None


def color_of(v):
    args = as_ctor(v, "Color")
    if args is not None and len(args) in (3, 4) and all(is_num(a) for a in args):
        vals = [float(a) for a in args]
        if len(vals) == 3:
            vals.append(1.0)
        return tuple(vals)
    return None


def rect2_of(v):
    args = as_ctor(v, "Rect2")
    if args is None:
        return None
    if len(args) == 4 and all(is_num(a) for a in args):
        return tuple(float(a) for a in args)
    if len(args) == 2:
        p = vec2_of(args[0])
        s = vec2_of(args[1])
        if p is not None and s is not None:
            return (p[0], p[1], s[0], s[1])
    return None


def kind_of(v) -> str:
    if isinstance(v, bool):
        return "bool"
    if is_num(v):
        return "number"
    if isinstance(v, str):
        return "string"
    if isinstance(v, Ref):
        return v.kind
    if isinstance(v, dict):
        return "dict"
    if isinstance(v, list):
        return "list"
    if v is None:
        return "null"
    return type(v).__name__


def split_track_path(path: str):
    """Split a Godot track path into (node, property).

    The property is everything after the first ':' and may itself
    contain ':' and '/' (component forms, shader parameters).
    """
    if ":" in path:
        node, prop = path.split(":", 1)
        return node, prop
    return path, ""


# ----------------------------------------------------------------
# Source model
# ----------------------------------------------------------------


class SourceFile:
    def __init__(self, root: str, rel: str):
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
        self.nodes = []  # (path, type, props)
        for sec in self.gf.sections:
            if sec.kind != "node":
                continue
            name = sec.attrs.get("name", "")
            parent = sec.attrs.get("parent", "")
            if parent in ("", "."):
                path = name
            else:
                path = parent.rstrip("/") + "/" + name if parent != "." else name
                if parent == ".":
                    path = name
            self.nodes.append((path, sec.attrs.get("type", ""), sec.props))

    def node_path(self, sec) -> str:
        name = sec.attrs.get("name", "")
        parent = sec.attrs.get("parent", "")
        if parent in ("", "."):
            return name
        return parent.rstrip("/") + "/" + name

    def libraries(self):
        """Yield (lib_key, {anim_name: sub_id}) for sub + root libraries."""
        out = []
        if self.root is not None and self.header_type == "AnimationLibrary":
            data = self.root.props.get("_data", {})
            m = {}
            if isinstance(data, dict):
                for name, ref in data.items():
                    if isinstance(ref, Ref) and ref.kind == "sub":
                        m[name_str(name)] = str(ref.data)
            out.append(("@root", m))
        for sid, sec in self.subs.items():
            if sec.attrs.get("type") == "AnimationLibrary":
                data = sec.props.get("_data", {})
                m = {}
                if isinstance(data, dict):
                    for name, ref in data.items():
                        if isinstance(ref, Ref) and ref.kind == "sub":
                            m[name_str(name)] = str(ref.data)
                out.append((str(sid), m))
        return out

    def animation_names(self):
        """sub_id -> [library animation names]."""
        names: dict[str, list[str]] = {}
        for _lib, m in self.libraries():
            for name, sid in m.items():
                names.setdefault(sid, []).append(name)
        return names

    def animations(self):
        """Yield (sub_id, props) for Animation sub-resources + root."""
        for sid, sec in self.subs.items():
            if sec.attrs.get("type") == "Animation":
                yield str(sid), sec.props
        if self.root is not None and self.header_type == "Animation":
            yield "@root", self.root.props

    def sprite_frames(self):
        for sid, sec in self.subs.items():
            if sec.attrs.get("type") == "SpriteFrames":
                yield str(sid), sec.props
        if self.root is not None and self.header_type == "SpriteFrames":
            yield "@root", self.root.props


def name_str(key) -> str:
    """A library _data key as the animation name string."""
    if isinstance(key, Ref) and key.kind == "strname":
        return str(key.data)
    if isinstance(key, str):
        if key.startswith("@strname:"):
            return key[len("@strname:"):]
        return key
    return str(key)


def track_list(props: dict):
    """Yield per-track dicts from an Animation resource's props."""
    idxs = sorted(
        {int(k.split("/")[1]) for k in props if k.startswith("tracks/") and k.split("/")[1].isdigit()}
    )
    for i in idxs:
        pre = f"tracks/{i}/"
        keys = props.get(pre + "keys")
        path_ref = props.get(pre + "path")
        path = ""
        if isinstance(path_ref, Ref) and path_ref.kind == "nodepath":
            path = str(path_ref.data)
        elif isinstance(path_ref, str):
            path = path_ref
        yield {
            "index": i,
            "type": str(props.get(pre + "type", "value")),
            "path": path,
            "interp": int(props.get(pre + "interp", 1)),
            "enabled": bool(props.get(pre + "enabled", True)),
            "loop_wrap": bool(props.get(pre + "loop_wrap", True)),
            "keys": keys if isinstance(keys, dict) else {},
        }


def as_list(v):
    """Unwrap a Packed*Array constructor or a plain list to a list."""
    if isinstance(v, list):
        return v
    if (isinstance(v, Ref) and v.kind.startswith("ctor:Packed")
            and v.kind.endswith("Array")):
        return list(v.data)
    return []


def key_series(track):
    """(times [Fraction], transitions [float], values) for a keyed track."""
    keys = track["keys"]
    times = [frac_of(t) for t in as_list(keys.get("times", []))]
    transitions = [float(t) for t in as_list(keys.get("transitions", []))]
    while len(transitions) < len(times):
        transitions.append(1.0)
    values = keys.get("values", [])
    return times, transitions, list(values) if isinstance(values, list) else []


# ----------------------------------------------------------------
# Rate law
# ----------------------------------------------------------------


TIER2_RATES = [1000000, 10000000]
TIER3_RATE = 1099511627776  # 2^40: float32 times down to 2^-17 s are exact


def f32_fraction(t: Fraction) -> Fraction:
    """The float32 value nearest the printed literal, as a Fraction.

    PackedFloat32Array elements are float32 in the source; the
    text literal round-trips to that stored value.
    """
    import struct
    return Fraction(struct.unpack("f", struct.pack("f", float(t)))[0])


def _snap_stats(points, rate):
    exact = 0
    snapped = 0
    max_err = Fraction(0)
    for t in points:
        f = t * rate
        err = abs(f - round(f))
        if err > SNAP_TOL:
            return None
        if err == 0:
            exact += 1
        else:
            snapped += 1
        if err > max_err:
            max_err = err
    return exact, snapped, float(max_err) / rate


def choose_rate(times: list[Fraction], length: Fraction,
                shift: Fraction = Fraction(0)):
    """Three-tier rate law (RECORD-C P1 addendum, law v2).

    Tier 1: the closed rate set, 1e-4-frame snap tolerance on the
    printed literals. Tier 2: decimal grids 1e6 / 1e7 at the same
    frame tolerance (exact-decimal populations). Tier 3: rate
    2^40 with key times taken as their stored float32 values,
    which are exact on that grid; the length (a float64 property)
    keeps the 1e-4-frame tolerance. `shift` (>= 0) re-bases
    negative key times: all points are evaluated at t + shift,
    and the returned effective times are in the shifted basis
    (tier 3 re-bases on the minimum float32 time, which is the
    float32 of the minimum literal time). Returns (rate, tier,
    exact_count, snapped_count, max_err_seconds, effective_times)
    or None.
    """
    points = [t + shift for t in times] + [length + shift]
    for tier, rates in ((1, RATE_SET), (2, TIER2_RATES)):
        for rate in rates:
            got = _snap_stats(points, rate)
            if got is not None:
                exact, snapped, max_err_s = got
                return rate, tier, exact, snapped, max_err_s, \
                    [t + shift for t in times], length + shift, -shift
    # Tier 3: float32-exact, re-based on the minimum float32
    # time. The shifted length lives in the same basis: length
    # minus the float32 base (checking the literal-shifted
    # length here wrongly refused every negative-time clip in
    # run D — the decimal shift pollutes the float64 length).
    eff = [f32_fraction(t) for t in times]
    base = min(eff) if eff and shift > 0 else Fraction(0)
    rebased = [e - base for e in eff]
    key_stats = _snap_stats(rebased, TIER3_RATE)
    len_stats = _snap_stats([length - base], TIER3_RATE)
    if key_stats is not None and len_stats is not None:
        exact = key_stats[0] + len_stats[0]
        snapped = key_stats[1] + len_stats[1]
        max_err_s = max(key_stats[2], len_stats[2])
        return TIER3_RATE, 3, exact, snapped, max_err_s, rebased, \
            length - base, base
    return None


def frame_of(t: Fraction, rate: int) -> int:
    return int(round(t * rate))


# ----------------------------------------------------------------
# Channel construction
# ----------------------------------------------------------------


class ChannelBuilder:
    """Accumulates one output channel's source keys."""

    def __init__(self, kind: str, name: str, property_: str):
        self.kind = kind
        self.name = name
        self.property = property_
        # (time Fraction, value, transition float, source interp segment info)
        self.keys: list[tuple[Fraction, object, float]] = []

    def target(self):
        return {"kind": self.kind, "name": self.name, "property": self.property}


def scalar_of(v):
    if isinstance(v, bool):
        return float(1.0 if v else 0.0), True
    if is_num(v):
        return float(v), False
    return None, False


def map_track_values(track, values, sf: SourceFile):
    """Map a value track's values to channel blueprints.

    Returns (blueprints, sidecar_reason). A blueprint is
    (kind, name, property, [converted values]) in key order.
    """
    node, prop = split_track_path(track["path"])
    full = track["path"]
    kinds = {kind_of(v) for v in values}
    if len(kinds) > 1:
        return None, f"mixed value kinds {sorted(kinds)}"
    if not values:
        return [], None
    v0 = values[0]
    # Joint channels.
    if prop == "position" and vec2_of(v0) is not None:
        return [("joint", node, "translation",
                 [[x, y, 0.0] for (x, y) in (vec2_of(v) for v in values)])], None
    if prop == "scale" and vec2_of(v0) is not None:
        return [("joint", node, "scale",
                 [[x, y, 1.0] for (x, y) in (vec2_of(v) for v in values)])], None
    if prop == "rotation" and is_num(v0):
        quats = []
        for v in values:
            half = float(v) / 2.0
            quats.append([0.0, 0.0, math.sin(half), math.cos(half)])
        return [("joint", node, "rotation", quats)], None
    # Composite decompositions into parameter channels.
    if color_of(v0) is not None:
        cols = [color_of(v) for v in values]
        return [("parameter", f"{full}:{suffix}", "value",
                 [c[i] for c in cols])
                for i, suffix in enumerate(("r", "g", "b", "a"))], None
    if vec2_of(v0) is not None:
        pts = [vec2_of(v) for v in values]
        return [("parameter", f"{full}:x", "value", [p[0] for p in pts]),
                ("parameter", f"{full}:y", "value", [p[1] for p in pts])], None
    if rect2_of(v0) is not None:
        rects = [rect2_of(v) for v in values]
        names = ("position.x", "position.y", "size.x", "size.y")
        return [("parameter", f"{full}:{names[i]}", "value",
                 [r[i] for r in rects]) for i in range(4)], None
    # Scalars.
    s0, _ = scalar_of(v0)
    if s0 is not None:
        return [("parameter", full, "value",
                 [scalar_of(v)[0] for v in values])], None
    # Strings / string names -> part_set.
    if isinstance(v0, str) or (isinstance(v0, Ref) and v0.kind == "strname"):
        vals = [str(v.data) if isinstance(v, Ref) else str(v) for v in values]
        return [("part_set", full, "set", vals)], None
    # External resource references (textures) -> part_set of paths.
    if isinstance(v0, Ref) and v0.kind == "ext":
        vals = []
        for v in values:
            p = sf.ext_paths.get(str(v.data))
            if p is None:
                return None, f"unresolvable ext_resource {v.data}"
            vals.append(p)
        return [("part_set", full, "set", vals)], None
    return None, f"unrepresentable value kind {kind_of(v0)}"


def finite_diff_tangents(times_s: list[float], values: list, rate: int):
    """Catmull-Rom tangents per key, as per-frame derivatives.

    values are scalars or equal-length lists. Returns a list of
    tangents in the same shape as the values.
    """
    n = len(values)
    out = []
    for i in range(n):
        lo = max(i - 1, 0)
        hi = min(i + 1, n - 1)
        dt = times_s[hi] - times_s[lo]
        if dt == 0:
            dt = 1.0
        a, b = values[lo], values[hi]
        if isinstance(a, list):
            out.append([(b[j] - a[j]) / dt / rate for j in range(len(a))])
        else:
            out.append((b - a) / dt / rate)
    return out


def rotation_tangents(times_s: list[float], thetas: list[float], rate: int):
    """Hermite tangents for Z-rotation quaternion keys.

    dq/dframe = 0.5 * w_frame * (0, 0, cos(t/2), -sin(t/2)) with
    w the scalar angular rate from finite differences of theta.
    """
    n = len(thetas)
    out = []
    for i in range(n):
        lo = max(i - 1, 0)
        hi = min(i + 1, n - 1)
        dt = times_s[hi] - times_s[lo]
        w = (thetas[hi] - thetas[lo]) / dt if dt != 0 else 0.0
        half = thetas[i] / 2.0
        k = 0.5 * w / rate
        out.append([0.0, 0.0, k * math.cos(half), -k * math.sin(half)])
    return out


def clip_filename(rel, lib_key, sub_id, name):
    stem = os.path.splitext(os.path.basename(rel))[0]
    ident = hashlib.sha256(
        f"{rel}|{lib_key}|{sub_id}|{name}".encode()).hexdigest()[:8]
    raw = f"{stem}__{name}__{ident}.clip.json"
    return "".join(c if c.isalnum() or c in "._-" else "_" for c in raw)


def ease_g(u: float, p: float) -> float:
    """Godot's Math::ease (core/math/math_funcs.cpp), verbatim
    shape: p > 0: u**p for p >= 1, 1 - (1-u)**(1/p) for p < 1;
    p == 0: 0 (constant); p < 0: the symmetric in-out form
    0.5*(2u)**(-p) below the midpoint, mirrored above it."""
    if p > 0:
        if p < 1.0:
            return 1.0 - (1.0 - u) ** (1.0 / p)
        return u ** p
    if p < 0:
        if u < 0.5:
            return (u * 2.0) ** (-p) * 0.5
        return (1.0 - (1.0 - (u - 0.5) * 2.0) ** (-p)) * 0.5 + 0.5
    return 0.0


def ease_derivs(p: float) -> tuple[float, float]:
    """Endpoint derivative multipliers (d0, d1) of Math::ease
    as multiples of the segment secant. p > 1: (0, p).
    0 < p < 1: (1/p, 0). p < -1: (0, 0). -1 < p < 0: both
    endpoint derivatives are infinite; the midpoint slope -p
    is returned for both ends (named approximation)."""
    if p > 1.0:
        return 0.0, p
    if 0.0 < p < 1.0:
        return 1.0 / p, 0.0
    if p < -1.0:
        return 0.0, 0.0
    return -p, -p


def new_stats():
    return {
        "snap_collisions": 0,
        "eased_segments": 0,
        "bezier_vertical_handles": 0,
        "bool_keys": 0,
        "channel_merges": 0,
        "range_extensions": 0,
        "cubic_transition_segments": 0,
        "quat_zero_tangent_downgrades": 0,
        "eased_max_deviation": 0.0,
    }


def build_channel_keys(times, transitions, values, track, rate, stats):
    """Produce the frozen-form key list for one channel.

    Returns (keys, losses, downgrades, insertions). Interp per key follows
    the law: discrete update or nearest -> step; linear -> linear
    with eased segments as cubic; cubic -> cubic with finite-
    difference tangents. On rotation (quaternion) channels, a
    segment whose required endpoint tangent is exactly the zero
    vector is downgraded to linear — the format refuses a zero
    quaternion in a tangent field (TG-CLIP-ZERO-QUATERNION)
    although the evaluator's Hermite treats tangents as
    component derivatives, where zero is meaningful; the
    downgrade and its measured interior deviation (theta space,
    radians) are reported per segment.
    """
    n = len(times)
    frames = [frame_of(t, rate) for t in times]
    times_s = [float(t) for t in times]
    losses = []
    downgrades: list[int] = []
    # Merge duplicate frames after snapping (keep last).
    seen: dict[int, int] = {}
    for idx, f in enumerate(frames):
        if f in seen:
            stats["snap_collisions"] += 1
            losses.append(f"two source keys snapped to frame {f}; last kept")
        seen[f] = idx
    order = sorted(seen.values(), key=lambda i: frames[i])
    if len(order) != n:
        times = [times[i] for i in order]
        transitions = [transitions[i] for i in order]
        values = [values[i] for i in order]
        frames = [frames[i] for i in order]
        times_s = [times_s[i] for i in order]
        n = len(order)
    update = track["keys"].get("update", 0)
    update = int(update) if is_num(update) else 0
    interp = track["interp"]
    is_quat = track.get("_quat") is True
    if track.get("_bezier"):
        modes = ["cubic"] * (n - 1) + ["step"] if n > 1 else ["step"]
    elif update == 1 or interp == 0 or n == 1:
        modes = ["step"] * n
    elif interp == 1:
        modes = []
        for i in range(n):
            if i == n - 1:
                modes.append("step")
            elif transitions[i] == 0.0:
                # Math::ease(u, 0) == 0: the value holds at the
                # start key for the whole segment — a step.
                modes.append("step")
            elif transitions[i] in (-1.0, 1.0):
                # Math::ease(u, -1) is exactly the identity.
                modes.append("linear")
            else:
                modes.append("cubic")
    else:  # cubic
        modes = ["cubic"] * (n - 1) + ["step"]
    # Tangents (per-frame derivatives in the channel's value space).
    tangents: dict[int, dict[str, object]] = {}
    if any(m == "cubic" for m in modes):
        if interp == 2 and not track.get("_bezier"):
            if is_quat:
                tan = rotation_tangents(times_s, track["_thetas"], rate)
            else:
                tan = finite_diff_tangents(times_s, values, rate)
            for i in range(n):
                tangents.setdefault(i, {})["out"] = tan[i]
                tangents.setdefault(i, {})["in"] = tan[i]
        if interp == 1:
            # Eased segments on linear tracks. The source curve
            # is Godot's Math::ease (see ease_g), not a plain
            # power curve. Endpoint tangents are the curve's own
            # derivatives where finite (ease_derivs); the
            # Hermite deviation from the true ease curve is
            # measured per segment (33 samples, value space;
            # theta space on rotation channels).
            for i in range(n - 1):
                p = transitions[i]
                if p in (0.0, -1.0, 1.0):
                    continue
                stats["eased_segments"] += 1
                dt = times_s[i + 1] - times_s[i]
                if dt == 0:
                    continue
                d0, d1 = ease_derivs(p)
                if -1.0 < p < 0.0:
                    stats["eased_out_in_approx"] = \
                        stats.get("eased_out_in_approx", 0) + 1
                    losses.append(
                        f"eased segment at key {i} has transition "
                        f"{p} in (-1, 0): Godot's out-in ease has "
                        "infinite endpoint derivatives; "
                        "midpoint-slope tangents used at both ends "
                        "(approximation; deviation measured)")
                df_e = frames[i + 1] - frames[i]
                if is_quat:
                    thetas = track["_thetas"]
                    sec_th = (thetas[i + 1] - thetas[i]) / dt / rate

                    def qt(secv, th):
                        k = 0.5 * secv
                        half = th / 2.0
                        return [0.0, 0.0, k * math.cos(half),
                                -k * math.sin(half)]
                    tangents.setdefault(i, {})["out"] = \
                        qt(sec_th * d0, thetas[i])
                    tangents.setdefault(i + 1, {})["in"] = \
                        qt(sec_th * d1, thetas[i + 1])
                    m0t, m1t = sec_th * d0, sec_th * d1
                    worst_e = 0.0
                    for s in range(1, 33):
                        u = s / 33.0
                        pw = thetas[i] + (thetas[i + 1] - thetas[i]) \
                            * ease_g(u, p)
                        hh = ((2 * u**3 - 3 * u**2 + 1) * thetas[i]
                              + (u**3 - 2 * u**2 + u) * df_e * m0t
                              + (-2 * u**3 + 3 * u**2) * thetas[i + 1]
                              + (u**3 - u**2) * df_e * m1t)
                        worst_e = max(worst_e, abs(hh - pw))
                    losses.append(
                        f"eased segment at key {i} (transition {p}): "
                        "the source Math::ease curve is represented "
                        "by Hermite tangents; max interior deviation "
                        f"{worst_e:.6f} rad (theta space)")
                    if worst_e > stats.get("eased_max_deviation", 0.0):
                        stats["eased_max_deviation"] = worst_e
                    continue
                a, b = values[i], values[i + 1]
                if isinstance(a, list):
                    sec = [(b[j] - a[j]) / dt / rate
                           for j in range(len(a))]
                    start_t = [s * d0 for s in sec]
                    end_t = [s * d1 for s in sec]
                else:
                    sec = (b - a) / dt / rate
                    start_t = sec * d0
                    end_t = sec * d1
                tangents.setdefault(i, {})["out"] = start_t
                tangents.setdefault(i + 1, {})["in"] = end_t
                worst_e = 0.0
                comps = range(len(a)) if isinstance(a, list) else [None]
                for s in range(1, 33):
                    u = s / 33.0
                    gu = ease_g(u, p)
                    for j in comps:
                        av = a[j] if j is not None else a
                        bv = b[j] if j is not None else b
                        m0v = start_t[j] if j is not None else start_t
                        m1v = end_t[j] if j is not None else end_t
                        pw = av + (bv - av) * gu
                        hh = ((2 * u**3 - 3 * u**2 + 1) * av
                              + (u**3 - 2 * u**2 + u) * df_e * m0v
                              + (-2 * u**3 + 3 * u**2) * bv
                              + (u**3 - u**2) * df_e * m1v)
                        worst_e = max(worst_e, abs(hh - pw))
                losses.append(
                    f"eased segment at key {i} (transition {p}): the "
                    "source Math::ease curve is represented by "
                    f"Hermite tangents; max interior deviation "
                    f"{worst_e:.6f} (value units)")
                if worst_e > stats.get("eased_max_deviation", 0.0):
                    stats["eased_max_deviation"] = worst_e
        if track.get("_bezier"):
            pts = track["_bezier_points"]
            for i in range(n):
                _val, in_dx, in_dy, out_dx, out_dy = pts[i]
                if out_dx != 0:
                    tangents.setdefault(i, {})["out"] = (out_dy / out_dx) / rate
                else:
                    stats["bezier_vertical_handles"] += 1
                    losses.append(
                        f"bezier key {i} has a vertical out-handle; "
                        "tangent fell back to the segment secant")
                    if i < n - 1 and times_s[i + 1] != times_s[i]:
                        tangents.setdefault(i, {})["out"] = (
                            (values[i + 1] - values[i])
                            / (times_s[i + 1] - times_s[i]) / rate)
                    else:
                        tangents.setdefault(i, {})["out"] = 0.0
                if in_dx != 0:
                    tangents.setdefault(i, {})["in"] = (in_dy / in_dx) / rate
                else:
                    stats["bezier_vertical_handles"] += 1
                    losses.append(
                        f"bezier key {i} has a vertical in-handle; "
                        "tangent fell back to the segment secant")
                    if i > 0 and times_s[i] != times_s[i - 1]:
                        tangents.setdefault(i, {})["in"] = (
                            (values[i] - values[i - 1])
                            / (times_s[i] - times_s[i - 1]) / rate)
                    else:
                        tangents.setdefault(i, {})["in"] = 0.0
    keys = []
    for i in range(n):
        key = {"frame": frames[i], "value": values[i], "interp": modes[i]}
        if modes[i] == "cubic" and "out" in tangents.get(i, {}):
            key["out_tangent"] = tangents[i]["out"]
        if i > 0 and modes[i - 1] == "cubic" and "in" in tangents.get(i, {}):
            key["in_tangent"] = tangents[i]["in"]
        if i < n - 1 and transitions[i] != 1.0 and interp == 1:
            key["easing"] = f"godot-transition:{transitions[i]}"
        keys.append(key)
    downgrades: list[int] = []
    if is_quat:
        # Zero-tangent downgrade. The format refuses a zero
        # quaternion in a rotation tangent field
        # (TG-CLIP-ZERO-QUATERNION), although the evaluator's
        # Hermite treats tangents as component derivatives,
        # where zero is meaningful. The zero lives on the key's
        # tangent field itself, so subdivision cannot cure it:
        # Hermite subdivision preserves endpoint tangents by
        # construction (run D proved this — 1,969 futile splits,
        # 31 refusals). The only representation is a linear
        # segment; the interior deviation against the segment's
        # true source curve (the Hermite form for cubic tracks,
        # the Math::ease curve for eased segments) is measured
        # in theta space and reported per segment.
        thetas = track["_thetas"]
        for i in range(len(keys) - 1):
            key, nxt = keys[i], keys[i + 1]
            if key["interp"] != "cubic":
                continue
            out_t = key.get("out_tangent")
            in_t = nxt.get("in_tangent")
            zero_out = out_t is not None and all(c == 0.0 for c in out_t)
            zero_in = in_t is not None and all(c == 0.0 for c in in_t)
            if not (zero_out or zero_in):
                continue
            df = nxt["frame"] - key["frame"]
            p_e = transitions[i] if interp == 1 else 1.0
            if interp == 1 and p_e not in (0.0, -1.0, 1.0):
                worst = 0.0
                for s in range(1, 33):
                    u = s / 33.0
                    ez = thetas[i] + (thetas[i + 1] - thetas[i]) \
                        * ease_g(u, p_e)
                    lin = thetas[i] + u * (thetas[i + 1] - thetas[i])
                    worst = max(worst, abs(ez - lin))
                ref = "the source Math::ease curve"
            else:
                def theta_tan(j):
                    lo = max(j - 1, 0)
                    hi = min(j + 1, n - 1)
                    d = times_s[hi] - times_s[lo]
                    return (thetas[hi] - thetas[lo]) / d / rate \
                        if d else 0.0
                m0 = theta_tan(i)
                m1 = theta_tan(i + 1)
                worst = 0.0
                for s in range(1, 33):
                    u = s / 33.0
                    h = ((2 * u**3 - 3 * u**2 + 1) * thetas[i]
                         + (u**3 - 2 * u**2 + u) * df * m0
                         + (-2 * u**3 + 3 * u**2) * thetas[i + 1]
                         + (u**3 - u**2) * df * m1)
                    lin = thetas[i] + u * (thetas[i + 1] - thetas[i])
                    worst = max(worst, abs(h - lin))
                ref = "the Hermite form"
            key["interp"] = "linear"
            key.pop("out_tangent", None)
            nxt.pop("in_tangent", None)
            downgrades.append(key["frame"])
            stats["quat_zero_tangent_downgrades"] = \
                stats.get("quat_zero_tangent_downgrades", 0) + 1
            losses.append(
                f"rotation segment at frame {key['frame']} downgraded "
                "cubic->linear: an endpoint tangent is exactly zero, "
                "which the format refuses in a rotation tangent field "
                "(TG-CLIP-ZERO-QUATERNION); max interior deviation vs "
                f"{ref} is {worst:.6f} rad in theta")
    return keys, losses, downgrades


def convert_animation(sf: SourceFile, sub_id: str, props: dict, name: str,
                      lib_key: str):
    """Returns (doc, sidecar, refusal_reason)."""
    stats = new_stats()
    losses: list[str] = []
    sidecar = {
        "format": "modapp-clip-sidecar/1",
        "source": {"file": sf.rel, "library": lib_key,
                   "animation": name, "sub_id": sub_id},
        "events": [],
        "disabled_tracks": [],
        "composite_tracks": [],
        "losses": losses,
    }
    tracks = track_list(props)
    if not tracks:
        return None, sidecar, "zero tracks (format requires >= 1 channel)"
    length = frac_of(props["length"]) if "length" in props else Fraction(0)
    loop_mode = int(props.get("loop_mode", 0)) if is_num(props.get("loop_mode", 0)) else 0
    # Gather rate-constraining times from convertible tracks.
    all_times: list[Fraction] = []
    prepared = []  # (track, times, transitions, values)
    for track in tracks:
        if track["type"] in ("method", "animation"):
            times, _tr, values = key_series(track)
            if track["type"] == "animation":
                # Animation tracks carry their clip names in a
                # "clips" PackedStringArray, not in "values".
                values = as_list(track["keys"].get("clips", []))
            for t, v in zip(times, values):
                ev = {"time": float(t), "kind": track["type"],
                      "target": split_track_path(track["path"])[0]}
                if track["type"] == "method" and isinstance(v, dict):
                    m = v.get("method")
                    ev["method"] = (str(m.data) if isinstance(m, Ref) else str(m))
                    ev["args"] = to_jsonable(v.get("args", []))
                elif track["type"] == "animation":
                    ev["animation"] = (str(v.data) if isinstance(v, Ref)
                                       else str(v))
                sidecar["events"].append(ev)
            continue
        if not track["enabled"]:
            sidecar["disabled_tracks"].append({
                "index": track["index"], "path": track["path"],
                "type": track["type"],
                "keys": to_jsonable(track["keys"]),
            })
            continue
        if track["type"] == "bezier":
            keys = track["keys"]
            times = [frac_of(t) for t in as_list(keys.get("times", []))]
            flat = [float(x) for x in as_list(keys.get("points", []))]
            pts = [tuple(flat[i:i + 5]) for i in range(0, len(flat) - 4, 5)]
            values = [p[0] for p in pts]
            if not values:
                sidecar["composite_tracks"].append({
                    "index": track["index"], "path": track["path"],
                    "type": track["type"],
                    "reason": "empty track (no key values)",
                    "keys": to_jsonable(track["keys"]),
                })
                continue
            track["_bezier"] = True
            track["_bezier_points"] = pts
            prepared.append((track, times, [1.0] * len(times), values))
            all_times.extend(times)
            continue
        if track["type"] != "value":
            sidecar["composite_tracks"].append({
                "index": track["index"], "path": track["path"],
                "type": track["type"], "reason": f"track type {track['type']}",
                "keys": to_jsonable(track["keys"]),
            })
            continue
        times, transitions, values = key_series(track)
        if not values:
            sidecar["composite_tracks"].append({
                "index": track["index"], "path": track["path"],
                "type": track["type"],
                "reason": "empty track (no key values)",
                "keys": to_jsonable(track["keys"]),
            })
            continue
        prepared.append((track, times, transitions, values))
        all_times.extend(times)
    # Negative key times (pre-roll keys) cannot be represented:
    # the format's range starts at frame 0. The whole clip is
    # re-based so the earliest key is frame 0; the offset is
    # recorded (frame_zero_source_time) in the sidecar and index.
    min_t = min(all_times) if all_times else Fraction(0)
    shift = -min_t if min_t < 0 else Fraction(0)
    chosen = choose_rate(all_times, length, shift)
    if chosen is None:
        sidecar["rate"] = 1000
        for ev in sidecar["events"]:
            ev["frame"] = int(round(ev["time"] * 1000))
        return None, sidecar, "time-grid refusal: no tier of the rate law represents every key time (tiers 1-2: 1e-4-frame snap on a closed/decimal grid; tier 3: float32-exact grid)"
    rate, tier, exact, snapped, max_err, eff_times, \
        shifted_length, frame_zero = chosen
    sidecar["rate"] = rate
    sidecar["rate_tier"] = tier
    sidecar["snap"] = {"exact_keys": exact, "snapped_keys": snapped,
                       "max_snap_error_seconds": max_err}
    if frame_zero < 0:
        sidecar["frame_zero_source_time"] = float(frame_zero)
    for ev in sidecar["events"]:
        ev["frame"] = int(round((ev["time"] - float(frame_zero)) * rate))
    # Re-slice the effective times per prepared track (all tiers:
    # the effective basis is the shifted one; tier 3 additionally
    # carries the float32 values).
    pos = 0
    rebuilt = []
    for track, times, transitions, values in prepared:
        rebuilt.append((track, eff_times[pos:pos + len(times)],
                        transitions, values))
        pos += len(times)
    prepared = rebuilt
    length = shifted_length
    # Build channels.
    channels: dict[tuple, dict] = {}
    for track, times, transitions, values in prepared:
        if track["type"] == "bezier":
            node, _prop = split_track_path(track["path"])
            blueprints = [("parameter", track["path"], "value", list(values))]
            reason = None
        else:
            blueprints, reason = map_track_values(track, values, sf)
        if reason is not None:
            sidecar["composite_tracks"].append({
                "index": track["index"], "path": track["path"],
                "type": track["type"], "reason": reason,
                "keys": to_jsonable(track["keys"]),
            })
            continue
        for kind, cname, cprop, cvals in blueprints:
            tctx = dict(track)
            if kind == "joint" and cprop == "rotation":
                tctx["_quat"] = True
                tctx["_thetas"] = [float(v) for v in values]
            if any(isinstance(v, bool) for v in values):
                stats["bool_keys"] += len(values)
            keys, klosses, downgrades = build_channel_keys(
                times, transitions, cvals, tctx, rate, stats)
            losses.extend(f"track {track['path']}: {l}" for l in klosses)
            for start_frame in downgrades:
                sidecar.setdefault("downgraded_segments", []).append(
                    {"channel": [kind, cname, cprop],
                     "segment_start_frame": start_frame})
            if track["interp"] == 2:
                eased = sum(1 for t in transitions[:-1] if t != 1.0)
                if eased:
                    stats["cubic_transition_segments"] += eased
                    losses.append(
                        f"track {track['path']}: {eased} segment(s) carry "
                        "transition != 1 on a cubic track; Catmull-Rom "
                        "tangents kept, easing interior effect UNMEASURED")
            ident = (kind, cname, cprop)
            if ident in channels:
                stats["channel_merges"] += 1
                losses.append(
                    f"channel {ident} produced by more than one track; "
                    "keys merged, later track wins at equal frames")
                merged = {k["frame"]: k for k in channels[ident]["keys"]}
                for k in keys:
                    merged[k["frame"]] = k
                channels[ident]["keys"] = [merged[f] for f in sorted(merged)]
            else:
                channels[ident] = {
                    "target": {"kind": kind, "name": cname, "property": cprop},
                    "keys": keys,
                }
    if not channels:
        if sidecar["events"]:
            return None, sidecar, "event-only animation: no keyframed channels (events preserved in the sidecar)"
        return None, sidecar, "composite-only animation: no representable channels (tracks preserved in the sidecar)"
    chan_list = [channels[k] for k in sorted(channels)]
    if len(chan_list) > 1024:
        return None, sidecar, f"channel count {len(chan_list)} exceeds the format bound 1024"
    for ch in chan_list:
        if len(ch["keys"]) > 65536:
            return None, sidecar, "a channel exceeds the format bound 65536 keys"
    end = frame_of(length, rate)
    last_key = max(k["frame"] for ch in chan_list for k in ch["keys"])
    if last_key > end:
        stats["range_extensions"] += 1
        losses.append(
            f"clip length ends at frame {end} but a key lies at frame "
            f"{last_key}; range extended to the last key")
        end = last_key
    loop = None
    if loop_mode == 1 and end > 0:
        loop = {"start": 0, "end": end}
    elif loop_mode == 1:
        losses.append("loop_mode is linear but the clip range is a "
                      "single frame; loop left null")
    elif loop_mode == 2:
        losses.append("loop_mode is ping-pong, unrepresentable in "
                      "torogao-motion-clip/2; loop left null")
    if len(name.encode("utf-8")) > 128:
        return None, sidecar, "animation name exceeds the format bound 128 bytes"
    doc = {
        "format": CLIP_FORMAT,
        "name": name,
        "rig": "",  # filled by the driver (per-file rig hash)
        "rate": {"num": rate, "den": 1},
        "range": {"start": 0, "end": end},
        "loop": loop,
        "channels": chan_list,
        "op_log": [{
            "seq": 0, "actor": "converter", "session": SESSION,
            "op": f"convert {sf.rel} :: {name}"[:120],
        }],
    }
    sidecar["stats"] = stats
    return doc, sidecar, None


def convert_sprite_frames(sf: SourceFile, sub_id: str, props: dict):
    """Yield (anim_name, doc, sidecar, refusal) per sprite animation."""
    out = []
    anims = props.get("animations", [])
    if not isinstance(anims, list):
        return out
    for entry in anims:
        if not isinstance(entry, dict):
            continue
        name = name_str(entry.get("name", "default"))
        speed = frac_of(entry["speed"]) if is_num(entry.get("speed")) else Fraction(5)
        loop_flag = bool(entry.get("loop", False))
        frames_in = entry.get("frames", [])
        durations: list[Fraction] = []
        assets: list[str] = []
        sidecar = {
            "format": "modapp-clip-sidecar/1",
            "source": {"file": sf.rel, "sprite_frames": sub_id,
                       "animation": name},
            "events": [], "disabled_tracks": [], "composite_tracks": [],
            "losses": [],
        }
        refusal = None
        for fr in frames_in:
            if not isinstance(fr, dict):
                refusal = "frame entry is not a dict"
                break
            durations.append(
                frac_of(fr["duration"]) if is_num(fr.get("duration")) else Fraction(1))
            tex = fr.get("texture")
            if isinstance(tex, Ref) and tex.kind == "ext":
                assets.append(sf.ext_paths.get(str(tex.data), ""))
                if not assets[-1]:
                    refusal = f"unresolvable frame texture {tex.data}"
                    break
            elif isinstance(tex, Ref) and tex.kind == "sub":
                sub = sf.subs.get(str(tex.data))
                if sub is not None and sub.attrs.get("type") == "AtlasTexture":
                    atlas = sub.props.get("atlas")
                    if isinstance(atlas, Ref) and atlas.kind == "ext":
                        assets.append(sf.ext_paths.get(str(atlas.data), ""))
                        sidecar["losses"].append(
                            "frame uses an AtlasTexture; the exposure "
                            "asset is the atlas path and the region is "
                            f"preserved here: {to_jsonable(sub.props.get('region'))}")
                    else:
                        refusal = "AtlasTexture without an ext atlas"
                        break
                else:
                    refusal = "frame texture is an unsupported sub-resource"
                    break
            else:
                refusal = "frame texture is not a resource reference"
                break
        if refusal is not None:
            out.append((name, None, sidecar, refusal))
            continue
        # Boundaries in seconds (exact fractions).
        bounds = [Fraction(0)]
        for d in durations:
            bounds.append(bounds[-1] + d / speed)
        total = bounds[-1]
        rate = None
        for cand in RATE_SET:
            if all((b * cand).denominator == 1 for b in bounds):
                rate = cand
                break
        if rate is None:
            from math import gcd
            lcm = 1
            for b in bounds:
                lcm = lcm * b.denominator // gcd(lcm, b.denominator)
            if lcm <= 60000:
                rate = lcm
            else:
                out.append((name, None, sidecar,
                            "sprite rate refusal: exact boundary rate exceeds 60000"))
                continue
        fb = [int(b * rate) for b in bounds]
        end = fb[-1]
        cells = []
        keys = []
        for i, asset in enumerate(assets):
            if fb[i + 1] == fb[i]:
                sidecar["losses"].append(
                    f"frame {i} has zero duration at rate {rate}; cell dropped")
                continue
            cells.append({"asset": asset, "start": fb[i],
                          "end": fb[i + 1] - 1})
            keys.append({"frame": fb[i], "value": asset, "interp": "step"})
        if not cells:
            out.append((name, None, sidecar, "no exposed frames"))
            continue
        # Exposure cells tile the inclusive range, so the range
        # end is the last exposed frame, one before the total
        # boundary.
        end = fb[-1] - 1
        doc = {
            "format": CLIP_FORMAT,
            "name": name,
            "rig": "",
            "rate": {"num": rate, "den": 1},
            "range": {"start": 0, "end": end},
            "loop": {"start": 0, "end": end} if loop_flag else None,
            "channels": [{
                "target": {"kind": "part_set", "name": f"{sf.rel}:{name}",
                           "property": "set"},
                "keys": keys,
            }],
            "exposure": [{"column": name, "cells": cells}],
            "op_log": [{
                "seq": 0, "actor": "converter", "session": SESSION,
                "op": f"convert spriteframes {sf.rel} :: {name}"[:120],
            }],
        }
        sidecar["rate"] = rate
        out.append((name, doc, sidecar, None))
    return out


# ----------------------------------------------------------------
# Rig definitions and structure sidecars
# ----------------------------------------------------------------


def rig_definition(sf: SourceFile, targets: set, bones: list,
                   players: list, sprite_nodes: list):
    doc = {
        "format": "modapp-rig-def/1",
        "source_file": sf.rel,
        "declared_only": len(sf.nodes) == 0,
        "targets": sorted(
            ({"node": n, "property": p} for (n, p) in targets),
            key=lambda d: (d["node"], d["property"])),
        "bones": bones,
        "players": players,
        "sprite_nodes": sprite_nodes,
    }
    blob = json.dumps(doc, sort_keys=True, separators=(",", ":")).encode()
    return doc, hashlib.sha256(blob).hexdigest()


def structure_sidecar(sf: SourceFile):
    players = []
    trees = []
    sprite_nodes = []
    for path, ntype, props in sf.nodes:
        if ntype == "AnimationPlayer":
            libs = {}
            raw = props.get("libraries")
            if isinstance(raw, dict):
                libs = to_jsonable(raw)
            for k, v in props.items():
                if k.startswith("libraries/"):
                    libs[k[len("libraries/"):]] = to_jsonable(v)
            ap = props.get("autoplay")
            players.append({
                "node": path,
                "root_node": (str(props["root_node"].data)
                              if isinstance(props.get("root_node"), Ref)
                              else "."),
                "autoplay": name_str(ap) if ap is not None else None,
                "libraries": libs,
            })
        elif ntype == "AnimationTree":
            trees.append({
                "node": path,
                "active": bool(props.get("active", False)),
                "anim_player": (str(props["anim_player"].data)
                                if isinstance(props.get("anim_player"), Ref)
                                else None),
                "parameters": to_jsonable(props.get("parameters", {})),
            })
        elif ntype == "AnimatedSprite2D":
            sfref = props.get("sprite_frames")
            sprite_nodes.append({
                "node": path,
                "sprite_frames": to_jsonable(sfref),
                "animation": name_str(props.get("animation", "default")),
                "autoplay": props.get("autoplay", ""),
                "frame": to_jsonable(props.get("frame")),
            })
    anim_nodes = []
    for sid, sec in sf.subs.items():
        t = sec.attrs.get("type", "")
        if t.startswith("AnimationNode"):
            anim_nodes.append({"id": str(sid), "type": t,
                               "props": to_jsonable(sec.props)})
    if not (players or trees or anim_nodes or sprite_nodes):
        return None
    return {
        "format": "modapp-structure/1",
        "file": sf.rel,
        "players": players,
        "trees": trees,
        "animation_nodes": anim_nodes,
        "animated_sprites": sprite_nodes,
    }


def collect_bones(sf: SourceFile):
    bones = []
    for path, ntype, props in sf.nodes:
        if ntype == "Bone2D":
            bones.append({
                "node": path,
                "rest": to_jsonable(props.get("rest")),
                "auto_calculate_length_angle": to_jsonable(
                    props.get("auto_calculate_length_angle")),
            })
    return bones


# ----------------------------------------------------------------
# Freeze + driver
# ----------------------------------------------------------------


def freeze_doc(doc: dict, check_bin: str, work_dir: str, tag: str):
    """Freeze a working document through motion-clip-check.

    Returns (frozen_bytes, error_line).
    """
    os.makedirs(work_dir, exist_ok=True)
    path = os.path.join(work_dir, f"{tag}.json")
    with open(path, "w", encoding="utf-8") as fh:
        json.dump(doc, fh, sort_keys=True, separators=(",", ":"))
    proc = subprocess.run(
        [check_bin, "--freeze", COMPILER, BAND, path],
        capture_output=True, text=True)
    if proc.returncode != 0:
        err = (proc.stderr or proc.stdout).strip().splitlines()
        line = err[0] if err else f"rc={proc.returncode}"
        # Normalise the working-file path out of the message: it
        # differs between runs and would break byte determinism
        # of the report/index.
        return None, line.replace(path, "<work>")
    return proc.stdout.encode(), None


def write_json(path: str, obj) -> None:
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8") as fh:
        json.dump(obj, fh, indent=1, sort_keys=True)
        fh.write("\n")


def run_conversion(pck_root: str, out_root: str, check_bin: str,
                   work_root: str):
    report = {
        "files_parsed": 0,
        "parse_failures": [],
        "animations_total": 0,
        "clips_written": 0,
        "sprite_clips_written": 0,
        "refusals": [],
        "channels_total": 0,
        "keys_total": 0,
        "events_total": 0,
        "disabled_tracks": 0,
        "composite_tracks": 0,
        "stats": new_stats(),
        "tiers": {},
        "snap": {"exact_keys": 0, "snapped_keys": 0,
                 "max_snap_error_seconds": 0.0},
    }
    index = {"format": "modapp-animation-index/1", "clips": [],
             "refused": []}
    rigs: dict[str, dict] = {}
    rels = []
    for dirpath, _dirs, fns in os.walk(pck_root):
        for fn in fns:
            if fn.endswith((".tscn", ".tres")):
                rels.append(os.path.relpath(os.path.join(dirpath, fn), pck_root))
    rels.sort()
    for rel in rels:
        try:
            sf = SourceFile(pck_root, rel)
        except Exception as exc:  # noqa: BLE001 - census honesty
            report["parse_failures"].append(
                {"file": rel, "error": f"{type(exc).__name__}: {exc}"})
            continue
        report["files_parsed"] += 1
        names = sf.animation_names()
        targets: set = set()
        # Rig targets come from every animation's tracks in the file.
        anim_entries = list(sf.animations())
        for _sid, props in anim_entries:
            for track in track_list(props):
                node, prop = split_track_path(track["path"])
                targets.add((node, prop))
        bones = collect_bones(sf)
        sc = structure_sidecar(sf)
        players_info = sc["players"] if sc else []
        sprite_info = sc["animated_sprites"] if sc else []
        rig_doc, rig_hash = rig_definition(sf, targets, bones,
                                           players_info, sprite_info)
        rigs[rig_hash] = rig_doc
        if sc is not None:
            stem = os.path.splitext(os.path.basename(rel))[0]
            write_json(os.path.join(
                out_root, "sidecars", f"{stem}__structure.sidecar.json"), sc)
        for sub_id, props in anim_entries:
            report["animations_total"] += 1
            name_list = names.get(sub_id, [])
            name = name_list[0] if name_list else None
            lib_key = ""
            for lk, m in sf.libraries():
                if sub_id in m.values():
                    lib_key = lk
                    break
            if name is None:
                refusal = "animation has no library name"
                doc, sidecar = None, {
                    "format": "modapp-clip-sidecar/1",
                    "source": {"file": rel, "library": lib_key,
                               "animation": None, "sub_id": sub_id},
                    "events": [], "disabled_tracks": [],
                    "composite_tracks": [], "losses": []}
            else:
                doc, sidecar, refusal = convert_animation(
                    sf, sub_id, props, name, lib_key)
            fname = clip_filename(rel, lib_key, sub_id, name or sub_id)
            stem = fname[:-len(".clip.json")]
            write_json(os.path.join(out_root, "sidecars",
                                    f"{stem}.sidecar.json"), sidecar)
            report["events_total"] += len(sidecar["events"])
            report["disabled_tracks"] += len(sidecar["disabled_tracks"])
            report["composite_tracks"] += len(sidecar["composite_tracks"])
            for k, v in sidecar.get("stats", {}).items():
                if k == "eased_max_deviation":
                    report["stats"][k] = max(
                        report["stats"].get(k, 0.0), v)
                else:
                    report["stats"][k] = report["stats"].get(k, 0) + v
            if "rate_tier" in sidecar:
                t = str(sidecar["rate_tier"])
                report["tiers"][t] = report["tiers"].get(t, 0) + 1
            if "snap" in sidecar:
                report["snap"]["exact_keys"] += sidecar["snap"]["exact_keys"]
                report["snap"]["snapped_keys"] += sidecar["snap"]["snapped_keys"]
                report["snap"]["max_snap_error_seconds"] = max(
                    report["snap"]["max_snap_error_seconds"],
                    sidecar["snap"]["max_snap_error_seconds"])
            if refusal is not None:
                report["refusals"].append({
                    "file": rel, "animation": name, "reason": refusal})
                index["refused"].append({
                    "source_file": rel, "library": lib_key,
                    "animation": name, "reason": refusal,
                    "sidecar": f"sidecars/{stem}.sidecar.json"})
                continue
            doc["rig"] = rig_hash
            frozen, err = freeze_doc(doc, check_bin, work_root, stem)
            if frozen is None:
                report["refusals"].append({
                    "file": rel, "animation": name,
                    "reason": f"format refusal (FC-4): {err}"})
                index["refused"].append({
                    "source_file": rel, "library": lib_key,
                    "animation": name,
                    "reason": f"format refusal (FC-4): {err}",
                    "sidecar": f"sidecars/{stem}.sidecar.json"})
                continue
            cpath = os.path.join(out_root, "clips", fname)
            os.makedirs(os.path.dirname(cpath), exist_ok=True)
            with open(cpath, "wb") as fh:
                fh.write(frozen)
            frozen_doc = json.loads(frozen)
            report["clips_written"] += 1
            report["channels_total"] += len(doc["channels"])
            report["keys_total"] += sum(
                len(ch["keys"]) for ch in doc["channels"])
            index["clips"].append({
                "source_file": rel, "library": lib_key, "animation": name,
                "clip": f"clips/{fname}", "rig": rig_hash,
                "freeze_sha256": frozen_doc["freeze"]["sha256"],
                "rate": doc["rate"]["num"],
                "channels": len(doc["channels"]),
                "frame_zero_source_time":
                    sidecar.get("frame_zero_source_time"),
                "sidecar": f"sidecars/{stem}.sidecar.json",
            })
        for sub_id, props in sf.sprite_frames():
            for name, doc, sidecar, refusal in convert_sprite_frames(
                    sf, sub_id, props):
                fname = clip_filename(rel, f"sprites:{sub_id}", sub_id, name)
                stem = fname[:-len(".clip.json")]
                write_json(os.path.join(out_root, "sidecars",
                                        f"{stem}.sidecar.json"), sidecar)
                if refusal is not None:
                    report["refusals"].append({
                        "file": rel, "animation": f"sprite:{name}",
                        "reason": refusal})
                    index["refused"].append({
                        "source_file": rel, "library": f"sprites:{sub_id}",
                        "animation": name, "reason": refusal,
                        "sidecar": f"sidecars/{stem}.sidecar.json"})
                    continue
                doc["rig"] = rig_hash
                frozen, err = freeze_doc(doc, check_bin, work_root, stem)
                if frozen is None:
                    report["refusals"].append({
                        "file": rel, "animation": f"sprite:{name}",
                        "reason": f"format refusal (FC-4): {err}"})
                    index["refused"].append({
                        "source_file": rel, "library": f"sprites:{sub_id}",
                        "animation": name,
                        "reason": f"format refusal (FC-4): {err}",
                        "sidecar": f"sidecars/{stem}.sidecar.json"})
                    continue
                cpath = os.path.join(out_root, "clips", fname)
                os.makedirs(os.path.dirname(cpath), exist_ok=True)
                with open(cpath, "wb") as fh:
                    fh.write(frozen)
                frozen_doc = json.loads(frozen)
                report["sprite_clips_written"] += 1
                report["channels_total"] += len(doc["channels"])
                report["keys_total"] += sum(
                    len(ch["keys"]) for ch in doc["channels"])
                index["clips"].append({
                    "source_file": rel, "library": f"sprites:{sub_id}",
                    "animation": name, "clip": f"clips/{fname}",
                    "rig": rig_hash,
                    "freeze_sha256": frozen_doc["freeze"]["sha256"],
                    "rate": doc["rate"]["num"],
                    "channels": len(doc["channels"]),
                    "sidecar": f"sidecars/{stem}.sidecar.json",
                })
    for rig_hash, rig_doc in rigs.items():
        write_json(os.path.join(out_root, "rigs", f"{rig_hash}.json"),
                   rig_doc)
    report["rigs_written"] = len(rigs)
    write_json(os.path.join(out_root, "index.json"), index)
    write_json(os.path.join(out_root, "conversion-report.json"), report)
    return report


def main(argv):
    if len(argv) >= 2 and argv[1] == "--sentinel":
        return sentinel(argv[2], argv[3])
    pck_root, out_root, check_bin = argv[1], argv[2], argv[3]
    work_root = argv[4] if len(argv) > 4 else os.path.join(out_root, ".work")
    report = run_conversion(pck_root, out_root, check_bin, work_root)
    print(json.dumps({
        "animations_total": report["animations_total"],
        "clips_written": report["clips_written"],
        "sprite_clips_written": report["sprite_clips_written"],
        "refusals": len(report["refusals"]),
        "channels_total": report["channels_total"],
        "keys_total": report["keys_total"],
    }, indent=1, sort_keys=True))
    return 0


# ----------------------------------------------------------------
# Sentinel pair
# ----------------------------------------------------------------

SENTINEL_GOOD = """[gd_scene load_steps=7 format=3 uid="uid://sentinelgood"]

[ext_resource type="Texture2D" path="res://sentinel/a.png" id="1_aaa"]
[ext_resource type="Texture2D" path="res://sentinel/b.png" id="2_bbb"]

[sub_resource type="Animation" id="Animation_good"]
resource_name = "good"
length = 0.5
tracks/0/type = "value"
tracks/0/imported = false
tracks/0/enabled = true
tracks/0/path = NodePath("Node2D:position")
tracks/0/interp = 1
tracks/0/loop_wrap = true
tracks/0/keys = {
"times": PackedFloat32Array(0, 0.05, 0.1, 0.15, 0.2, 0.25, 0.3, 0.35, 0.4, 0.45, 0.5),
"transitions": PackedFloat32Array(1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1),
"update": 0,
"values": [Vector2(0, 0), Vector2(1, 2), Vector2(2, 4), Vector2(3, 6), Vector2(4, 8), Vector2(5, 10), Vector2(6, 12), Vector2(7, 14), Vector2(8, 16), Vector2(9, 18), Vector2(10, 20)]
}
tracks/1/type = "value"
tracks/1/imported = false
tracks/1/enabled = true
tracks/1/path = NodePath("Node2D:rotation")
tracks/1/interp = 2
tracks/1/loop_wrap = true
tracks/1/keys = {
"times": PackedFloat32Array(0, 0.25, 0.5),
"transitions": PackedFloat32Array(1, 1, 1),
"update": 0,
"values": [0.0, 0.5, 1.0]
}
tracks/2/type = "value"
tracks/2/imported = false
tracks/2/enabled = true
tracks/2/path = NodePath("Node2D:modulate")
tracks/2/interp = 1
tracks/2/loop_wrap = true
tracks/2/keys = {
"times": PackedFloat32Array(0, 0.25, 0.5),
"transitions": PackedFloat32Array(1, 2, 1),
"update": 0,
"values": [Color(1, 1, 1, 1), Color(1, 0, 0, 1), Color(0, 0, 1, 1)]
}

[sub_resource type="Animation" id="Animation_bad"]
resource_name = "bad"
length = 0.123456789012345
tracks/0/type = "value"
tracks/0/imported = false
tracks/0/enabled = true
tracks/0/path = NodePath("Node2D:position")
tracks/0/interp = 1
tracks/0/loop_wrap = true
tracks/0/keys = {
"times": PackedFloat32Array(0, 0.05, 0.1),
"transitions": PackedFloat32Array(1, 1, 1),
"update": 0,
"values": [Vector2(0, 0), Vector2(1, 1), Vector2(2, 2)]
}

[sub_resource type="Animation" id="Animation_noisy"]
resource_name = "noisy"
length = 0.125
tracks/0/type = "value"
tracks/0/imported = false
tracks/0/enabled = true
tracks/0/path = NodePath("Node2D:position")
tracks/0/interp = 1
tracks/0/loop_wrap = true
tracks/0/keys = {
"times": PackedFloat32Array(0, 0.023395578, 0.046791156, 0.070186734, 0.093582312, 0.11697789),
"transitions": PackedFloat32Array(1, 1, 1, 1, 1, 1),
"update": 0,
"values": [Vector2(0, 0), Vector2(1, 1), Vector2(2, 2), Vector2(3, 3), Vector2(4, 4), Vector2(5, 5)]
}

[sub_resource type="Animation" id="Animation_pre"]
resource_name = "pre"
length = 0.45
tracks/0/type = "value"
tracks/0/imported = false
tracks/0/enabled = true
tracks/0/path = NodePath("Node2D:position")
tracks/0/interp = 1
tracks/0/loop_wrap = true
tracks/0/keys = {
"times": PackedFloat32Array(-0.05, 0.2, 0.45),
"transitions": PackedFloat32Array(1, 1, 1),
"update": 0,
"values": [Vector2(0, 0), Vector2(5, 5), Vector2(9, 9)]
}

[sub_resource type="Animation" id="Animation_ease"]
resource_name = "ease"
length = 0.5
tracks/0/type = "value"
tracks/0/imported = false
tracks/0/enabled = true
tracks/0/path = NodePath("Node2D:position")
tracks/0/interp = 1
tracks/0/loop_wrap = true
tracks/0/keys = {
"times": PackedFloat32Array(0, 0.25, 0.5),
"transitions": PackedFloat32Array(-2, 0, 1),
"update": 0,
"values": [Vector2(0, 0), Vector2(10, 0), Vector2(10, 10)]
}
tracks/1/type = "value"
tracks/1/imported = false
tracks/1/enabled = true
tracks/1/path = NodePath("Node2D:rotation")
tracks/1/interp = 1
tracks/1/loop_wrap = true
tracks/1/keys = {
"times": PackedFloat32Array(0, 0.5),
"transitions": PackedFloat32Array(0.5, 1),
"update": 0,
"values": [0.0, 1.0]
}

[sub_resource type="SpriteFrames" id="SpriteFrames_1"]
animations = [{
"frames": [{
"duration": 1.0,
"texture": ExtResource("1_aaa")
}, {
"duration": 2.0,
"texture": ExtResource("2_bbb")
}, {
"duration": 1.0,
"texture": ExtResource("1_aaa")
}],
"loop": true,
"name": &"walk",
"speed": 5.0
}]

[sub_resource type="AnimationLibrary" id="AnimationLibrary_1"]
_data = {
"bad": SubResource("Animation_bad"),
"ease": SubResource("Animation_ease"),
"good": SubResource("Animation_good"),
"noisy": SubResource("Animation_noisy"),
"pre": SubResource("Animation_pre")
}

[node name="Sentinel" type="Node2D"]

[node name="Node2D" type="Node2D" parent="."]

[node name="AnimationPlayer" type="AnimationPlayer" parent="."]
libraries = {
"": SubResource("AnimationLibrary_1")
}

[node name="Sprite" type="AnimatedSprite2D" parent="."]
sprite_frames = SubResource("SpriteFrames_1")
animation = &"walk"
"""


def sentinel(check_bin: str, scratch: str) -> int:
    src = os.path.join(scratch, "src")
    out = os.path.join(scratch, "out")
    work = os.path.join(scratch, "work")
    os.makedirs(src, exist_ok=True)
    with open(os.path.join(src, "sentinel.tscn"), "w", encoding="utf-8") as fh:
        fh.write(SENTINEL_GOOD)
    report = run_conversion(src, out, check_bin, work)
    failures = []

    def expect(cond, label):
        print(("PASS " if cond else "FAIL ") + label)
        if not cond:
            failures.append(label)

    names = {c["animation"]: c for c in
             json.load(open(os.path.join(out, "index.json")))["clips"]}
    refused = {r["animation"]: r["reason"] for r in
               json.load(open(os.path.join(out, "index.json")))["refused"]}
    expect("good" in names, "must-pass: good animation converted")
    expect("bad" in refused and "time-grid" in refused["bad"],
           f"must-fail: bad animation refused on the time grid "
           f"(got {refused.get('bad')!r})")
    expect("walk" in names, "must-pass: sprite animation converted")
    expect("noisy" in names,
           "must-pass: float32-noise animation converted at tier 3")
    if "noisy" in names:
        import struct
        from fractions import Fraction as _F
        sc = json.load(open(os.path.join(out, names["noisy"]["sidecar"])))
        expect(sc.get("rate_tier") == 3,
               f"noisy sidecar records tier 3 (got {sc.get('rate_tier')})")
        clip = json.load(open(os.path.join(out, names["noisy"]["clip"])))
        chan = clip["channels"][0]
        rate3 = clip["rate"]["num"]
        want = sorted(
            int(round(_F(struct.unpack(
                "f", struct.pack("f", t))[0]) * rate3))
            for t in (0.0, 0.023395578, 0.046791156, 0.070186734,
                      0.093582312, 0.11697789))
        got = sorted(k["frame"] for k in chan["keys"])
        expect(got == want,
               f"noisy key frames are the float32-exact frames "
               f"(got {got}, want {want})")
    if "good" in names:
        clip = json.load(open(os.path.join(out, names["good"]["clip"])))
        expect(clip["rate"] == {"num": 60, "den": 1},
               f"good clip rate is 60 (got {clip['rate']})")
        by_target = {(c["target"]["kind"], c["target"]["property"]): c
                     for c in clip["channels"]}
        trans = by_target.get(("joint", "translation"))
        expect(trans is not None and len(trans["keys"]) == 11,
               "good clip translation channel carries 11 keys")
        rot = by_target.get(("joint", "rotation"))
        expect(rot is not None and rot["keys"][0]["interp"] == "cubic"
               and "out_tangent" in rot["keys"][0]
               and "in_tangent" in rot["keys"][1],
               "good clip rotation channel is cubic with tangents")
        mod_r = next((c for c in clip["channels"]
                      if c["target"]["name"].endswith(":modulate:r")), None)
        expect(mod_r is not None, "good clip modulate decomposed to parameters")
        if mod_r is not None:
            eased = next((k for k in mod_r["keys"] if k["frame"] == 15), None)
            expect(eased is not None and eased["interp"] == "cubic"
                   and "out_tangent" in eased,
                   "eased segment became cubic with an out tangent")
        proc = subprocess.run([check_bin, os.path.join(out, names["good"]["clip"])],
                              capture_output=True, text=True)
        expect(proc.returncode == 0,
               f"frozen good clip validates (rc={proc.returncode})")
    if "walk" in names:
        clip = json.load(open(os.path.join(out, names["walk"]["clip"])))
        cells = clip["exposure"][0]["cells"]
        expect(clip["range"] == {"start": 0, "end": 47},
               f"sprite range is 0..47 (got {clip['range']})")
        expect([(c["start"], c["end"]) for c in cells]
               == [(0, 11), (12, 35), (36, 47)],
               f"sprite cells tile exactly (got {cells})")
        expect(clip["loop"] == {"start": 0, "end": 47},
               "sprite loop covers the full range")
    expect("pre" in names,
           "must-pass: negative-time animation converted by re-basing")
    if "pre" in names:
        sc = json.load(open(os.path.join(out, names["pre"]["sidecar"])))
        expect(sc.get("frame_zero_source_time") == -0.05,
               f"pre sidecar records frame_zero_source_time -0.05 "
               f"(got {sc.get('frame_zero_source_time')})")
        clip = json.load(open(os.path.join(out, names["pre"]["clip"])))
        chan = clip["channels"][0]
        got = sorted(k["frame"] for k in chan["keys"])
        expect(got == [0, 15, 30],
               f"pre keys re-based to frames 0/15/30 (got {got})")
        expect(clip["range"] == {"start": 0, "end": 30},
               f"pre range is 0..30 (got {clip['range']})")
    expect("ease" in names,
           "must-pass: ease-law animation converted")
    if "ease" in names:
        clip = json.load(open(os.path.join(out, names["ease"]["clip"])))
        by_target = {(c["target"]["kind"], c["target"]["property"]): c
                     for c in clip["channels"]}
        trans = by_target.get(("joint", "translation"))
        k0 = trans["keys"][0]
        expect(k0["interp"] == "cubic"
               and k0.get("out_tangent") == [0.0, 0.0, 0.0],
               "ease-in-out (transition -2) segment is cubic with "
               "zero vector tangents (legal off rotation channels)")
        k1 = trans["keys"][1]
        expect(k1["interp"] == "step"
               and k1.get("in_tangent") == [0.0, 0.0, 0.0],
               "transition 0 segment is a step; its start key "
               "carries the ease-in-out end tangent")
        rot = by_target.get(("joint", "rotation"))
        expect(rot is not None and rot["keys"][0]["interp"] == "linear",
               "ease-out rotation segment (transition 0.5, zero end "
               "derivative) is downgraded to linear by the law")
        sc = json.load(open(os.path.join(out, names["ease"]["sidecar"])))
        expect(any(d["channel"][2] == "rotation"
                   for d in sc.get("downgraded_segments", [])),
               "ease sidecar records the rotation downgrade")
        proc = subprocess.run([check_bin, os.path.join(out, names["ease"]["clip"])],
                              capture_output=True, text=True)
        expect(proc.returncode == 0,
               f"frozen ease clip validates (rc={proc.returncode})")
    print("SENTINEL " + ("PASS" if not failures else "FAIL"))
    return 0 if not failures else 1


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
