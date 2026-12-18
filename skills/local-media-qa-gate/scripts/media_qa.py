#!/usr/bin/env python3
"""media_qa.py — estate media-QA gate, adapted from rogermsc/rendercheck (MIT).

Deterministic assertions over finished audio / video / still files, built
only on ffmpeg + ffprobe + the Python standard library. No network calls,
no API keys, no model. The upstream vision check (`looks_ok`) is REFUSED
by name and is not implemented here: it needs an external vision API,
which the estate's local-only constraint forbids, and estate doctrine
reserves visual verdicts to the Owner's eye.

Doctrine (inherited from upstream, kept verbatim in spirit):
  * A check that cannot measure says SKIP — never PASS.
  * A file that cannot be probed FAILs. A run that measured nothing
    exits non-zero. Silence is never mistaken for success.
  * Every FAIL message carries the measured value and reads like a
    bug report, not a bare number.

Exit codes: 0 = measured and clean · 1 = a defect, an unprobable file,
or nothing measured · 2 = a path that does not exist.

Usage:
  media_qa.py check FILE|DIR [options]
  media_qa.py presets

Options:
  --preset NAME          loudness preset (default: web)
  --script FILE          caption/script file (.vtt, .srt, .txt) for the
                         pace, captions and speaker checks
  --expected-name NAME   assigned presenter for the speaker check
  --known-names A,B,C    roster of castable names for the speaker check
  --expect-duration S    expected duration in seconds (duration check)
  --expect-width N --expect-height N --expect-fps F   (format check)
  --expect-channels N --expect-rate HZ                (audio_format check)
  --max-silence S        dead-air limit (default 3.0; 5.0 for podcast)
  --only a,b,c           run only these checks
  --skip a,b,c           run all but these checks
  --json                 machine-readable output, one object per file
"""

import argparse
import json
import math
import os
import re
import subprocess
import sys
from array import array

# ---------------------------------------------------------------------------
# Named thresholds. Every one is a constant a reviewer can point at; most
# come straight from upstream rendercheck, whose defaults were set by
# defects that actually shipped. Estate-chosen values are marked.
# ---------------------------------------------------------------------------
PACE_MIN_WPM = 110            # upstream: below this a narration drags
PACE_MAX_WPM = 245            # upstream: a real voice shipped at ~280
CLIP_MAX_SAMPLES = 0          # upstream: any sample at 0 dBFS is a defect
BLACK_MAX_S = 0.5             # longest tolerated black run (estate)
FREEZE_MAX_S = 2.0            # longest tolerated freeze (estate)
LRA_MAX_LU = 20.0             # loudness range ceiling (estate)
STREAM_ALIGN_MAX_S = 0.5      # audio/video duration divergence (estate)
CAPTION_OFFSET_MAX_S = 0.75   # upstream demo limit
LIP_OFFSET_MAX_S = 0.25       # estate; upstream catches ~0.5 s class errors
DURATION_TOL_S = 0.5          # plus 2% of expected, whichever is larger
TRUNC_FALLOFF_MIN_DB = 3.0    # end-of-file fall-off below this = mid-sound cut
SOUND_PEAK_MIN_DB = -60.0     # a "sound" track quieter than this is silence
ACTIVITY_DB = -32.0           # envelope activity threshold for alignment
BLANK_SPREAD_MIN = 5.0        # p95-p5 luma spread (of 255) below = blank
SILENCE_NOISE_DB = "-50dB"    # silencedetect noise floor
FFMPEG_TIMEOUT_S = 900

# preset name -> (integrated LUFS target, tolerance dB, true-peak ceiling
# dBTP or None). Table verbatim from upstream `rendercheck presets`,
# plus one estate preset of its own:
#   sfx — per-file SFX library items (Sex SFX Library programme,
#   PLAN §4.4): a -1 dBTP true-peak ceiling and NO integrated-LUFS
#   target (None) — a sub-second transient legitimately reads -inf
#   LUFS, so the loudness and loudness_range checks SKIP by design
#   under this preset, and audio_format enforces the programme's
#   48 kHz conformance unless --expect-rate overrides it. One-shots
#   and loops run the same battery; what differs is only that a
#   loop's tail is its loop point, judged by the same truncation
#   fall-off rule.
PRESETS = {
    "youtube": (-14.0, 1.0, -1.0),
    "spotify": (-14.0, 1.0, -1.0),
    "tiktok":  (-14.0, 1.5, -1.0),
    "podcast": (-16.0, 1.0, -1.0),
    "apple":   (-16.0, 1.0, -1.0),
    "web":     (-16.0, 2.0, None),
    "ebu":     (-23.0, 1.0, -1.0),
    "atsc":    (-24.0, 2.0, -2.0),
    "netflix": (-27.0, 2.0, -2.0),
    "sfx":     (None, None, -1.0),
}

MEDIA_EXTS = {".mp4", ".mov", ".mkv", ".webm", ".mp3", ".wav", ".flac",
              ".m4a", ".aac", ".ogg", ".opus"}
STILL_EXTS = {".png", ".jpg", ".jpeg", ".webp", ".bmp", ".tif", ".tiff"}

ALL_CHECKS = [
    "probe", "duration", "has_sound", "loudness", "true_peak",
    "loudness_range", "dead_air", "clipping", "truncation", "pace",
    "speaker", "captions", "streams_aligned", "black_frames", "frozen",
    "format", "audio_format", "not_blank", "lip_sync",
]


class Result:
    def __init__(self, name, status, measured=None, message=""):
        self.name = name          # check name
        self.status = status      # PASS | FAIL | SKIP
        self.measured = measured  # measured value(s), JSON-friendly
        self.message = message

    def as_dict(self):
        return {"check": self.name, "status": self.status,
                "measured": self.measured, "message": self.message}


def run(cmd, timeout=FFMPEG_TIMEOUT_S, capture_stdout=False):
    """Run a command; return (rc, stdout_bytes, stderr_text). Never raises
    on a non-zero exit — callers decide what a failure means."""
    try:
        p = subprocess.run(cmd, stdin=subprocess.DEVNULL,
                           stdout=subprocess.PIPE if capture_stdout else subprocess.DEVNULL,
                           stderr=subprocess.PIPE, timeout=timeout)
        return p.returncode, p.stdout or b"", p.stderr.decode("utf-8", "replace")
    except (OSError, subprocess.TimeoutExpired) as e:
        return -1, b"", str(e)


def dbfs(linear):
    if linear <= 0:
        return -120.0
    return 20.0 * math.log10(linear)


# ---------------------------------------------------------------------------
# Probing and measurement passes. Each pass runs ffmpeg once and is shared
# by the checks that need it.
# ---------------------------------------------------------------------------

def probe(path):
    rc, out, _ = run(["ffprobe", "-v", "error", "-show_streams",
                      "-show_format", "-of", "json", path],
                     capture_stdout=True)
    if rc != 0:
        return None
    try:
        return json.loads(out.decode("utf-8", "replace"))
    except ValueError:
        return None


def streams_of(info, kind):
    return [s for s in info.get("streams", []) if s.get("codec_type") == kind]


def stream_duration(s, info):
    d = s.get("duration")
    if d is None:
        d = info.get("format", {}).get("duration")
    try:
        return float(d)
    except (TypeError, ValueError):
        return None


def audio_pass(path):
    """One ffmpeg pass: silencedetect + ebur128 summary.
    Returns dict with integrated LUFS, LRA, true peak, silence segments."""
    _, _, err = run(["ffmpeg", "-nostats", "-i", path, "-map", "0:a:0",
                     "-af", "silencedetect=noise=%s:d=0.4,ebur128=peak=true" % SILENCE_NOISE_DB,
                     "-f", "null", "-"])
    out = {"lufs": None, "lra": None, "true_peak": None, "silences": []}
    idx = err.rfind("Summary:")
    summary = err[idx:] if idx >= 0 else ""
    m = re.search(r"I:\s+(-?[\d.]+|-inf)\s+LUFS", summary)
    if m and m.group(1) != "-inf":
        out["lufs"] = float(m.group(1))
    m = re.search(r"LRA:\s+([\d.]+)\s+LU", summary)
    if m:
        out["lra"] = float(m.group(1))
    m = re.search(r"True peak:\s*\n\s*Peak:\s+(-?[\d.]+|-inf)\s+dBFS", summary)
    if m and m.group(1) != "-inf":
        out["true_peak"] = float(m.group(1))
    starts = [float(x) for x in re.findall(r"silence_start:\s+([\d.]+)", err)]
    ends = [(float(a), float(b)) for a, b in
            re.findall(r"silence_end:\s+([\d.]+)\s*\|\s*silence_duration:\s+([\d.]+)", err)]
    # store as (duration, start): ends are (silence_end, silence_duration)
    segs = [(d, e - d) for e, d in ends]
    if len(starts) > len(ends):  # silence running to EOF
        segs.append((None, starts[-1]))
    out["silences"] = segs
    return out


def video_pass(path):
    """One ffmpeg pass: blackdetect + freezedetect segment lists."""
    _, _, err = run(["ffmpeg", "-nostats", "-i", path, "-map", "0:v:0",
                     "-vf", "blackdetect=d=0.4:pix_th=0.10,freezedetect=n=0.003:d=0.8",
                     "-f", "null", "-"])
    # black segments stored as (duration, start)
    black = [(float(b) - float(a), float(a)) for a, b in
             re.findall(r"black_start:\s*([\d.]+)\s+black_end:\s*([\d.]+)", err)]
    # freezedetect (ffmpeg n9.x) logs freeze_start / freeze_duration /
    # freeze_end as three separate lines per event, in that order —
    # pair durations with starts positionally. Segments: (duration, start).
    frz_starts = [float(x) for x in re.findall(r"freeze_start:\s*([\d.]+)", err)]
    frz_durs = [float(x) for x in re.findall(r"freeze_duration:\s*([\d.]+)", err)]
    frz = [(d, s) for d, s in zip(frz_durs, frz_starts)]
    return {"black": black, "freeze": frz, "freeze_starts": frz_starts}


def decode_audio(path):
    """Stream the first audio track as mono s16le. Returns
    (sample_rate, envelope_rms_per_0.1s, peak_linear, clipped_count,
    total_samples) or None if there is nothing to decode."""
    p = subprocess.Popen(["ffmpeg", "-v", "error", "-i", path, "-map", "0:a:0",
                          "-ac", "1", "-f", "s16le", "-"],
                         stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                         stderr=subprocess.DEVNULL)
    sr_holder = probe_cache.get(path)
    sr = sr_holder if sr_holder else 48000
    block = max(1, sr // 10)
    env = []
    peak = 0
    clipped = 0
    total = 0
    block_peak_sq = 0.0
    block_n = 0
    carry = b""
    try:
        while True:
            chunk = p.stdout.read(1 << 20)
            if not chunk:
                break
            data = carry + chunk
            if len(data) % 2:
                carry = data[-1:]
                data = data[:-1]
            else:
                carry = b""
            a = array("h")
            a.frombytes(data)
            for s in a:
                v = abs(s)
                if v > peak:
                    peak = v
                if v >= 32767:
                    clipped += 1
                block_peak_sq += (s / 32768.0) ** 2
                block_n += 1
                total += 1
                if block_n == block:
                    env.append(math.sqrt(block_peak_sq / block_n))
                    block_peak_sq = 0.0
                    block_n = 0
        if block_n:
            env.append(math.sqrt(block_peak_sq / block_n))
    finally:
        p.wait(timeout=60)
    if total == 0:
        return None
    return {"sr": sr, "env": env, "peak": peak / 32768.0,
            "clipped": clipped, "total": total,
            "duration": total / float(sr)}


def visual_envelope(path, fps=10):
    """Per-frame motion energy from a tiny grayscale decode: mean absolute
    luma difference between consecutive frames, one value per frame."""
    w, h = 64, 36
    p = subprocess.Popen(["ffmpeg", "-v", "error", "-i", path, "-map", "0:v:0",
                          "-vf", "fps=%d,scale=%d:%d,format=gray" % (fps, w, h),
                          "-f", "rawvideo", "-"],
                         stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                         stderr=subprocess.DEVNULL)
    frame_n = w * h
    prev = None
    env = []
    try:
        while True:
            buf = p.stdout.read(frame_n)
            if len(buf) < frame_n:
                break
            if prev is not None:
                diff = sum(abs(a - b) for a, b in zip(buf, prev)) / float(frame_n * 255)
                env.append(diff)
            prev = buf
    finally:
        p.wait(timeout=60)
    return env


def still_luma_spread(path):
    """p95 - p5 of the luma distribution of a still, on a 0..255 scale."""
    p = subprocess.Popen(["ffmpeg", "-v", "error", "-i", path,
                          "-vf", "scale=256:256,format=gray",
                          "-frames:v", "1", "-f", "rawvideo", "-"],
                         stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                         stderr=subprocess.DEVNULL)
    data = p.stdout.read(256 * 256 + 1)
    p.wait(timeout=60)
    if len(data) < 100:
        return None
    hist = [0] * 256
    for b in data:
        hist[b] += 1
    total = len(data)

    def pct(q):
        need = q * total
        acc = 0
        for i, c in enumerate(hist):
            acc += c
            if acc >= need:
                return i
        return 255
    return pct(0.95) - pct(0.05)


probe_cache = {}


# ---------------------------------------------------------------------------
# Script / caption parsing (pace, speaker, captions checks)
# ---------------------------------------------------------------------------

TIME_RE = re.compile(r"(?:(\d+):)?(\d{1,2}):(\d{2})[.,](\d{3})")


def parse_time(s):
    m = TIME_RE.search(s)
    if not m:
        return None
    h = int(m.group(1) or 0)
    return h * 3600 + int(m.group(2)) * 60 + int(m.group(3)) + int(m.group(4)) / 1000.0


def parse_script(path):
    """Returns {cues: [(start, end)], words: int, text: str}.
    Handles .vtt, .srt and plain text."""
    with open(path, "r", encoding="utf-8", errors="replace") as f:
        raw = f.read()
    cues = []
    text_lines = []
    for line in raw.splitlines():
        line = line.strip()
        if "-->" in line:
            parts = line.split("-->")
            a, b = parse_time(parts[0]), parse_time(parts[1])
            if a is not None and b is not None:
                cues.append((a, b))
            continue
        if not line or line == "WEBVTT" or line.isdigit():
            continue
        if re.match(r"^(NOTE|STYLE|REGION)\b", line):
            continue
        text_lines.append(re.sub(r"<[^>]+>", "", line))
    text = " ".join(text_lines)
    words = len(re.findall(r"[A-Za-z0-9']+", text))
    return {"cues": cues, "words": words, "text": text}


# ---------------------------------------------------------------------------
# Cross-correlation helper for the two alignment checks. Returns the delay
# of `target` relative to `ref` (seconds, + = target runs late) and the
# peak's share of the target's total energy (a confidence measure).
# ---------------------------------------------------------------------------

def best_delay(ref, target, step_s, max_lag_s):
    max_lag = int(max_lag_s / step_s)
    t_energy = sum(x * x for x in target)
    if t_energy <= 0 or not ref or not target:
        return None, 0.0
    best_lag, best_score = 0, -1.0
    for lag in range(-max_lag, max_lag + 1):
        score = 0.0
        for i, rv in enumerate(ref):
            j = i + lag
            if 0 <= j < len(target):
                score += rv * target[j]
        if score > best_score:
            best_score, best_lag = score, lag
    # confidence: how much of the target's energy the aligned ref explains
    conf = best_score / t_energy if t_energy else 0.0
    return best_lag * step_s, conf




# ---------------------------------------------------------------------------
# The gate itself
# ---------------------------------------------------------------------------

def check_file(path, opts):
    """Run the enabled checks over one file. Returns (results, measured_any).
    Fail-closed: an unprobable file gets a probe FAIL and nothing else."""
    results = []
    ext = os.path.splitext(path)[1].lower()
    is_still = ext in STILL_EXTS
    info = probe(path)
    if info is None or not info.get("streams"):
        results.append(Result("probe", "FAIL", None,
                              "ffprobe could not read any stream from %s — "
                              "an unprobable file fails, never silently passes" % path))
        return results, True
    results.append(Result("probe", "PASS", len(info["streams"]),
                          "%d stream(s)" % len(info["streams"])))

    vids = streams_of(info, "video")
    auds = streams_of(info, "audio")
    vid = vids[0] if vids else None
    aud = auds[0] if auds else None
    if is_still and vid is not None and aud is None:
        aud = None
    fmt_dur = None
    try:
        fmt_dur = float(info.get("format", {}).get("duration"))
    except (TypeError, ValueError):
        pass
    if aud is not None:
        probe_cache[path] = int(aud.get("sample_rate") or 48000)

    want = opts["checks"]

    def enabled(name):
        return name in want

    # Lazily-run shared passes.
    cache = {}

    def get_audio_pass():
        if "ap" not in cache:
            cache["ap"] = audio_pass(path)
        return cache["ap"]

    def get_video_pass():
        if "vp" not in cache:
            cache["vp"] = video_pass(path)
        return cache["vp"]

    def get_decode():
        if "dec" not in cache:
            cache["dec"] = decode_audio(path)
        return cache["dec"]

    script = opts.get("script_data")

    # --- duration -------------------------------------------------------
    if enabled("duration"):
        if opts.get("expect_duration") is None:
            results.append(Result("duration", "SKIP", None,
                                  "no --expect-duration given"))
        elif fmt_dur is None:
            results.append(Result("duration", "FAIL", None,
                                  "container reports no duration"))
        else:
            exp = opts["expect_duration"]
            tol = max(DURATION_TOL_S, 0.02 * exp)
            if abs(fmt_dur - exp) > tol:
                results.append(Result(
                    "duration", "FAIL", round(fmt_dur, 2),
                    "%s is %.1fs — %.0f%% of the expected %.1fs. A render this "
                    "short is a silent encode failure, not a short take; "
                    "re-render rather than retry" % (path, fmt_dur,
                                                     100.0 * fmt_dur / exp, exp)))
            else:
                results.append(Result("duration", "PASS", round(fmt_dur, 2),
                                      "%.2fs vs expected %.1fs" % (fmt_dur, exp)))

    # --- audio checks ---------------------------------------------------
    if aud is None and not is_still:
        if enabled("has_sound"):
            results.append(Result("has_sound", "FAIL", None,
                                  "no audio stream — an upscale step dropped "
                                  "the track or the mux points at nothing"))
        for name in ("loudness", "true_peak", "loudness_range", "dead_air",
                     "clipping", "truncation"):
            if enabled(name):
                results.append(Result(name, "SKIP", None, "no audio stream"))
    elif aud is not None:
        dec = get_decode() if any(enabled(n) for n in
                                  ("has_sound", "clipping", "truncation",
                                   "captions", "lip_sync", "pace")) else None
        ap = get_audio_pass() if any(enabled(n) for n in
                                     ("loudness", "true_peak", "loudness_range",
                                      "dead_air")) else None

        if enabled("has_sound"):
            if dec is None:
                results.append(Result("has_sound", "FAIL", None,
                                      "audio stream decodes to zero samples"))
            else:
                peak_db = dbfs(dec["peak"])
                if peak_db <= SOUND_PEAK_MIN_DB:
                    results.append(Result(
                        "has_sound", "FAIL", round(peak_db, 1),
                        "audio stream peaks at %.1f dBFS — the track is "
                        "silence written as zeroes" % peak_db))
                else:
                    results.append(Result("has_sound", "PASS", round(peak_db, 1),
                                          "peak %.1f dBFS" % peak_db))

        target, tol, tp_ceiling = PRESETS[opts["preset"]]
        if enabled("loudness"):
            if target is None:
                results.append(Result("loudness", "SKIP", None,
                                      "preset %s states no integrated-LUFS "
                                      "target — per-file SFX transients "
                                      "legitimately read -inf LUFS; the "
                                      "ceiling that binds them is true_peak"
                                      % opts["preset"]))
            elif ap["lufs"] is None:
                results.append(Result("loudness", "SKIP", None,
                                      "ebur128 produced no integrated reading"))
            elif abs(ap["lufs"] - target) > tol:
                off = ap["lufs"] - target
                results.append(Result(
                    "loudness", "FAIL", round(ap["lufs"], 1),
                    "%.1f LUFS is %.1f dB %s than the %s target (%.0f LUFS) — "
                    "it will sound wrong next to correctly-levelled audio "
                    "cut alongside it" % (ap["lufs"], abs(off),
                                          "quieter" if off < 0 else "louder",
                                          opts["preset"], target)))
            else:
                results.append(Result("loudness", "PASS", round(ap["lufs"], 1),
                                      "%.1f LUFS (target %.0f ± %.1f)"
                                      % (ap["lufs"], target, tol)))
        if enabled("true_peak"):
            if tp_ceiling is None:
                results.append(Result("true_peak", "SKIP", None,
                                      "preset %s states no true-peak ceiling"
                                      % opts["preset"]))
            elif ap["true_peak"] is None:
                results.append(Result("true_peak", "SKIP", None,
                                      "ebur128 produced no true-peak reading"))
            elif ap["true_peak"] > tp_ceiling:
                results.append(Result(
                    "true_peak", "FAIL", round(ap["true_peak"], 2),
                    "true peak %.2f dBTP exceeds the %s ceiling of %.1f dBTP — "
                    "it measures clean locally and distorts after a lossy "
                    "upload encode" % (ap["true_peak"], opts["preset"], tp_ceiling)))
            else:
                results.append(Result("true_peak", "PASS", round(ap["true_peak"], 2),
                                      "%.2f dBTP (ceiling %.1f)"
                                      % (ap["true_peak"], tp_ceiling)))
        if enabled("loudness_range"):
            if target is None:
                results.append(Result("loudness_range", "SKIP", None,
                                      "preset %s states no loudness target "
                                      "— LRA over a single transient or loop "
                                      "period is not a conformance measure"
                                      % opts["preset"]))
            elif ap["lra"] is None:
                results.append(Result("loudness_range", "SKIP", None,
                                      "ebur128 produced no LRA reading"))
            elif ap["lra"] > LRA_MAX_LU:
                results.append(Result(
                    "loudness_range", "FAIL", round(ap["lra"], 1),
                    "loudness range %.1f LU exceeds %.0f — no single volume "
                    "setting works: turned up for the quiet passages, the "
                    "loud ones startle" % (ap["lra"], LRA_MAX_LU)))
            else:
                results.append(Result("loudness_range", "PASS", round(ap["lra"], 1),
                                      "LRA %.1f LU" % ap["lra"]))
        if enabled("dead_air"):
            segs = []
            for dur, start in ap["silences"]:
                d = dur if dur is not None else (fmt_dur or 0) - start
                segs.append((d, start))
            worst = max(segs, default=(0.0, 0.0))
            if worst[0] > opts["max_silence"]:
                results.append(Result(
                    "dead_air", "FAIL", round(worst[0], 1),
                    "%.1fs of silence starting at %.1fs exceeds the %.0fs "
                    "limit — a gap this long mid-file is a dropped segment, "
                    "not a pause (%d silence(s) found)"
                    % (worst[0], worst[1], opts["max_silence"], len(segs))))
            else:
                results.append(Result("dead_air", "PASS", round(worst[0], 1),
                                      "longest silence %.1fs" % worst[0]))
        if enabled("clipping"):
            if dec is None:
                results.append(Result("clipping", "SKIP", None,
                                      "audio did not decode"))
            elif dec["clipped"] > CLIP_MAX_SAMPLES:
                results.append(Result(
                    "clipping", "FAIL", dec["clipped"],
                    "%d samples at 0 dBFS — a gain stage pushed the waveform "
                    "past full scale; turning it down afterwards does not "
                    "undo the crackle" % dec["clipped"]))
            else:
                results.append(Result("clipping", "PASS", 0,
                                      "0 samples at 0 dBFS"))
        if enabled("truncation"):
            if dec is None or dec["duration"] < 2.0:
                results.append(Result("truncation", "SKIP", None,
                                      "too short to judge the ending"))
            else:
                env = dec["env"]
                end = env[-2:]
                pre = env[-12:-2] or env[:-2]
                end_db = dbfs(math.sqrt(sum(x * x for x in end) / len(end)))
                pre_db = dbfs(math.sqrt(sum(x * x for x in pre) / len(pre)))
                falloff = pre_db - end_db
                if end_db > -45.0 and falloff < TRUNC_FALLOFF_MIN_DB:
                    results.append(Result(
                        "truncation", "FAIL", round(falloff, 1),
                        "only %.1f dB of fall-off at the end with content "
                        "still at %.1f dBFS — the file stops mid-sound, the "
                        "classic truncated render cached as a success"
                        % (falloff, end_db)))
                else:
                    results.append(Result("truncation", "PASS", round(falloff, 1),
                                          "%.1f dB of fall-off at the end" % falloff))
        if enabled("pace"):
            if script is None:
                results.append(Result("pace", "SKIP", None, "no --script given"))
            elif dec is None:
                results.append(Result("pace", "SKIP", None, "audio did not decode"))
            else:
                wpm = script["words"] / (dec["duration"] / 60.0)
                if wpm > PACE_MAX_WPM:
                    results.append(Result(
                        "pace", "FAIL", round(wpm),
                        "narration pace %.0f WPM exceeds %d (%d words in %.1fs) "
                        "— machine-gun delivery listeners cannot follow"
                        % (wpm, PACE_MAX_WPM, script["words"], dec["duration"])))
                elif wpm < PACE_MIN_WPM:
                    results.append(Result(
                        "pace", "FAIL", round(wpm),
                        "narration pace %.0f WPM is below %d (%d words in %.1fs) "
                        "— the read drags" % (wpm, PACE_MIN_WPM,
                                               script["words"], dec["duration"])))
                else:
                    results.append(Result("pace", "PASS", round(wpm),
                                          "%.0f WPM" % wpm))
        if enabled("captions"):
            if script is None or not script["cues"]:
                results.append(Result("captions", "SKIP", None,
                                      "no timed cues in --script"))
            elif dec is None:
                results.append(Result("captions", "SKIP", None,
                                      "audio did not decode"))
            else:
                act = [1.0 if dbfs(x) > ACTIVITY_DB else 0.0 for x in dec["env"]]
                frac = sum(act) / len(act)
                if frac < 0.02 or frac > 0.98:
                    results.append(Result("captions", "SKIP", None,
                                          "audio has no silence structure to "
                                          "align against (%.0f%% active)"
                                          % (100 * frac)))
                else:
                    cue_act = [0.0] * len(act)
                    for a, b in script["cues"]:
                        for i in range(int(a * 10), min(len(act), int(b * 10) + 1)):
                            cue_act[i] = 1.0
                    delay, conf = best_delay(act, cue_act, 0.1, 5.0)
                    if delay is None or conf < 0.4:
                        results.append(Result("captions", "SKIP", None,
                                              "correlation peak too weak to "
                                              "read an offset (conf %.2f)" % conf))
                    elif abs(delay) > CAPTION_OFFSET_MAX_S:
                        results.append(Result(
                            "captions", "FAIL", round(delay, 2),
                            "captions run %.1fs %s against the audio, past the "
                            "%.2fs limit — every line arrives at the wrong "
                            "moment, and both files are individually valid so "
                            "nothing else catches it"
                            % (abs(delay), "late" if delay > 0 else "early",
                               CAPTION_OFFSET_MAX_S)))
                    else:
                        results.append(Result("captions", "PASS", round(delay, 2),
                                              "offset %+.2fs" % delay))

    # --- speaker (script-text check; runs whenever script + roster given)
    if enabled("speaker"):
        if script is None or not opts.get("expected_name") or not opts.get("known_names"):
            results.append(Result("speaker", "SKIP", None,
                                  "needs --script, --expected-name and "
                                  "--known-names"))
        else:
            found = None
            pats = [r"\bi'?m\s+([A-Za-z]+)", r"\bi am\s+([A-Za-z]+)",
                    r"\bmy name is\s+([A-Za-z]+)", r"\bthis is\s+([A-Za-z]+)"]
            for pat in pats:
                for m in re.finditer(pat, script["text"], re.IGNORECASE):
                    name = m.group(1).capitalize()
                    if name in opts["known_names"]:
                        found = name
                        break
                if found:
                    break
            if found is None:
                results.append(Result("speaker", "SKIP", None,
                                      "script never introduces a roster name"))
            elif found != opts["expected_name"]:
                results.append(Result(
                    "speaker", "FAIL", found,
                    "the script introduces the presenter as %r but %s is "
                    "assigned — the render would introduce itself with "
                    "someone else's name" % (found, opts["expected_name"])))
            else:
                results.append(Result("speaker", "PASS", found,
                                      "script introduces %s, as assigned" % found))

    # --- video / container checks ---------------------------------------
    if enabled("streams_aligned"):
        if vid is None or aud is None:
            results.append(Result("streams_aligned", "SKIP", None,
                                  "needs both an audio and a video stream"))
        else:
            dv, da = stream_duration(vid, info), stream_duration(aud, info)
            if dv is None or da is None:
                results.append(Result("streams_aligned", "SKIP", None,
                                      "container reports no per-stream duration"))
            elif abs(dv - da) > STREAM_ALIGN_MAX_S:
                results.append(Result(
                    "streams_aligned", "FAIL", round(abs(dv - da), 2),
                    "audio (%.2fs) and video (%.2fs) cover different stretches "
                    "of time — a mux ran out of one input" % (da, dv)))
            else:
                results.append(Result("streams_aligned", "PASS",
                                      round(abs(dv - da), 2),
                                      "streams within %.2fs" % abs(dv - da)))
    if vid is not None and not is_still:
        vp = get_video_pass() if any(enabled(n) for n in
                                     ("black_frames", "frozen")) else None
        if enabled("black_frames"):
            worst = max(vp["black"], default=(0.0, 0.0))
            if worst[0] > BLACK_MAX_S:
                results.append(Result(
                    "black_frames", "FAIL", round(worst[0], 1),
                    "%.1fs of black starting at %.1fs — generated video "
                    "truncating to black instead of erroring: right length, "
                    "valid container, nothing there" % (worst[0], worst[1])))
            else:
                results.append(Result("black_frames", "PASS", round(worst[0], 1),
                                      "longest black run %.1fs" % worst[0]))
        if enabled("frozen"):
            segs = list(vp["freeze"])
            if len(vp["freeze_starts"]) > len(segs) and fmt_dur:
                segs.append((fmt_dur - vp["freeze_starts"][-1],
                             vp["freeze_starts"][-1]))
            worst = max(segs, default=(0.0, 0.0))
            if worst[0] > FREEZE_MAX_S:
                results.append(Result(
                    "frozen", "FAIL", round(worst[0], 1),
                    "picture frozen for %.1fs starting at %.1fs — every "
                    "frame present, every frame the same frame"
                    % (worst[0], worst[1])))
            else:
                results.append(Result("frozen", "PASS", round(worst[0], 1),
                                      "longest freeze %.1fs" % worst[0]))
        if enabled("lip_sync"):
            if aud is None:
                results.append(Result("lip_sync", "SKIP", None, "no audio stream"))
            else:
                dec = get_decode()
                raw_venv = visual_envelope(path)
                # Frame-diff energy spikes at motion onsets/offsets; a
                # 0.5 s moving max turns those spikes into plateaus the
                # width of the event, which is what correlates against
                # the speech envelope. (Without it the correlation peak
                # sits at the abstain threshold even when aligned.)
                venv = [max(raw_venv[max(0, i - 2):i + 3])
                        for i in range(len(raw_venv))]
                if dec is None or len(venv) < 20 or len(dec["env"]) < 20:
                    results.append(Result("lip_sync", "SKIP", None,
                                          "too short to correlate"))
                else:
                    aenv = dec["env"][:len(venv)]
                    venv = venv[:len(aenv)]
                    am = sum(aenv) / len(aenv)
                    vm = sum(venv) / len(venv)
                    a2 = [x - am for x in aenv]
                    v2 = [x - vm for x in venv]
                    delay, conf = best_delay(v2, a2, 0.1, 2.0)
                    if delay is None or abs(conf) < 0.15:
                        results.append(Result(
                            "lip_sync", "SKIP", None,
                            "correlation peak does not stand clear enough to "
                            "read a number off (upstream declines on ~2 of 3 "
                            "files too; this check finds broken pipelines, "
                            "it does not certify good ones)"))
                    elif abs(delay) > LIP_OFFSET_MAX_S:
                        results.append(Result(
                            "lip_sync", "FAIL", round(delay, 2),
                            "audio runs %.2fs %s against picture motion, past "
                            "the %.2fs estate limit — the mouth is out of "
                            "time with the voice"
                            % (abs(delay), "late" if delay > 0 else "early",
                               LIP_OFFSET_MAX_S)))
                    else:
                        results.append(Result("lip_sync", "PASS", round(delay, 2),
                                              "offset %+.2fs" % delay))
    if enabled("format"):
        if vid is None:
            results.append(Result("format", "SKIP", None, "no video stream"))
        elif (opts.get("expect_width") is None and opts.get("expect_height") is None
              and opts.get("expect_fps") is None):
            results.append(Result("format", "SKIP", None,
                                  "no --expect-width/height/fps given"))
        else:
            bad = []
            if opts.get("expect_width") and vid.get("width") != opts["expect_width"]:
                bad.append("width %s != %s" % (vid.get("width"), opts["expect_width"]))
            if opts.get("expect_height") and vid.get("height") != opts["expect_height"]:
                bad.append("height %s != %s" % (vid.get("height"), opts["expect_height"]))
            if opts.get("expect_fps"):
                def rate(s):
                    try:
                        n, d = s.split("/")
                        return float(n) / float(d)
                    except Exception:
                        return None
                avg, rfr = rate(vid.get("avg_frame_rate", "")), rate(vid.get("r_frame_rate", ""))
                if avg is None or abs(avg - opts["expect_fps"]) > 0.1:
                    bad.append("fps %s != %s" % (avg, opts["expect_fps"]))
                elif rfr is not None and abs(rfr - avg) > 0.5:
                    bad.append("variable frame rate (r %.2f vs avg %.2f) where "
                               "the pipeline assumes constant" % (rfr, avg))
            if bad:
                results.append(Result("format", "FAIL", bad,
                                      "render quietly fell back: " + "; ".join(bad)))
            else:
                results.append(Result("format", "PASS",
                                      "%sx%s" % (vid.get("width"), vid.get("height")),
                                      "matches the expected format"))
    if enabled("audio_format"):
        # The sfx preset carries its own 48 kHz conformance (programme
        # format, PLAN §6); an explicit --expect-rate still wins.
        sfx_rate = 48000 if opts["preset"] == "sfx" else None
        expect_rate = opts.get("expect_rate") or sfx_rate
        if aud is None:
            results.append(Result("audio_format", "SKIP", None, "no audio stream"))
        elif opts.get("expect_channels") is None and expect_rate is None:
            results.append(Result("audio_format", "SKIP", None,
                                  "no --expect-channels/rate given"))
        else:
            bad = []
            if opts.get("expect_channels") and aud.get("channels") != opts["expect_channels"]:
                bad.append("channels %s != %s" % (aud.get("channels"), opts["expect_channels"]))
            if expect_rate and int(aud.get("sample_rate") or 0) != expect_rate:
                bad.append("sample rate %s != %s" % (aud.get("sample_rate"), expect_rate))
            if bad:
                results.append(Result("audio_format", "FAIL", bad,
                                      "delivered audio is not the specified "
                                      "audio: " + "; ".join(bad)))
            else:
                results.append(Result("audio_format", "PASS",
                                      "%sch %sHz" % (aud.get("channels"),
                                                     aud.get("sample_rate")),
                                      "matches the expected audio format"))
    if enabled("not_blank"):
        if not is_still:
            results.append(Result("not_blank", "SKIP", None,
                                  "stills only — video is covered by "
                                  "black_frames/frozen"))
        else:
            spread = still_luma_spread(path)
            if spread is None:
                results.append(Result("not_blank", "FAIL", None,
                                      "still could not be decoded for luma"))
            elif spread < BLANK_SPREAD_MIN:
                results.append(Result(
                    "not_blank", "FAIL", round(spread, 1),
                    "luma spread p95-p5 is %.1f of 255 — a flat canvas: the "
                    "generator failed and returned an empty image at the "
                    "correct dimensions, with no error" % spread))
            else:
                results.append(Result("not_blank", "PASS", round(spread, 1),
                                      "luma spread %.1f" % spread))

    measured_any = any(r.status in ("PASS", "FAIL") and r.name != "probe"
                       for r in results)
    return results, measured_any


def collect_files(path):
    if os.path.isfile(path):
        return [path]
    out = []
    for root, _dirs, names in os.walk(path):
        for n in sorted(names):
            if os.path.splitext(n)[1].lower() in MEDIA_EXTS | STILL_EXTS:
                out.append(os.path.join(root, n))
    return sorted(out)


def main(argv=None):
    ap = argparse.ArgumentParser(prog="media_qa.py",
                                 description="Estate media-QA gate "
                                             "(rendercheck adaptation).")
    sub = ap.add_subparsers(dest="cmd", required=True)
    cp = sub.add_parser("check")
    cp.add_argument("path")
    cp.add_argument("--preset", default="web", choices=sorted(PRESETS))
    cp.add_argument("--script")
    cp.add_argument("--expected-name")
    cp.add_argument("--known-names")
    cp.add_argument("--expect-duration", type=float)
    cp.add_argument("--expect-width", type=int)
    cp.add_argument("--expect-height", type=int)
    cp.add_argument("--expect-fps", type=float)
    cp.add_argument("--expect-channels", type=int)
    cp.add_argument("--expect-rate", type=int)
    cp.add_argument("--max-silence", type=float)
    cp.add_argument("--only")
    cp.add_argument("--skip")
    cp.add_argument("--json", action="store_true")
    sub.add_parser("presets")
    args = ap.parse_args(argv)

    if args.cmd == "presets":
        print("  preset    target   tol    peak")
        for name, (t, tol, tp) in sorted(PRESETS.items()):
            print("  %-9s %s  %s  %s" % (
                name,
                ("%5.0fL" % t) if t is not None else "    --",
                ("%4.1fdB" % tol) if tol is not None else "   --",
                ("%.1fTP" % tp) if tp is not None else "--"))
        return 0

    if not os.path.exists(args.path):
        print("path does not exist: %s" % args.path, file=sys.stderr)
        return 2
    files = collect_files(args.path)
    if not files:
        print("no media files under %s — nothing could be measured"
              % args.path, file=sys.stderr)
        return 1

    checks = list(ALL_CHECKS)
    if args.only:
        checks = [c.strip() for c in args.only.split(",") if c.strip()]
    if args.skip:
        drop = {c.strip() for c in args.skip.split(",")}
        checks = [c for c in checks if c not in drop]
    if "probe" not in checks:
        checks = ["probe"] + checks

    script_data = None
    if args.script:
        if not os.path.exists(args.script):
            print("script path does not exist: %s" % args.script, file=sys.stderr)
            return 2
        script_data = parse_script(args.script)

    opts = {
        "preset": args.preset,
        "checks": set(checks),
        "script_data": script_data,
        "expected_name": args.expected_name,
        "known_names": ([n.strip() for n in args.known_names.split(",")]
                        if args.known_names else None),
        "expect_duration": args.expect_duration,
        "expect_width": args.expect_width,
        "expect_height": args.expect_height,
        "expect_fps": args.expect_fps,
        "expect_channels": args.expect_channels,
        "expect_rate": args.expect_rate,
        "max_silence": (args.max_silence if args.max_silence is not None
                        else (5.0 if args.preset == "podcast" else 3.0)),
    }

    any_fail = False
    any_measured = False
    for f in files:
        results, measured = check_file(f, opts)
        any_measured = any_measured or measured
        failed = any(r.status == "FAIL" for r in results)
        any_fail = any_fail or failed
        if args.json:
            print(json.dumps({"file": f,
                              "verdict": "FAIL" if failed else "PASS",
                              "measured_any": measured,
                              "checks": [r.as_dict() for r in results]}))
        else:
            print("%s  %s" % ("FAIL" if failed else "PASS", f))
            for r in results:
                if r.name == "probe":
                    continue
                print("  %-4s  %-16s %s" % (r.status, r.name, r.message))
    if any_fail or not any_measured:
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
