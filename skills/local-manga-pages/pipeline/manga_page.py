#!/usr/bin/env python3
"""manga_page.py — deterministic manga/doujin page composition engine.

Reads a page SPEC (JSON) and renders a finished page PNG:
panel layout (row-based, reading-direction aware), cover-crop art fitting
with focal points, procedural screentone, speech balloons + lettering,
narration boxes, and SFX text. An optional black-and-white manga mode
(spec field `tone_mode: "bw"`, page-level with per-panel override)
converts panel art to ink + screentone before composition. No hand
steps. Same spec + same art => byte-identical PNG (pure PIL/numpy,
fixed draw order, no timestamps).

Usage:
    python3 manga_page.py SPEC.json OUT.png [--art-root DIR]

Art paths in the spec are resolved relative to --art-root (default: the
spec file's directory). Font paths likewise.

Lettering v2 (2026-11-28, commissioned from the doujin-manga tooling
study, stage 6): balloons carry a `type` field — speech (ellipse,
default; legacy kind "speech"), thought (cloud, bubble-trail tail by
default), narration (rectangle box; legacy kind "narration"), internal
(internal-monologue borderless soft box; kind "internal"), shout
(jagged burst). Tails take a `tail_style`: "straight" (default),
"curved" (tapered Bezier), "dots" (thought trail), "none". Text is
fitted by balloon geometry (shrink/wrap search against the shape's
inscribed region, chord-checked for round shapes) and FAILS CLOSED
with a named LetteringError when the text cannot fit at the minimum
size — never a silent overflow. Placement assistance: a balloon whose
shape would cover its panel's art focal point is nudged within the
panel (per-balloon opt-out: "nudge": false) and every nudge is
reported on stdout. Unknown balloon types / tail styles also fail
closed with named errors.
"""
import argparse
import json
import math
import os
import sys

import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont


class LetteringError(Exception):
    """A spec/lettering failure that must stop the render (fail closed).

    Messages are named errors (UnknownBalloonType, TextFitError, ...)
    so gates and logs can match on the failure class.
    """


# ---------------------------------------------------------------- layout

def compute_panels(spec):
    """Return {panel_id: (x0, y0, x1, y1)} in page pixels.

    Panels are listed in READING ORDER inside each row. With
    reading_direction == 'rtl' the first panel of a row takes the
    rightmost slot; with 'ltr' the leftmost.
    """
    page = spec["page"]
    W, H = page["width"], page["height"]
    margin = page.get("margin", 90)
    gutter = page.get("gutter", 28)
    cx0, cy0 = margin, margin
    cx1, cy1 = W - margin, H - margin
    cw, ch = cx1 - cx0, cy1 - cy0
    rows = spec["rows"]
    n = len(rows)
    usable_h = ch - gutter * (n - 1)
    rects = {}
    y = cy0
    for row in rows:
        rh = int(usable_h * row["height_frac"])
        panels = row["panels"]
        m = len(panels)
        usable_w = cw - gutter * (m - 1)
        widths = [int(usable_w * p.get("width_frac", 1.0 / m)) for p in panels]
        # fix rounding on the last panel so the row fills exactly
        widths[-1] = usable_w - sum(widths[:-1])
        xs = []
        x = cx0
        for w in widths:
            xs.append(x)
            x += w + gutter
        if spec.get("reading_direction", "rtl") == "rtl":
            order = list(reversed(range(m)))
        else:
            order = list(range(m))
        for reading_idx, slot in enumerate(order):
            p = panels[reading_idx]
            rects[p["id"]] = (xs[slot], y, xs[slot] + widths[slot], y + rh)
        y += rh + gutter
    return rects


# ---------------------------------------------------------------- art fit

def _fit_transform(sw, sh, rect, focal=(0.5, 0.5), zoom=1.0):
    """Cover-crop transform: (nw, nh, left, top) for a source of size
    (sw, sh) fitted into rect. Shared by fit_art and the lettering
    placement assistant so both see identical geometry."""
    x0, y0, x1, y1 = rect
    pw, ph = x1 - x0, y1 - y0
    scale = max(pw / sw, ph / sh) * zoom
    nw, nh = max(1, int(sw * scale)), max(1, int(sh * scale))
    fx, fy = focal
    left = int(fx * nw - pw / 2)
    top = int(fy * nh - ph / 2)
    left = min(max(0, left), max(0, nw - pw))
    top = min(max(0, top), max(0, nh - ph))
    return nw, nh, left, top


def fit_art(art_img, rect, focal=(0.5, 0.5), zoom=1.0):
    """Cover-crop art_img into rect, keeping the focal point (relative
    0..1 in the source) as close to the rect centre as the crop allows."""
    x0, y0, x1, y1 = rect
    pw, ph = x1 - x0, y1 - y0
    sw, sh = art_img.size
    nw, nh, left, top = _fit_transform(sw, sh, rect, focal, zoom)
    resized = art_img.resize((nw, nh), Image.LANCZOS)
    return resized.crop((left, top, left + pw, top + ph))


def panel_focal_point(art_size, rect, focal=(0.5, 0.5), zoom=1.0):
    """Where the art's focal point lands inside the panel, in
    panel-relative coordinates (may fall outside 0..1 when the crop
    pushes it past an edge; callers clamp). This is the lettering
    placement assistant's keep-off point: the spec's focal is the
    face/feature the crop was centred on."""
    x0, y0, x1, y1 = rect
    pw, ph = x1 - x0, y1 - y0
    sw, sh = art_size
    nw, nh, left, top = _fit_transform(sw, sh, rect, focal, zoom)
    fx, fy = focal
    return ((fx * nw - left) / pw, (fy * nh - top) / ph)


# ---------------------------------------------------------------- B&W mode

BW_DEFAULTS = {
    # ink pass (line emphasis)
    "ink_strength": 0.8,      # 0..1, how hard detected line structure goes black
    "ink_threshold": 52.0,    # edge response below this is ignored
    "ink_range": 120.0,       # edge response span from threshold to full ink
    "ink_min_filter": 3,      # odd px; local-min filter that fattens line edges
    # tone mapping (luminance band points, 0..255)
    "white_point": 248.0,     # at/above -> paper white
    "black_point": 28.0,      # at/below -> true black (ink/shadow cores only)
    "deep_threshold": 118.0,  # below -> deep-tone screen, above -> mid screen
    "tone_blur": 1.1,         # px Gaussian smoothing of the tone field only
    "tone_gamma": 1.6,        # >1 thins light-mid coverage (keeps faces clean)
    # regional structure gate (v3, flat-first): dot screens are the
    # EXCEPTION, not the treatment. The gate is set hard — only genuinely
    # busy, texture-dense regions (dense shelving, busy backgrounds) score
    # high enough to carry a screen at all. Skin, hair masses, faces, and
    # clothing are smooth or merely line-structured and fall back to the
    # flat values below. (Owner's eye ruled "too many dots" on both v1
    # and v2; v3 goes to the flat end of the measured reference range.)
    # The statistics window is deliberately LARGE (33x33 px): busyness is
    # a regional property. At strand scale (v2's 5 px) every hair strand
    # reads as "structure", the gate fires along each strand, and the
    # page fills with dotted trails — the exact failure v3 exists to fix.
    "structure_window": 16,       # px radius of the local-statistics window
    "structure_std_low": 14.0,    # local luminance std below -> smooth
    "structure_std_high": 45.0,   # local luminance std at/above -> structured
    "structure_edge_scale": 90.0, # gradient magnitude treated as a full edge
    "structure_edge_low": 0.08,   # local edge density below -> smooth
    "structure_edge_high": 0.30,  # local edge density at/above -> structured
    "structure_threshold": 0.60,  # structure score where screens switch on
    "structure_softness": 0.20,   # score span over which screens fade in
    "structure_blur": 1.2,        # px smoothing of the structure score
    # flat fallbacks — the default rendering for both tone bands
    "flat_light_value": 235.0,    # mid band -> flat light grey
    "flat_deep_value": 118.0,     # deep band -> flat mid grey
    "deep_base_value": 170.0,     # structured deep band base under its dots
    # dot screens: OFF by default in v3 (coverage caps 0.0). Two gate
    # designs (strand-scale v2, regional 33x33 v3) both still fired
    # across this art's strand-dense hair — local statistics cannot
    # separate a hair thicket from background clutter — so automatic
    # screens are disabled and both bands render flat. The machinery
    # stays available as an explicit opt-in: a spec or panel `bw` block
    # that raises the coverage caps (suggested starting point: mid max
    # 0.11, deep max 0.25, pitches below) gets coarse, gated screens.
    "mid_pitch": 24.0,        # px between dot centres
    "mid_angle": 15.0,        # degrees
    "mid_min_coverage": 0.0,
    "mid_max_coverage": 0.0,
    # deep-tone dot screen (same doctrine: off unless opted in; dark
    # areas are carried by flat grey + ink, not pattern)
    "deep_pitch": 22.0,
    "deep_angle": 45.0,
    "deep_min_coverage": 0.0,
    "deep_max_coverage": 0.0,
}


def resolve_tone_mode(spec, panel=None):
    """Page-level `tone_mode` ("color" default, "bw"), per-panel override.

    Accepts the field at spec top level or inside the `page` block.
    """
    mode = spec.get("tone_mode", spec.get("page", {}).get("tone_mode", "color"))
    if panel is not None:
        mode = panel.get("tone_mode", mode)
    return str(mode).lower()


def bw_params(spec, panel=None):
    """BW_DEFAULTS <- spec/page `bw` block <- per-panel `bw` block."""
    params = dict(BW_DEFAULTS)
    for src in (spec.get("page", {}).get("bw"), spec.get("bw"),
                (panel or {}).get("bw")):
        if src:
            params.update(src)
    return params


def _dot_distance(shape, pitch, angle_deg):
    """Distance (in cell units) from each pixel to the nearest centre of a
    rotated dot grid. 0 at a dot centre, ~0.707 at a cell corner."""
    h, w = shape
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
    theta = math.radians(angle_deg)
    u = (xx * math.cos(theta) + yy * math.sin(theta)) / float(pitch)
    v = (-xx * math.sin(theta) + yy * math.cos(theta)) / float(pitch)
    du = u - np.round(u)
    dv = v - np.round(v)
    return np.sqrt(du * du + dv * dv)


def _gradient(gray):
    """Sobel gradient magnitude of a float luminance array."""
    p = np.pad(gray, 1, mode="reflect")
    gx = (p[2:, 2:] + 2.0 * p[2:, 1:-1] + p[2:, :-2]
          - p[:-2, 2:] - 2.0 * p[:-2, 1:-1] - p[:-2, :-2])
    gy = (p[2:, 2:] + 2.0 * p[1:-1, 2:] + p[:-2, 2:]
          - p[2:, :-2] - 2.0 * p[1:-1, :-2] - p[:-2, :-2])
    return np.sqrt(gx * gx + gy * gy) / 4.0


def _local_mean(arr, radius):
    """Box mean with a `radius`-px window (integral image, edge-clipped)."""
    radius = int(radius)
    if radius <= 0:
        return arr.astype(np.float32)
    h, w = arr.shape
    integral = np.zeros((h + 1, w + 1), dtype=np.float64)
    integral[1:, 1:] = np.cumsum(np.cumsum(arr, axis=0), axis=1)
    ys, xs = np.arange(h), np.arange(w)
    y0 = np.clip(ys - radius, 0, h)
    y1 = np.clip(ys + radius + 1, 0, h)
    x0 = np.clip(xs - radius, 0, w)
    x1 = np.clip(xs + radius + 1, 0, w)
    total = (integral[y1[:, None], x1[None, :]]
             - integral[y0[:, None], x1[None, :]]
             - integral[y1[:, None], x0[None, :]]
             + integral[y0[:, None], x0[None, :]])
    count = (y1 - y0)[:, None] * (x1 - x0)[None, :]
    return (total / count).astype(np.float32)


def _structure_alpha(gray, params):
    """Regional structure score 0..1 for the screentone gate.

    Combines local luminance standard deviation with local edge density
    (both over the `structure_window` neighbourhood). Flat skin and other
    smooth fills score ~0; so do merely line-structured areas (hair
    strands, folds) — at v3's large window their statistics dilute into
    the surrounding flat field. Only regionally busy texture (dense
    shelving, cluttered backgrounds) scores ~1. The returned alpha is
    the thresholded, softened score: dot screens are multiplied by it,
    so smooth and line-only areas get none.
    """
    win = int(params["structure_window"])
    mean = _local_mean(gray, win)
    var = _local_mean(gray * gray, win) - mean * mean
    std = np.sqrt(np.maximum(var, 0.0))
    std_score = np.clip(
        (std - float(params["structure_std_low"]))
        / max(1.0, float(params["structure_std_high"])
              - float(params["structure_std_low"])), 0.0, 1.0)
    edge = np.clip(_gradient(gray) / float(params["structure_edge_scale"]),
                   0.0, 1.0)
    edge_density = _local_mean(edge, win)
    edge_score = np.clip(
        (edge_density - float(params["structure_edge_low"]))
        / max(0.001, float(params["structure_edge_high"])
              - float(params["structure_edge_low"])), 0.0, 1.0)
    score = np.maximum(std_score, edge_score)
    blur = float(params["structure_blur"])
    if blur > 0:
        score = np.asarray(
            Image.fromarray((score * 255.0).astype(np.uint8)).filter(
                ImageFilter.GaussianBlur(blur)), dtype=np.float32) / 255.0
    return np.clip((score - float(params["structure_threshold"]))
                   / max(0.001, float(params["structure_softness"])),
                   0.0, 1.0)


def _ink_alpha(gray, params):
    """Line-structure response 0..1: Sobel gradient OR'd with a local-min
    filter response (bright pixels next to dark lines), so contours and
    hatching read as ink even where the source line is soft."""
    grad = _gradient(gray)
    size = int(params["ink_min_filter"])
    if size >= 3 and size % 2 == 1:
        local_min = np.asarray(
            Image.fromarray(gray.astype(np.uint8)).filter(
                ImageFilter.MinFilter(size)), dtype=np.float32)
        edge = np.maximum(grad, (gray - local_min) * 2.0)
    else:
        edge = grad
    alpha = np.clip((edge - float(params["ink_threshold"]))
                    / float(params["ink_range"]), 0.0, 1.0)
    return alpha * float(params["ink_strength"])


def apply_bw(img, params):
    """Ink + screentone treatment of one fitted panel (RGB -> RGB).

    Luminance is split into an ink pass (line structure, full resolution)
    and a smoothed tone field. The tone field maps to paper white above
    `white_point` and true black below `black_point` (a strict point, so
    only ink lines and shadow cores crush). Between the points the
    treatment is FLAT (v3): both tone bands render as flat greys
    (`flat_light_value` mid, `flat_deep_value` deep) — the pattern of
    the lightest measured reference doujins, whose mid areas are mostly
    smooth fills. Dot screens are OFF by default (coverage caps 0.0):
    two gate designs still fired across this art's strand-dense hair,
    because local statistics cannot separate a hair thicket from
    background clutter. A spec/panel `bw` block may opt back in, in
    which case screens appear only where the structure gate clears
    (see `_structure_alpha`), at coarse pitch and low coverage caps,
    scaled by the structure alpha so they fade at region boundaries.
    Skin, hair masses, faces, and clothing are flat. The ink pass is
    multiplied in last, so lines stay black over tone.
    """
    gray_img = img.convert("L")
    gray = np.asarray(gray_img, dtype=np.float32)
    blur = float(params["tone_blur"])
    if blur > 0:
        tone = np.asarray(gray_img.filter(
            ImageFilter.GaussianBlur(blur)), dtype=np.float32)
    else:
        tone = gray
    hi = float(params["white_point"])
    lo = float(params["black_point"])
    deep = float(params["deep_threshold"])
    gamma = float(params["tone_gamma"])
    structure = _structure_alpha(gray, params)

    # flat base: white / light grey / deep grey by band, black at the core
    out = np.full(gray.shape, 255.0, dtype=np.float32)
    out = np.where((tone < hi) & (tone >= deep),
                   float(params["flat_light_value"]), out)
    out = np.where((tone < deep) & (tone > lo),
                   float(params["flat_deep_value"]), out)

    mid_band = (tone < hi) & (tone >= deep) & (structure > 0.0)
    if float(params["mid_max_coverage"]) <= 0.0:
        mid_band = np.zeros(gray.shape, dtype=bool)  # screens off (v3 default)
    if mid_band.any():
        frac = np.clip((hi - tone) / max(1.0, hi - deep), 0.0, 1.0) ** gamma
        cov = (float(params["mid_min_coverage"])
               + (float(params["mid_max_coverage"])
                  - float(params["mid_min_coverage"])) * frac) * structure
        radius = np.minimum(np.sqrt(np.maximum(cov, 0.0) / math.pi), 0.55)
        dist = _dot_distance(gray.shape, params["mid_pitch"],
                             params["mid_angle"])
        # structured mid sits on the flat-light base, dots punched black
        out = np.where(mid_band & (dist <= radius), 0.0, out)

    deep_band = (tone < deep) & (tone > lo) & (structure > 0.0)
    if float(params["deep_max_coverage"]) <= 0.0:
        deep_band = np.zeros(gray.shape, dtype=bool)  # screens off (v3 default)
    if deep_band.any():
        frac = np.clip((deep - tone) / max(1.0, deep - lo), 0.0, 1.0)
        cov = (float(params["deep_min_coverage"])
               + (float(params["deep_max_coverage"])
                  - float(params["deep_min_coverage"])) * frac) * structure
        radius = np.minimum(np.sqrt(np.maximum(cov, 0.0) / math.pi), 0.62)
        dist = _dot_distance(gray.shape, params["deep_pitch"],
                              params["deep_angle"])
        out = np.where(deep_band, float(params["deep_base_value"]), out)
        out = np.where(deep_band & (dist <= radius), 0.0, out)

    out = np.where(tone <= lo, 0.0, out)
    ink = _ink_alpha(gray, params)
    out = out * (1.0 - ink)
    return Image.fromarray(np.clip(out, 0, 255).astype(np.uint8),
                           mode="L").convert("RGB")


# ---------------------------------------------------------------- screentone

def apply_tone(canvas, rect, tone):
    """Procedural dot screentone over a panel-relative region of rect."""
    x0, y0, x1, y1 = rect
    pw, ph = x1 - x0, y1 - y0
    region = tone.get("region", [0.0, 0.0, 1.0, 1.0])
    rx0 = x0 + int(region[0] * pw)
    ry0 = y0 + int(region[1] * ph)
    rx1 = x0 + int(region[2] * pw)
    ry1 = y0 + int(region[3] * ph)
    spacing = int(tone.get("spacing", 14))
    radius = int(tone.get("radius", 3))
    alpha = int(tone.get("opacity", 110))
    overlay = Image.new("RGBA", canvas.size, (0, 0, 0, 0))
    d = ImageDraw.Draw(overlay)
    # offset dot grid (45-degree feel via staggered rows)
    row = 0
    yy = ry0 + spacing // 2
    while yy < ry1:
        off = (spacing // 2) if (row % 2) else 0
        xx = rx0 + spacing // 2 + off
        while xx < rx1:
            d.ellipse([xx - radius, yy - radius, xx + radius, yy + radius],
                      fill=(0, 0, 0, alpha))
            xx += spacing
        yy += spacing
        row += 1
    canvas.paste(Image.alpha_composite(canvas.convert("RGBA"), overlay).convert("RGB"),
                 (0, 0))


# ---------------------------------------------------------------- fonts

def load_font(path, size):
    """Load a font with the BASIC layout engine. The estate's M+ Nerd Font
    builds have a corrupt ligature table (RAQM turns 'ff' into symbols);
    BASIC also keeps shaping deterministic across machines."""
    return ImageFont.truetype(path, size, layout_engine=ImageFont.Layout.BASIC)


# ---------------------------------------------------------------- text

def wrap_text(draw, text, font, max_w):
    words = text.split()
    lines, cur = [], ""
    for w in words:
        trial = (cur + " " + w).strip()
        if draw.textlength(trial, font=font) <= max_w or not cur:
            cur = trial
        else:
            lines.append(cur)
            cur = w
    if cur:
        lines.append(cur)
    return lines


def fit_font(draw, text, font_path, start_size, max_w, max_h, min_size=14):
    """Largest font size (<= start_size) whose wrapped text fits the box.

    Retained for the legacy box fit; balloon lettering uses
    fit_balloon_text, which fits by shape geometry and fails closed.
    """
    size = start_size
    while size > min_size:
        font = load_font(font_path, size)
        lines = wrap_text(draw, text, font, max_w)
        asc, desc = font.getmetrics()
        lh = asc + desc
        if lh * len(lines) <= max_h:
            return font, lines, lh
        size -= 2
    font = load_font(font_path, min_size)
    return font, wrap_text(draw, text, font, max_w), sum(font.getmetrics())


def fit_balloon_text(draw, text, font_path, start_size, region_w, region_h,
                     profile=None, min_size=14, ctx="balloon"):
    """Shrink/wrap search: the largest size <= start_size whose wrapped
    text block fits the balloon's inner region (region_w x region_h px).

    `profile`, when given, maps a line's centre offset from the balloon
    centre (px, signed) to the maximum line width the shape allows at
    that height (ellipse/cloud chords) — a block that fits the
    inscribed rectangle but spills past a chord still fails the size.

    FAILS CLOSED: raises LetteringError (TextFitError) when no size
    down to min_size fits. Never returns an overflowing layout.
    """
    floor = min(min_size, start_size)
    size = start_size
    while True:
        font = load_font(font_path, size)
        lines = wrap_text(draw, text, font, region_w)
        asc, desc = font.getmetrics()
        lh = asc + desc
        total_h = lh * len(lines)
        ok = total_h <= region_h
        if ok and profile is not None:
            for i, line in enumerate(lines):
                ly = -total_h / 2 + lh * (i + 0.5)
                if draw.textlength(line, font=font) > profile(ly):
                    ok = False
                    break
        if ok:
            return font, lines, lh
        if size <= floor:
            break
        size = max(floor, size - 2)
    raise LetteringError(
        f"TextFitError: {ctx} text does not fit its balloon at min "
        f"font size {floor} (region {int(region_w)}x{int(region_h)} px): "
        f"{text[:48]!r}")


def draw_centered(draw, cx, cy, lines, font, lh, fill=(0, 0, 0)):
    total_h = lh * len(lines)
    y = cy - total_h / 2
    for line in lines:
        w = draw.textlength(line, font=font)
        draw.text((cx - w / 2, y), line, font=font, fill=fill)
        y += lh


# ---------------------------------------------------------------- balloons
#
# Lettering v2 model. A balloon's effective TYPE comes from its `type`
# field, falling back to the legacy `kind` (speech -> speech,
# narration -> narration, internal -> internal). The five types:
#
#   speech    ellipse (the v1 shape; the default)
#   thought   scalloped cloud; tail defaults to a bubble trail (dots)
#   narration rectangle box (the v1 narration shape)
#   internal  internal-monologue box: borderless soft (rounded, no
#             outline) — the corpus convention is an untailed carrier
#   shout     jagged burst polygon
#
# Tails: `tail_to` (panel-relative speaker point) + `tail_style` in
# {straight (default), curved, dots, none}; thought defaults to dots.
# Text is fitted by shape geometry via fit_balloon_text and fails
# closed. Placement assistance nudges balloons off the panel focal
# point (see assist_placement).

BALLOON_TYPES = ("speech", "thought", "narration", "internal", "shout")
KIND_TO_TYPE = {"speech": "speech", "narration": "narration",
                "internal": "internal"}
TAIL_STYLES = ("straight", "curved", "dots", "none")
# fixed jagged-outline jitter (deterministic; no RNG anywhere in lettering)
_JAGGED_JITTER = (0.3, 0.9, 0.1, 0.7, 0.5, 1.0, 0.2, 0.8, 0.4, 0.6,
                  0.0, 0.85, 0.25, 0.65, 0.45, 0.95, 0.15, 0.75, 0.55, 0.35)


def resolve_balloon_type(balloon, panel_id, index):
    """Effective balloon type, failing closed on unknown values."""
    kind = balloon.get("kind", "speech")
    if kind == "sfx":
        return "sfx"
    btype = balloon.get("type")
    if btype is None:
        if kind not in KIND_TO_TYPE:
            raise LetteringError(
                f"UnknownBalloonKind: {kind!r} (panel {panel_id}, "
                f"balloon {index})")
        btype = KIND_TO_TYPE[kind]
    if btype not in BALLOON_TYPES:
        raise LetteringError(
            f"UnknownBalloonType: {btype!r} (panel {panel_id}, "
            f"balloon {index}); expected one of {', '.join(BALLOON_TYPES)}")
    return btype


def resolve_tail_style(balloon, btype, panel_id, index):
    style = balloon.get("tail_style")
    if style is None:
        style = "dots" if btype == "thought" else "straight"
    if style not in TAIL_STYLES:
        raise LetteringError(
            f"UnknownTailStyle: {style!r} (panel {panel_id}, balloon "
            f"{index}); expected one of {', '.join(TAIL_STYLES)}")
    return style


def balloon_geom(rect, balloon):
    """Balloon centre and size in page pixels."""
    x0, y0, x1, y1 = rect
    pw, ph = x1 - x0, y1 - y0
    cx = x0 + balloon["center"][0] * pw
    cy = y0 + balloon["center"][1] * ph
    return cx, cy, balloon["size"][0] * pw, balloon["size"][1] * ph


def _cloud_metrics(bw, bh):
    """(bump radius, inner ellipse radii) for a thought cloud in a
    bw x bh spec box; the bumps sit on the inner ellipse so the whole
    cloud stays inside the box."""
    r = min(bw, bh) * 0.16
    return r, bw / 2 - r, bh / 2 - r


def text_region(btype, bw, bh):
    """(region_w, region_h, profile) — the shape's text-fit geometry.

    profile(dy) -> max line width (px) at centre-offset dy, for the
    round shapes; None for the boxes (rectangle check only).
    """
    if btype == "speech":
        a, b = bw / 2, bh / 2

        def profile(dy, a=a, b=b):
            t = min(1.0, abs(dy) / max(1.0, b))
            return 2 * a * math.sqrt(max(0.0, 1 - t * t)) * 0.97
        return bw * 0.70, bh * 0.70, profile
    if btype == "thought":
        _, a, b = _cloud_metrics(bw, bh)

        def profile(dy, a=a, b=b):
            t = min(1.0, abs(dy) / max(1.0, b))
            return 2 * a * math.sqrt(max(0.0, 1 - t * t)) * 0.97
        return 2 * a / math.sqrt(2) * 0.96, 2 * b / math.sqrt(2) * 0.96, profile
    if btype == "shout":
        return bw * 0.58, bh * 0.58, None
    if btype == "narration":
        return bw * 0.86, bh * 0.80, None
    if btype == "internal":
        return bw * 0.88, bh * 0.84, None
    raise AssertionError(btype)  # resolve_balloon_type gates this


def _draw_tail_straight(draw, cx, cy, bw, bh, tx, ty):
    dx, dy = tx - cx, ty - cy
    dist = max(1.0, math.hypot(dx, dy))
    ux, uy = dx / dist, dy / dist
    px, py = -uy, ux  # perpendicular
    spread = min(bw, bh) * 0.16
    base_cx, base_cy = cx + ux * bw * 0.32, cy + uy * bh * 0.32
    p1 = (base_cx + px * spread, base_cy + py * spread)
    p2 = (base_cx - px * spread, base_cy - py * spread)
    draw.polygon([p1, p2, (tx, ty)], fill=(255, 255, 255))
    draw.line([p1, (tx, ty)], fill=(0, 0, 0), width=4)
    draw.line([p2, (tx, ty)], fill=(0, 0, 0), width=4)


def _draw_tail_curved(draw, cx, cy, bw, bh, tx, ty, curve):
    """Tapered tail along a quadratic Bezier from inside the balloon
    to the speaker point. `curve` (spec `tail_curve`, default 0.3)
    bends the path sideways, in units of the tail length."""
    dx, dy = tx - cx, ty - cy
    dist = max(1.0, math.hypot(dx, dy))
    ux, uy = dx / dist, dy / dist
    px, py = -uy, ux
    spread = min(bw, bh) * 0.16
    sx, sy = cx + ux * bw * 0.30, cy + uy * bh * 0.30
    mx, my = (sx + tx) / 2 + px * curve * dist * 0.5, \
        (sy + ty) / 2 + py * curve * dist * 0.5
    n = 16
    left, right = [], []
    for i in range(n + 1):
        t = i / n
        bx = (1 - t) ** 2 * sx + 2 * (1 - t) * t * mx + t ** 2 * tx
        by = (1 - t) ** 2 * sy + 2 * (1 - t) * t * my + t ** 2 * ty
        gx = 2 * (1 - t) * (mx - sx) + 2 * t * (tx - mx)
        gy = 2 * (1 - t) * (my - sy) + 2 * t * (ty - my)
        gl = max(1.0, math.hypot(gx, gy))
        nx, ny = -gy / gl, gx / gl
        half = spread * (1 - t) + 1.5 * t
        left.append((bx + nx * half, by + ny * half))
        right.append((bx - nx * half, by - ny * half))
    draw.polygon(left + right[::-1], fill=(255, 255, 255))
    draw.line(left, fill=(0, 0, 0), width=4, joint="curve")
    draw.line(right, fill=(0, 0, 0), width=4, joint="curve")


def _draw_tail_dots(draw, cx, cy, bw, bh, tx, ty):
    """Thought trail: three shrinking circles from the balloon edge
    toward the thinker (the corpus thought-bubble convention)."""
    dx, dy = tx - cx, ty - cy
    dist = max(1.0, math.hypot(dx, dy))
    ux, uy = dx / dist, dy / dist
    # start at the ellipse edge in the target direction
    t = 1.0 / max(1e-6, math.hypot(ux / max(1.0, bw / 2),
                                   uy / max(1.0, bh / 2)))
    ex, ey = cx + ux * t, cy + uy * t
    r0 = min(bw, bh) * 0.075
    for i, frac in enumerate((0.16, 0.36, 0.54)):
        r = r0 * (1.0 - 0.24 * i)
        px_, py_ = ex + dx * frac, ey + dy * frac
        draw.ellipse([px_ - r, py_ - r, px_ + r, py_ + r],
                     fill=(255, 255, 255), outline=(0, 0, 0), width=3)


def _draw_shape(draw, btype, cx, cy, bw, bh):
    box = [cx - bw / 2, cy - bh / 2, cx + bw / 2, cy + bh / 2]
    if btype == "speech":
        draw.ellipse(box, fill=(255, 255, 255), outline=(0, 0, 0), width=4)
    elif btype == "narration":
        draw.rectangle(box, fill=(255, 255, 255), outline=(0, 0, 0),
                       width=4)
    elif btype == "internal":
        # borderless soft box: white fill, rounded corners, no outline
        draw.rounded_rectangle(box, radius=min(bw, bh) * 0.10,
                               fill=(255, 255, 255))
    elif btype == "thought":
        r, a, b = _cloud_metrics(bw, bh)
        per = math.pi * (3 * (a + b)
                         - math.sqrt((3 * a + b) * (a + 3 * b)))
        n = max(8, int(per / (r * 1.30)))
        for i in range(n):
            ang = 2 * math.pi * i / n
            px_, py_ = cx + a * math.cos(ang), cy + b * math.sin(ang)
            draw.ellipse([px_ - r, py_ - r, px_ + r, py_ + r],
                         fill=(255, 255, 255), outline=(0, 0, 0), width=4)
        # inner fill covers the bumps' inward arcs, leaving a clean cloud
        draw.ellipse([cx - a, cy - b, cx + a, cy + b],
                     fill=(255, 255, 255))
    elif btype == "shout":
        spikes = 14
        pts = []
        for i in range(spikes * 2):
            ang = 2 * math.pi * i / (spikes * 2)
            jitter = _JAGGED_JITTER[i % len(_JAGGED_JITTER)]
            if i % 2 == 0:
                f = 0.96 + 0.06 * jitter
            else:
                f = 0.78 + 0.05 * jitter
            pts.append((cx + math.cos(ang) * bw / 2 * f,
                        cy + math.sin(ang) * bh / 2 * f))
        draw.polygon(pts, fill=(255, 255, 255), outline=(0, 0, 0), width=4)


def _covers_focal(btype, cxr, cyr, bwr, bhr, fx, fy, margin=0.015):
    """Does the balloon shape (panel-relative geometry) cover the
    panel-relative focal point? Round shapes use the ellipse test,
    boxes the rectangle test."""
    dx = abs(fx - cxr)
    dy = abs(fy - cyr)
    if btype in ("narration", "internal"):
        return dx <= bwr / 2 + margin and dy <= bhr / 2 + margin
    ex = dx / max(1e-6, bwr / 2 + margin)
    ey = dy / max(1e-6, bhr / 2 + margin)
    return ex * ex + ey * ey <= 1.0


def assist_placement(balloon, btype, focal, panel_id, index, log):
    """Keep-off-face placement assistance. If the balloon would cover
    the panel focal point, search deterministic candidate shifts
    (away-from-focal first, then cardinals, then diagonals; growing
    steps) for the first position that stays inside the panel and
    clears the focal. Returns a possibly-adjusted copy of the balloon;
    every outcome is written to the build log."""
    if focal is None or not balloon.get("nudge", True):
        return balloon
    cxr, cyr = balloon["center"]
    bwr, bhr = balloon["size"]
    fx = min(1.0, max(0.0, focal[0]))
    fy = min(1.0, max(0.0, focal[1]))
    if not _covers_focal(btype, cxr, cyr, bwr, bhr, fx, fy):
        return balloon
    ax, ay = cxr - fx, cyr - fy
    alen = math.hypot(ax, ay)
    away = (ax / alen, ay / alen) if alen > 1e-6 else (0.0, -1.0)
    dirs = [away, (0.0, -1.0), (0.0, 1.0), (-1.0, 0.0), (1.0, 0.0),
            (-0.7071, -0.7071), (0.7071, -0.7071),
            (-0.7071, 0.7071), (0.7071, 0.7071)]
    inset = 0.004
    for dx, dy in dirs:
        step = 0.02
        while step <= 0.60:
            nx, ny = cxr + dx * step, cyr + dy * step
            if (nx - bwr / 2 < inset or nx + bwr / 2 > 1 - inset
                    or ny - bhr / 2 < inset or ny + bhr / 2 > 1 - inset):
                break  # further steps in this direction only get worse
            if not _covers_focal(btype, nx, ny, bwr, bhr, fx, fy):
                moved = dict(balloon)
                moved["center"] = [round(nx, 4), round(ny, 4)]
                log.append(
                    f"nudge panel={panel_id} balloon={index} type={btype} "
                    f"center ({cxr:.3f},{cyr:.3f}) -> ({nx:.3f},{ny:.3f}) "
                    f"(focal {fx:.3f},{fy:.3f} clearance)")
                return moved
            step += 0.02
    log.append(
        f"nudge-failed panel={panel_id} balloon={index} type={btype} "
        f"center ({cxr:.3f},{cyr:.3f}) covers focal ({fx:.3f},{fy:.3f}); "
        f"no in-panel clearance found, left in place")
    return balloon


def draw_balloon(draw, rect, balloon, btype, font_path, panel_id, index):
    """Draw one lettering balloon (any v2 type) with fitted text."""
    x0, y0, x1, y1 = rect
    pw, ph = x1 - x0, y1 - y0
    cx, cy, bw, bh = balloon_geom(rect, balloon)
    tail = balloon.get("tail_to")
    if tail:
        style = resolve_tail_style(balloon, btype, panel_id, index)
        tx = x0 + tail[0] * pw
        ty = y0 + tail[1] * ph
        if style == "straight":
            _draw_tail_straight(draw, cx, cy, bw, bh, tx, ty)
        elif style == "curved":
            _draw_tail_curved(draw, cx, cy, bw, bh, tx, ty,
                              float(balloon.get("tail_curve", 0.3)))
        elif style == "dots":
            _draw_tail_dots(draw, cx, cy, bw, bh, tx, ty)
    _draw_shape(draw, btype, cx, cy, bw, bh)
    region_w, region_h, profile = text_region(btype, bw, bh)
    probe = ImageDraw.Draw(Image.new("RGB", (8, 8)))
    font, lines, lh = fit_balloon_text(
        probe, balloon["text"], font_path,
        balloon.get("font_size", 44), region_w, region_h, profile,
        min_size=balloon.get("min_font_size", 14),
        ctx=f"panel {panel_id} balloon {index} ({btype})")
    draw_centered(draw, cx, cy, lines, font, lh)


def draw_sfx(draw, rect, balloon, font_path):
    x0, y0, x1, y1 = rect
    pw, ph = x1 - x0, y1 - y0
    cx = x0 + balloon["center"][0] * pw
    cy = y0 + balloon["center"][1] * ph
    size = balloon.get("font_size", 72)
    probe = ImageDraw.Draw(Image.new("RGB", (8, 8)))
    font = load_font(font_path, size)
    while size > 18 and probe.textlength(balloon["text"], font=font) > pw * 0.92:
        size -= 4
        font = load_font(font_path, size)
    angle = balloon.get("angle", 0)
    if angle:
        tmp = Image.new("RGBA", (int(pw), int(ph)), (0, 0, 0, 0))
        td = ImageDraw.Draw(tmp)
        w = td.textlength(balloon["text"], font=font)
        asc, desc = font.getmetrics()
        td.text(((pw - w) / 2, (ph - (asc + desc)) / 2), balloon["text"],
                font=font, fill=(0, 0, 0, 255),
                stroke_width=3, stroke_fill=(255, 255, 255, 255))
        tmp = tmp.rotate(angle, resample=Image.BICUBIC, center=(pw / 2, ph / 2))
        return ("sfx_layer", tmp, (x0, y0))
    w = draw.textlength(balloon["text"], font=font)
    asc, desc = font.getmetrics()
    draw.text((cx - w / 2, cy - (asc + desc) / 2), balloon["text"], font=font,
              fill=(0, 0, 0), stroke_width=3, stroke_fill=(255, 255, 255))
    return None


# ---------------------------------------------------------------- main

def render(spec, art_root, log=None):
    if log is None:
        log = []
    page = spec["page"]
    canvas = Image.new("RGB", (page["width"], page["height"]),
                       page.get("background", "#ffffff"))
    draw = ImageDraw.Draw(canvas)
    rects = compute_panels(spec)
    border_w = page.get("border_width", 7)
    fonts = spec.get("font", {})
    base = os.path.dirname(os.path.abspath(__file__))
    def font_path(key, default):
        p = fonts.get(key, default)
        return p if os.path.isabs(p) else os.path.join(art_root, p)
    dialogue_font = font_path("dialogue", "fonts/MPlus1c-Bold.ttf")
    sfx_font = font_path("sfx", "fonts/MPlus1p-Heavy.ttf")
    pending_layers = []
    for row in spec["rows"]:
        for panel in row["panels"]:
            rect = rects[panel["id"]]
            x0, y0, x1, y1 = rect
            art = panel.get("art")
            focal_pt = None
            if art:
                path = art["file"]
                if not os.path.isabs(path):
                    path = os.path.join(art_root, path)
                img = Image.open(path).convert("RGB")
                focal_pt = panel_focal_point(
                    img.size, rect, tuple(art.get("focal", [0.5, 0.5])),
                    art.get("zoom", 1.0))
                fitted = fit_art(img, rect, tuple(art.get("focal", [0.5, 0.5])),
                                 art.get("zoom", 1.0))
                if resolve_tone_mode(spec, panel) == "bw":
                    fitted = apply_bw(fitted, bw_params(spec, panel))
                canvas.paste(fitted, (x0, y0))
                draw = ImageDraw.Draw(canvas)
            if panel.get("tone"):
                apply_tone(canvas, rect, panel["tone"])
                draw = ImageDraw.Draw(canvas)
            for bi, balloon in enumerate(panel.get("balloons", [])):
                btype = resolve_balloon_type(balloon, panel["id"], bi)
                if btype == "sfx":
                    layer = draw_sfx(draw, rect, balloon, sfx_font)
                    if layer:
                        pending_layers.append(layer)
                else:
                    balloon = assist_placement(balloon, btype, focal_pt,
                                               panel["id"], bi, log)
                    draw_balloon(draw, rect, balloon, btype, dialogue_font,
                                 panel["id"], bi)
                draw = ImageDraw.Draw(canvas)
            draw.rectangle([x0, y0, x1 - 1, y1 - 1], outline=(0, 0, 0),
                           width=border_w)
    for _, layer_img, pos in pending_layers:
        canvas.paste(Image.alpha_composite(
            canvas.crop((pos[0], pos[1], pos[0] + layer_img.size[0],
                         pos[1] + layer_img.size[1])).convert("RGBA"),
            layer_img).convert("RGB"), pos)
    return canvas


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("spec")
    ap.add_argument("out")
    ap.add_argument("--art-root", default=None)
    args = ap.parse_args(argv)
    with open(args.spec, "r", encoding="utf-8") as fh:
        spec = json.load(fh)
    art_root = args.art_root or os.path.dirname(os.path.abspath(args.spec))
    log = []
    try:
        img = render(spec, art_root, log)
    except LetteringError as exc:
        print(f"error: {exc}", file=sys.stderr)
        return 2
    for line in log:
        print(line)
    img.save(args.out, format="PNG")
    print(f"wrote {args.out} ({img.size[0]}x{img.size[1]})")
    return 0


if __name__ == "__main__":
    sys.exit(main())
