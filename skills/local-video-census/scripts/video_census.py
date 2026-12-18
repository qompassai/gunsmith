#!/usr/bin/env python3
"""video_census.py — a deterministic census of a video file.

The instrument the fathom video audit (2026-11-30) had to improvise by
hand: stream/format census, cut census, cadence (duplicate-frame)
census, active-area geometry over time, audio census (loudness, true
peak, silence map), and captioned evidence stills. One structured
census out: JSON (machine) + Markdown (human), fathom style — every
number carries its method, and anything that could not be measured is
reported as NOT MEASURED, never estimated silently.

Fully local: ffprobe/ffmpeg + stdlib Python. File analysis only;
nothing is ever played aloud (estate audio-silence rule).

Alignment with the estate media-QA gate (local-media-qa-gate): the
loudness/true-peak/LRA numbers come from the same instrument the gate
uses (ffmpeg `ebur128=peak=true` summary), and the silence map uses
the gate's silencedetect floor (noise=-50dB). Where the audit used
slightly different settings (silencedetect -45 dB / 0.7 s, loudnorm
analysis), the census adopts the gate's, so census numbers and gate
numbers are directly comparable. The census reports measurements
only — it renders no PASS/FAIL delivery verdict; that is the gate's
job and the Owner's eye's job.

Exit codes: 0 = census produced; 2 = file missing or unprobable
(fail-closed, mirroring the gate).
"""

import argparse
import hashlib
import json
import math
import os
import re
import statistics
import subprocess
import sys

VERSION = "1.0.0"

# --- Method constants (stated in every output; do not hide) -----------------
SCENE_THRESHOLD_DEFAULT = 0.5     # ffmpeg scene score; the audit's editorial-cut line
CADENCE_BANDS = {                 # duplicate-pair ratio -> classification
    "full_cadence_max": 0.02,     # < 2% duplicates: effectively every frame unique
    "mixed_max": 0.40,            # 2-40%: held frames present but motion dominates
    # >= 40%: held-frame dominant (on-twos at 24 fps reads ~0.50, on-threes ~0.67)
}
GEOMETRY_SAMPLE_FPS_DEFAULT = 2.0  # cropdetect sampling rate for the geometry census
CROPDETECT_LIMIT = 24              # cropdetect black-level threshold (of 255)
CROPDETECT_ROUND = 2               # cropdetect coordinate rounding
BLACKDETECT_MIN_DUR = 0.4          # seconds — aligned with local-media-qa-gate
BLACKDETECT_PIX_TH = 0.10          # aligned with local-media-qa-gate
SILENCE_NOISE_DB = "-50dB"         # aligned with local-media-qa-gate
SILENCE_MIN_DUR = 0.4              # seconds — the gate's silencedetect d=
STILL_CLASS = ("evidence/measurement frame — extracted by the census "
               "for verification; not a quality verdict")


def run(cmd, **kw):
    return subprocess.run(cmd, capture_output=True, text=True, **kw)


def tool_version(binary):
    out = run([binary, "-version"]).stdout.splitlines()
    return out[0].strip() if out else "unknown"


def sha256_of(path):
    h = hashlib.sha256()
    with open(path, "rb") as fh:
        for chunk in iter(lambda: fh.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def frac(text):
    """Parse an ffprobe rational 'num/den' (or plain number) to float."""
    if text is None:
        return None
    if "/" in str(text):
        num, den = str(text).split("/", 1)
        den = float(den)
        return float(num) / den if den else None
    try:
        return float(text)
    except (TypeError, ValueError):
        return None


# --- Census passes -----------------------------------------------------------

def probe(path):
    proc = run(["ffprobe", "-v", "error", "-print_format", "json",
                "-show_format", "-show_streams", path])
    if proc.returncode != 0:
        return None, proc.stderr.strip()
    return json.loads(proc.stdout), ""


def cut_census(path, threshold):
    """Shot boundaries via ffmpeg scene detection at a stated threshold."""
    vf = "select='gt(scene\\,%.4f)',metadata=print" % threshold
    proc = run(["ffmpeg", "-v", "info", "-i", path, "-map", "0:v:0",
                "-vf", vf, "-an", "-f", "null", "-"])
    cuts = []
    pending_t = None
    for line in proc.stderr.splitlines():
        m = re.search(r"frame:\d+\s+pts:\d+\s+pts_time:([\d.]+)", line)
        if m and "metadata" in line:
            pending_t = float(m.group(1))
            continue
        m = re.search(r"lavfi\.scene_score=([\d.]+)", line)
        if m and pending_t is not None:
            cuts.append({"t_s": round(pending_t, 4),
                         "scene_score": float(m.group(1))})
            pending_t = None
    return cuts


def cadence_census(path):
    """Duplicate-frame ratio via framemd5 over the decoded video stream."""
    proc = run(["ffmpeg", "-v", "error", "-i", path, "-map", "0:v:0",
                "-f", "framemd5", "-"])
    hashes = []
    for line in proc.stdout.splitlines():
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        parts = [p.strip() for p in line.split(",")]
        if len(parts) >= 6:
            hashes.append(parts[-1])
    total = len(hashes)
    if total < 2:
        return None, "framemd5 yielded %d frames" % total
    dup = sum(1 for a, b in zip(hashes, hashes[1:]) if a == b)
    ratio = dup / (total - 1)
    if ratio < CADENCE_BANDS["full_cadence_max"]:
        klass = "full-cadence"
    elif ratio < CADENCE_BANDS["mixed_max"]:
        klass = "mixed cadence (held frames present)"
    else:
        klass = "held-frame dominant"
    return {
        "frames_decoded": total,
        "consecutive_pairs": total - 1,
        "duplicate_pairs": dup,
        "duplicate_ratio": round(ratio, 6),
        "duplicate_percent": round(100.0 * ratio, 3),
        "classification": klass,
        "bands": {
            "full-cadence": "duplicate ratio < %s" % CADENCE_BANDS["full_cadence_max"],
            "mixed": "%s <= ratio < %s" % (CADENCE_BANDS["full_cadence_max"],
                                           CADENCE_BANDS["mixed_max"]),
            "held-frame dominant": "ratio >= %s" % CADENCE_BANDS["mixed_max"],
        },
        "method": "ffmpeg framemd5 over decoded frames; a pair counts as "
                  "duplicate when consecutive frame hashes are identical. "
                  "Calibration note: a literally frozen source encoded "
                  "lossily (x264 default) reads ~0.81, not ~1.0 — encoder "
                  "reconstruction varies between keyframe and copied "
                  "frames — while the same source encoded losslessly "
                  "reads ~0.99; both sit far inside the held-frame band, "
                  "so the classification is robust to encode loss",
    }, None


def black_segments(path):
    vf = "blackdetect=d=%s:pix_th=%s" % (BLACKDETECT_MIN_DUR, BLACKDETECT_PIX_TH)
    proc = run(["ffmpeg", "-v", "info", "-i", path, "-map", "0:v:0",
                "-vf", vf, "-an", "-f", "null", "-"])
    segs = []
    for m in re.finditer(
            r"black_start:([\d.]+)\s+black_end:([\d.]+)\s+black_duration:([\d.]+)",
            proc.stderr):
        segs.append({"start_s": round(float(m.group(1)), 4),
                     "end_s": round(float(m.group(2)), 4),
                     "duration_s": round(float(m.group(3)), 4)})
    return segs


def geometry_census(path, sample_fps, canvas_w, canvas_h, blacks, duration,
                    stated_fps):
    """Active-area box over time: cropdetect on every Kth frame
    (K = round(stated_fps / sample_fps)); cropdetect's own per-frame
    timestamps are the sample times (verified identical to showinfo's
    pts_time). Measured instrument behaviour: cropdetect does not log
    its first two sampled frames (warm-up), so when the first logged
    sample lands within two sample intervals of t=0 the first segment
    is extended back to 0 with that sample's box, and the method text
    says so. Samples inside blackdetect segments are reported black."""
    if not stated_fps:
        return None, "no stated fps to derive the sampling stride from"
    stride = max(1, int(round(stated_fps / sample_fps)))
    vf = ("select='not(mod(n\\,%d))',cropdetect=limit=%d:round=%d"
          % (stride, CROPDETECT_LIMIT, CROPDETECT_ROUND))
    proc = run(["ffmpeg", "-v", "info", "-i", path, "-map", "0:v:0",
                "-vf", vf, "-an", "-f", "null", "-"])
    samples = []
    for line in proc.stderr.splitlines():
        if "cropdetect" not in line:
            continue
        mt = re.search(r"\bt:([\d.]+)\s", line)
        m = re.search(r"crop=(\d+):(\d+):(\d+):(\d+)", line)
        if not (mt and m):
            continue
        t = float(mt.group(1))
        w, h, x, y = (int(m.group(i)) for i in range(1, 5))
        box = {"x": x, "y": y, "w": w, "h": h}
        if any(s["start_s"] <= t < s["end_s"] for s in blacks):
            box = None  # black frame: no active area
        samples.append((t, box))
    if not samples:
        return None, "cropdetect yielded no samples"
    step = stride / stated_fps
    if 0 < samples[0][0] <= 2 * step:
        samples.insert(0, (0.0, samples[0][1]))
    segments = []
    cur_box, cur_start = samples[0][1], samples[0][0]
    last_t = samples[0][0]
    for t, box in samples[1:]:
        if box != cur_box:
            segments.append(_seg(cur_start, t, cur_box, canvas_w, canvas_h))
            cur_box, cur_start = box, t
        last_t = t
    segments.append(_seg(cur_start, min(last_t + step, duration or last_t + step),
                         cur_box, canvas_w, canvas_h))
    boxes = [json.dumps(s["box"], sort_keys=True) for s in segments if s["box"]]
    modal = None
    if boxes:
        best = max(set(boxes), key=boxes.count)
        modal = json.loads(best)
    return {
        "canvas": {"w": canvas_w, "h": canvas_h},
        "sample_fps_target": sample_fps,
        "sample_stride_frames": stride,
        "sample_interval_s": round(step, 4),
        "boundary_accuracy_s": round(step, 4),
        "samples": len(samples),
        "segments": segments,
        "modal_active_box": modal,
        "method": ("ffmpeg cropdetect (limit=%d, round=%d) on every %dth "
                   "frame (stride from stated fps %s, target %s samples/s); "
                   "cropdetect logs from its 3rd sampled frame (warm-up) — "
                   "a first segment starting within two intervals of t=0 "
                   "is extended to 0 with the first measured box; samples "
                   "inside blackdetect segments (d=%ss, pix_th=%s) are "
                   "reported as black (no active area); segment boundaries "
                   "are accurate to one sample interval"
                   % (CROPDETECT_LIMIT, CROPDETECT_ROUND, stride, stated_fps,
                      sample_fps, BLACKDETECT_MIN_DUR, BLACKDETECT_PIX_TH)),
    }, None


def _seg(start, end, box, canvas_w, canvas_h):
    full = (box is not None and box["x"] == 0 and box["y"] == 0
            and box["w"] == canvas_w and box["h"] == canvas_h)
    return {"start_s": round(start, 4), "end_s": round(end, 4),
            "duration_s": round(end - start, 4),
            "box": box, "black": box is None, "full_frame": full}


def audio_census(path, duration):
    """Loudness / true peak / LRA via ebur128 (the media-QA gate's
    instrument) + the silence map via silencedetect at the gate's floor."""
    af = "silencedetect=noise=%s:d=%s,ebur128=peak=true" % (
        SILENCE_NOISE_DB, SILENCE_MIN_DUR)
    proc = run(["ffmpeg", "-v", "info", "-i", path, "-map", "0:a:0",
                "-af", af, "-vn", "-f", "null", "-"])
    err = proc.stderr
    starts = [float(x) for x in re.findall(r"silence_start:\s*([\d.]+)", err)]
    ends = [(float(a), float(b)) for a, b in re.findall(
        r"silence_end:\s*([\d.]+)\s*\|\s*silence_duration:\s*([\d.]+)", err)]
    segments = []
    for i, s in enumerate(starts):
        if i < len(ends):
            e, d = ends[i]
        else:  # silence running to EOF without a printed end
            e, d = duration, (duration - s if duration else None)
        segments.append({"start_s": round(s, 4), "end_s": round(e, 4),
                         "duration_s": round(d, 4) if d is not None else None})
    summary = err.split("Summary:")[-1] if "Summary:" in err else ""
    lufs = re.search(r"\bI:\s+(-?[\d.]+)\s+LUFS", summary)
    lra = re.search(r"\bLRA:\s+(-?[\d.]+)\s+LU", summary)
    peak = re.search(r"\bPeak:\s+(-?[\d.]+|-inf)\s+dBFS", summary)
    if not (lufs and peak):
        return None, "ebur128 summary not parseable"
    return {
        "integrated_lufs": float(lufs.group(1)),
        "loudness_range_lu": float(lra.group(1)) if lra else None,
        "true_peak_dbtp": (None if peak.group(1) == "-inf"
                           else float(peak.group(1))),
        "silence_segments": segments,
        "silence_segment_count": len(segments),
        "longest_silence_s": (max((s["duration_s"] or 0) for s in segments)
                              if segments else 0.0),
        "total_silence_s": round(sum(s["duration_s"] or 0 for s in segments), 4),
        "method": ("ffmpeg ebur128=peak=true summary (same instrument as "
                   "local-media-qa-gate loudness/true_peak checks); "
                   "silencedetect noise=%s d=%ss (the gate's floor and "
                   "minimum); true peak reported as dBTP from the ebur128 "
                   "oversampled peak" % (SILENCE_NOISE_DB, SILENCE_MIN_DUR)),
    }, None


def extract_still(path, t, out_path):
    proc = run(["ffmpeg", "-v", "error", "-ss", "%.4f" % t, "-i", path,
                "-frames:v", "1", "-q:v", "2", out_path, "-y"])
    return proc.returncode == 0 and os.path.exists(out_path)


def plan_stills(cuts, geometry, duration):
    """Census-significant timestamps: first frame, the densest cut
    window's first cut, and each non-full-frame geometry segment."""
    plan = [{"t_s": 0.0, "reason": "first frame"}]
    if cuts:
        best_t, best_n = None, -1
        ts = [c["t_s"] for c in cuts]
        for i, t in enumerate(ts):
            n = sum(1 for u in ts[i:] if u < t + 5.0)
            if n > best_n:
                best_t, best_n = t, n
        plan.append({"t_s": best_t,
                     "reason": "cut-dense moment (%d cuts in the 5 s window "
                               "starting here)" % best_n})
    if geometry:
        for s in geometry["segments"]:
            if s["full_frame"]:
                continue
            mid = round((s["start_s"] + s["end_s"]) / 2.0, 4)
            kind = "black segment" if s["black"] else (
                "active-area segment %sx%s at (%s,%s)"
                % (s["box"]["w"], s["box"]["h"], s["box"]["x"], s["box"]["y"]))
            plan.append({"t_s": mid, "reason": "%s midpoint" % kind})
    # de-duplicate near-identical timestamps, cap at 8 stills
    plan.sort(key=lambda p: p["t_s"])
    out = []
    for p in plan:
        if all(abs(p["t_s"] - q["t_s"]) > 0.25 for q in out):
            out.append(p)
    return out[:8]


# --- Report rendering ---------------------------------------------------------

def fmt_num(x, digits=3):
    if x is None:
        return "NOT MEASURED"
    if isinstance(x, float):
        return ("%.*f" % (digits, x)).rstrip("0").rstrip(".") or "0"
    return str(x)


def render_md(c):
    f = c["format"]
    lines = []
    lines.append("# Video Census — %s" % os.path.basename(c["file"]["path"]))
    lines.append("")
    lines.append("Tool: video_census %s · %s · %s"
                 % (c["tool"]["version"], c["tool"]["ffmpeg"],
                    c["tool"]["ffprobe"]))
    lines.append("File: `%s`  " % c["file"]["path"])
    lines.append("SHA-256: `%s` · size %d bytes"
                 % (c["file"]["sha256"], c["file"]["size_bytes"]))
    lines.append("")
    lines.append("## Format / streams (ffprobe, reported exactly)")
    lines.append("")
    lines.append("| Fact | Value |")
    lines.append("|---|---|")
    lines.append("| Container | %s |" % f.get("format_long_name"))
    lines.append("| Duration | %s s |" % fmt_num(f.get("duration_s")))
    for s in c["streams"]:
        if s["type"] == "video":
            lines.append("| Video | %s, %sx%s, stated fps %s |"
                         % (s["codec"], s["width"], s["height"],
                            fmt_num(s.get("fps_stated"))))
        elif s["type"] == "audio":
            lines.append("| Audio | %s, %s Hz, %s ch |"
                         % (s["codec"], s["sample_rate"], s["channels"]))
        else:
            lines.append("| %s | %s |" % (s["type"], s["codec"]))
    fps = c["fps"]
    lines.append("| FPS stated / measured | %s / %s (%s) |"
                 % (fmt_num(fps["stated"]), fmt_num(fps["measured"]),
                    fps["method"]))
    lines.append("")
    cu = c["cuts"]
    lines.append("## Cut census (ffmpeg scene detection, threshold %s)"
                 % cu["threshold"])
    lines.append("")
    lines.append("| Metric | Value |")
    lines.append("|---|---|")
    lines.append("| Cuts | %d |" % cu["count"])
    lines.append("| Shots | %d |" % cu["shots"])
    lines.append("| Cuts per minute | %s |" % fmt_num(cu["cuts_per_minute"], 2))
    d = cu["shot_length_s"]
    lines.append("| Shot length min / median / mean / max | %s / %s / %s / %s s |"
                 % (fmt_num(d["min"]), fmt_num(d["median"]),
                    fmt_num(d["mean"]), fmt_num(d["max"])))
    lines.append("")
    lines.append("Method: %s" % cu["method"])
    lines.append("")
    ca = c["cadence"]
    lines.append("## Cadence census")
    lines.append("")
    if ca:
        lines.append("| Metric | Value |")
        lines.append("|---|---|")
        lines.append("| Frames decoded | %d |" % ca["frames_decoded"])
        lines.append("| Duplicate consecutive pairs | %d of %d |"
                     % (ca["duplicate_pairs"], ca["consecutive_pairs"]))
        lines.append("| Duplicate ratio | %s (%s%%) |"
                     % (fmt_num(ca["duplicate_ratio"], 6),
                        fmt_num(ca["duplicate_percent"])))
        lines.append("| Classification | %s |" % ca["classification"])
        lines.append("")
        lines.append("Method: %s" % ca["method"])
    else:
        lines.append("NOT MEASURED — %s" % c["cadence_error"])
    lines.append("")
    g = c["geometry"]
    lines.append("## Active-area geometry")
    lines.append("")
    if g:
        lines.append("Canvas %sx%s · sampled every %s frames (boundaries ±%s s)"
                     % (g["canvas"]["w"], g["canvas"]["h"],
                        g["sample_stride_frames"],
                        fmt_num(g["boundary_accuracy_s"], 2)))
        lines.append("")
        lines.append("| Segment | Window (s) | Active box |")
        lines.append("|---|---|---|")
        for i, s in enumerate(g["segments"]):
            if s["black"]:
                box = "black (no active area)"
            else:
                box = "%sx%s at (%s,%s)%s" % (
                    s["box"]["w"], s["box"]["h"], s["box"]["x"], s["box"]["y"],
                    " (full frame)" if s["full_frame"] else "")
            lines.append("| %d | %s – %s | %s |"
                         % (i, fmt_num(s["start_s"], 2), fmt_num(s["end_s"], 2),
                            box))
        lines.append("")
        lines.append("Method: %s" % g["method"])
    else:
        lines.append("NOT MEASURED — %s" % c["geometry_error"])
    lines.append("")
    a = c["audio"]
    lines.append("## Audio census")
    lines.append("")
    if a:
        lines.append("| Metric | Value |")
        lines.append("|---|---|")
        lines.append("| Integrated loudness | %s LUFS |"
                     % fmt_num(a["integrated_lufs"], 2))
        lines.append("| True peak | %s dBTP |"
                     % (fmt_num(a["true_peak_dbtp"], 2)
                        if a["true_peak_dbtp"] is not None else "-inf"))
        lines.append("| Loudness range | %s LU |"
                     % fmt_num(a["loudness_range_lu"], 2))
        lines.append("| Silence segments (>= %ss below %s) | %d · longest %s s · total %s s |"
                     % (SILENCE_MIN_DUR, SILENCE_NOISE_DB,
                        a["silence_segment_count"],
                        fmt_num(a["longest_silence_s"], 2),
                        fmt_num(a["total_silence_s"], 2)))
        for s in a["silence_segments"]:
            lines.append("| Silence | %s – %s s (%s s) |"
                         % (fmt_num(s["start_s"], 2), fmt_num(s["end_s"], 2),
                            fmt_num(s["duration_s"], 2)))
        lines.append("")
        lines.append("Method: %s" % a["method"])
    else:
        lines.append("NOT MEASURED — %s" % c["audio_error"])
    lines.append("")
    lines.append("## Black segments (blackdetect, gate-aligned)")
    lines.append("")
    if c["black_segments"]:
        for s in c["black_segments"]:
            lines.append("- %s – %s s (%s s)"
                         % (fmt_num(s["start_s"], 2), fmt_num(s["end_s"], 2),
                            fmt_num(s["duration_s"], 2)))
    else:
        lines.append("- none at d=%ss, pix_th=%s"
                     % (BLACKDETECT_MIN_DUR, BLACKDETECT_PIX_TH))
    lines.append("")
    lines.append("## Evidence stills (class: %s)" % STILL_CLASS)
    lines.append("")
    for st in c["stills"]:
        lines.append("- `%s` — t=%s s — %s"
                     % (st["file"], fmt_num(st["t_s"], 2), st["reason"]))
    if c["not_measured"]:
        lines.append("")
        lines.append("## NOT MEASURED")
        lines.append("")
        for n in c["not_measured"]:
            lines.append("- %s" % n)
    lines.append("")
    return "\n".join(lines)


# --- Main ----------------------------------------------------------------------

def main(argv=None):
    ap = argparse.ArgumentParser(description="Deterministic video census "
                                             "(ffprobe/ffmpeg instruments).")
    ap.add_argument("file")
    ap.add_argument("--out", default=None,
                    help="output directory (default: <file>.census/ beside "
                         "the input, or CWD with --flat)")
    ap.add_argument("--flat", action="store_true",
                    help="write <name>.census.json/.md + stills/ in --out "
                         "directly (default --out is the current directory)")
    ap.add_argument("--scene-threshold", type=float,
                    default=SCENE_THRESHOLD_DEFAULT)
    ap.add_argument("--geometry-fps", type=float,
                    default=GEOMETRY_SAMPLE_FPS_DEFAULT)
    args = ap.parse_args(argv)

    path = os.path.abspath(args.file)
    if not os.path.exists(path):
        print("video_census: file not found: %s" % path, file=sys.stderr)
        return 2
    meta, err = probe(path)
    if meta is None:
        print("video_census: ffprobe failed: %s" % err, file=sys.stderr)
        return 2

    fmt = meta.get("format", {})
    duration = frac(fmt.get("duration"))
    streams, video_stream, audio_present = [], None, False
    for s in meta.get("streams", []):
        entry = {"type": s.get("codec_type"), "codec": s.get("codec_name")}
        if s.get("codec_type") == "video":
            entry.update({"width": s.get("width"), "height": s.get("height"),
                          "fps_stated": frac(s.get("avg_frame_rate")),
                          "fps_stated_raw": s.get("avg_frame_rate"),
                          "nb_frames_header": s.get("nb_frames")})
            if video_stream is None:
                video_stream = entry
        elif s.get("codec_type") == "audio":
            audio_present = True
            entry.update({"sample_rate": s.get("sample_rate"),
                          "channels": s.get("channels")})
        streams.append(entry)
    if video_stream is None:
        print("video_census: no video stream", file=sys.stderr)
        return 2

    not_measured = []

    # Cut census + shot distribution
    cuts = cut_census(path, args.scene_threshold)
    bounds = [0.0] + [c_["t_s"] for c_ in cuts] + [duration]
    lengths = [round(b - a, 4) for a, b in zip(bounds, bounds[1:])]
    cuts_block = {
        "threshold": args.scene_threshold,
        "count": len(cuts),
        "shots": len(lengths),
        "cuts_per_minute": (round(len(cuts) / (duration / 60.0), 3)
                            if duration else None),
        "cut_timestamps_s": [c_["t_s"] for c_ in cuts],
        "cuts": cuts,
        "shot_length_s": {
            "min": min(lengths), "median": statistics.median(lengths),
            "mean": round(statistics.mean(lengths), 4), "max": max(lengths),
        },
        "method": ("ffmpeg select='gt(scene,%s)' — a frame whose scene "
                   "score exceeds the threshold opens a new shot; scores "
                   "are reported per cut in the JSON. The audit's editorial "
                   "line was 0.5; lower thresholds also catch within-shot "
                   "texture/motion churn. Instrument limit, measured on "
                   "synthetic colour cuts: the scene score is a luma/chroma "
                   "difference measure, so a hard cut between matched-luma "
                   "saturated hues can score below threshold (red->green "
                   "scored <0.05, green->blue 0.40, blue->yellow 1.00) — "
                   "the census counts the cuts this instrument can see, "
                   "and says so" % args.scene_threshold),
    }

    cadence, cadence_err = cadence_census(path)
    if cadence is None:
        not_measured.append("cadence census: %s" % cadence_err)

    blacks = black_segments(path)
    geometry, geometry_err = geometry_census(
        path, args.geometry_fps, video_stream["width"],
        video_stream["height"], blacks, duration,
        video_stream.get("fps_stated"))
    if geometry is None:
        not_measured.append("active-area geometry: %s" % geometry_err)

    if audio_present:
        audio, audio_err = audio_census(path, duration)
        if audio is None:
            not_measured.append("audio census: %s" % audio_err)
    else:
        audio, audio_err = None, "no audio stream in file"
        not_measured.append("audio census: no audio stream in file")

    measured_fps = None
    if cadence and duration:
        measured_fps = round(cadence["frames_decoded"] / duration, 4)

    # Output locations
    base = os.path.splitext(os.path.basename(path))[0]
    out_dir = os.path.abspath(args.out) if args.out else os.getcwd()
    os.makedirs(out_dir, exist_ok=True)
    stills_dir = os.path.join(out_dir, "%s.census-stills" % base)
    os.makedirs(stills_dir, exist_ok=True)

    still_plan = plan_stills(cuts, geometry, duration)
    stills = []
    for i, p in enumerate(still_plan):
        name = "still-%02d-t%s.png" % (i + 1, ("%s" % p["t_s"]).replace(".", "_"))
        dest = os.path.join(stills_dir, name)
        if extract_still(path, p["t_s"], dest):
            stills.append({"file": os.path.join(
                               "%s.census-stills" % base, name),
                           "t_s": p["t_s"], "reason": p["reason"],
                           "class": STILL_CLASS})
        else:
            not_measured.append("evidence still at t=%ss failed to extract"
                                % p["t_s"])

    census = {
        "tool": {"name": "video_census", "version": VERSION,
                 "ffmpeg": tool_version("ffmpeg"),
                 "ffprobe": tool_version("ffprobe")},
        "file": {"path": path, "size_bytes": os.path.getsize(path),
                 "sha256": sha256_of(path)},
        "format": {"format_name": fmt.get("format_name"),
                   "format_long_name": fmt.get("format_long_name"),
                   "duration_s": duration},
        "streams": streams,
        "fps": {"stated": video_stream.get("fps_stated"),
                "stated_raw": video_stream.get("fps_stated_raw"),
                "measured": measured_fps,
                "method": "measured = decoded frame count (framemd5 pass) "
                          "/ container duration"},
        "cuts": cuts_block,
        "cadence": cadence, "cadence_error": cadence_err,
        "black_segments": blacks,
        "geometry": geometry, "geometry_error": geometry_err,
        "audio": audio, "audio_error": audio_err,
        "stills": stills,
        "not_measured": not_measured,
    }

    json_path = os.path.join(out_dir, "%s.census.json" % base)
    md_path = os.path.join(out_dir, "%s.census.md" % base)
    with open(json_path, "w") as fh:
        json.dump(census, fh, indent=2)
    with open(md_path, "w") as fh:
        fh.write(render_md(census))
    print("video_census: wrote %s and %s (%d stills)"
          % (json_path, md_path, len(stills)))
    if not_measured:
        print("video_census: NOT MEASURED: %s" % "; ".join(not_measured))
    return 0


if __name__ == "__main__":
    sys.exit(main())
