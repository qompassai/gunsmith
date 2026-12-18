#!/usr/bin/env python3
# delivery-check@1 — check a finished media file against a named
# delivery profile and report PASS / WARN / FAIL per row.
#
# Adapted in shape from kajisho5/ffmpeg-skill's check.py (MIT; see
# references/UPSTREAM.md): named profiles from one delivery table,
# rows carry measured vs expected plus the fix, unmeasurable = FAIL.
# The profiles below are the ESTATE's delivery targets, not upstream's
# platform table.
#
# Contract (input):  one media file with the streams its profile
#                    requires; read-only — this tool never writes media.
# Contract (output): a row report on stdout; with --json, the
#                    structured result of guide section 23 (status,
#                    output, commands, probe, output_identity, checks,
#                    verified). Exit 0 = no FAIL row; 1 = a FAIL row or
#                    an unmeasurable required fact (fail-closed);
#                    2 = usage / probe failure.
# SPEC: --contract --json derives input_schema from this file's own
# argparse parser at runtime (guide section 22). There is no second,
# hand-maintained schema to drift.
# Requires: ffmpeg, ffprobe, python3 >= 3.10 (stdlib only).

import argparse
import json
import os
import subprocess
import sys

TOOL = "delivery-check@1"

# The delivery table. Facts a parser cannot express live here (the
# SPEC split: input_schema is parser-derived; delivery facts are the
# hand-authored table). kind: "format" = the file's measurable format
# facts; "judgement" = a policy bound whose breach is a WARN unless
# the caller states it as their own limit.
PROFILES = {
    "youtube": {
        "video_codec": "h264",
        "pix_fmt": "yuv420p",
        "color_space": "bt709",
        "color_range": "tv",
        "min_width": 1280,
        "min_height": 720,
        "fps_min": 24.0,
        "fps_max": 60.0,
        "audio_codec": "aac",
        "audio_channels": 2,
        "audio_sample_rate": 48000,
        "loudness_i": -14.0,
        "loudness_tol": 2.0,
        "true_peak_max": -1.0,
    },
    "vertical-short": {
        "video_codec": "h264",
        "pix_fmt": "yuv420p",
        "color_space": "bt709",
        "color_range": "tv",
        "width": 720,
        "height": 1280,
        "fps_min": 24.0,
        "fps_max": 60.0,
        "audio_codec": "aac",
        "audio_channels": 2,
        "audio_sample_rate": 48000,
        "loudness_i": -14.0,
        "loudness_tol": 2.0,
        "true_peak_max": -1.0,
    },
    "podcast-audio": {
        "audio_only": True,
        "audio_codec": "aac",
        "audio_channels": 2,
        "audio_sample_rate": 48000,
        "loudness_i": -16.0,
        "loudness_tol": 2.0,
        "true_peak_max": -1.5,
    },
}

# FFmpeg components this tool needs, resolved by the section-26
# capability census before a run is trusted.
CAPABILITIES = {
    "required": ["binary:ffprobe", "binary:ffmpeg", "filter:loudnorm"],
    "conditional": [],
}


def build_parser():
    p = argparse.ArgumentParser(
        prog="delivery-check",
        description="Check a media file against a named delivery profile.",
    )
    p.add_argument("input", nargs="?", help="media file to check (never modified)")
    p.add_argument(
        "--profile",
        choices=sorted(PROFILES),
        help="delivery profile from the delivery table",
    )
    p.add_argument(
        "--json",
        action="store_true",
        help="print the structured result document (guide section 23)",
    )
    p.add_argument(
        "--contract",
        action="store_true",
        help="print this tool's machine-readable contract as JSON and exit; "
        "input_schema is derived from this parser at runtime",
    )
    p.add_argument(
        "--max-duration",
        type=float,
        default=None,
        metavar="SECONDS",
        help="caller's own duration limit; over it is a FAIL row",
    )
    return p


def contract_json(parser):
    """SPEC: derive input_schema from the live parser object.

    Every property below comes from the argparse actions themselves —
    flags, types, defaults, required, choices — so the schema cannot
    drift from the CLI. The rest of the contract (capabilities,
    verification, delivery facts) is the hand-authored table, the
    facts a parser cannot express.
    """
    type_names = {str: "string", float: "number", int: "integer"}
    properties = {}
    required = []
    for action in parser._actions:
        if not action.option_strings and action.dest == "help":
            continue
        if action.dest == "help":
            continue
        prop = {"help": action.help or ""}
        if action.option_strings:
            prop["flags"] = list(action.option_strings)
        if isinstance(action, argparse._StoreTrueAction):
            prop["type"] = "boolean"
        elif action.type is not None:
            prop["type"] = type_names.get(action.type, "string")
        else:
            prop["type"] = "string"
        if action.default not in (None, False, argparse.SUPPRESS):
            prop["default"] = action.default
        if getattr(action, "choices", None):
            prop["enum"] = list(action.choices)
        if action.required:
            required.append(action.dest)
        properties[action.dest] = prop
    return {
        "tool": TOOL,
        "contract_version": 1,
        "role": "verification",
        "mutates_input": False,
        "input_schema": {
            "type": "object",
            "properties": properties,
            "required": required,
        },
        "capabilities": CAPABILITIES,
        "verification": [],
        "output_schema": {
            "fields": [
                "status",
                "tool",
                "output",
                "commands",
                "probe",
                "output_identity",
                "checks",
                "verified",
            ]
        },
    }


def run(argv, commands):
    commands.append(list(argv))
    return subprocess.run(argv, capture_output=True, text=True)


def probe(path, commands):
    argv = [
        "ffprobe", "-v", "error",
        "-show_entries",
        "stream=codec_type,codec_name,width,height,pix_fmt,"
        "color_space,color_range,avg_frame_rate,channels,sample_rate",
        "-show_entries", "format=duration",
        "-of", "json", path,
    ]
    proc = run(argv, commands)
    if proc.returncode != 0:
        return None, proc.stderr.strip()
    try:
        return json.loads(proc.stdout), ""
    except json.JSONDecodeError as exc:
        return None, f"ffprobe output not JSON: {exc}"


def measure_loudness(path, commands):
    """Two numbers from one loudnorm analysis pass (guide section 12):
    integrated loudness and true peak of the first audio stream."""
    argv = [
        "ffmpeg", "-v", "info", "-i", path,
        "-map", "0:a:0",
        "-af", "loudnorm=print_format=json",
        "-f", "null", "-",
    ]
    proc = run(argv, commands)
    text = proc.stderr
    start = text.rfind("[Parsed_loudnorm")
    if start < 0:
        return None, None
    brace = text.find("{", start)
    end = text.find("}", brace)
    if brace < 0 or end < 0:
        return None, None
    try:
        data = json.loads(text[brace:end + 1])
        return float(data["input_i"]), float(data["input_tp"])
    except (json.JSONDecodeError, KeyError, ValueError):
        return None, None


def fps_of(stream):
    rate = stream.get("avg_frame_rate") or "0/1"
    try:
        num, den = rate.split("/")
        den = float(den)
        return float(num) / den if den else 0.0
    except (ValueError, ZeroDivisionError):
        return 0.0


def check_file(path, profile_name, max_duration):
    spec = PROFILES[profile_name]
    commands = []
    rows = []

    def row(name, kind, status, measured, expected, fix):
        rows.append({
            "name": name, "kind": kind, "status": status,
            "measured": measured, "expected": expected, "fix": fix,
        })

    data, err = probe(path, commands)
    if data is None:
        return {
            "status": "failed",
            "error": {"kind": "input", "reason": "probe_failed",
                      "message": err or "ffprobe failed"},
            "commands": commands,
            "checks": [],
            "verified": False,
        }

    streams = data.get("streams", [])
    video = next((s for s in streams if s.get("codec_type") == "video"), None)
    audio = next((s for s in streams if s.get("codec_type") == "audio"), None)
    duration = None
    try:
        duration = float(data.get("format", {}).get("duration"))
    except (TypeError, ValueError):
        pass

    if not spec.get("audio_only"):
        if video is None:
            row("video_stream", "format", "FAIL", None, "present",
                "the profile requires a video stream; none was found")
        else:
            if video.get("codec_name") != spec["video_codec"]:
                row("video_codec", "format", "FAIL", video.get("codec_name"),
                    spec["video_codec"],
                    f"re-encode video to {spec['video_codec']} "
                    "(finish-encode@1 with explicit CRF/preset)")
            else:
                row("video_codec", "format", "PASS", video.get("codec_name"),
                    spec["video_codec"], "")
            if video.get("pix_fmt") != spec["pix_fmt"]:
                row("pix_fmt", "format", "FAIL", video.get("pix_fmt"),
                    spec["pix_fmt"],
                    f"convert pixel format to {spec['pix_fmt']} explicitly")
            else:
                row("pix_fmt", "format", "PASS", video.get("pix_fmt"),
                    spec["pix_fmt"], "")
            for field, key in (("color_space", "color_space"),
                               ("color_range", "color_range")):
                if video.get(key) != spec[field]:
                    row(field, "format", "FAIL", video.get(key), spec[field],
                        f"tag and convert colour explicitly as {spec[field]} "
                        "(guide section 7); untagged is not a pass")
                else:
                    row(field, "format", "PASS", video.get(key), spec[field], "")
            width, height = video.get("width"), video.get("height")
            if "width" in spec:
                ok = width == spec["width"] and height == spec["height"]
                row("dimensions", "format", "PASS" if ok else "FAIL",
                    f"{width}x{height}", f"{spec['width']}x{spec['height']}",
                    "" if ok else "reframe with reframe@1 to the exact size")
            else:
                ok = (width or 0) >= spec["min_width"] and \
                     (height or 0) >= spec["min_height"]
                row("dimensions", "format", "PASS" if ok else "FAIL",
                    f"{width}x{height}",
                    f">= {spec['min_width']}x{spec['min_height']}",
                    "" if ok else "source is below the profile's floor; "
                    "re-export at delivery size")
            fps = fps_of(video)
            ok = spec["fps_min"] <= fps <= spec["fps_max"]
            row("fps", "format", "PASS" if ok else "FAIL", round(fps, 3),
                f"{spec['fps_min']}..{spec['fps_max']}",
                "" if ok else "conform frame rate explicitly (fps filter)")

    if audio is None:
        row("audio_stream", "format", "FAIL", None, "present",
            "the profile requires an audio stream; none was found")
    else:
        if audio.get("codec_name") != spec["audio_codec"]:
            row("audio_codec", "format", "FAIL", audio.get("codec_name"),
                spec["audio_codec"],
                f"re-encode audio to {spec['audio_codec']}")
        else:
            row("audio_codec", "format", "PASS", audio.get("codec_name"),
                spec["audio_codec"], "")
        if audio.get("channels") != spec["audio_channels"]:
            row("audio_channels", "format", "FAIL", audio.get("channels"),
                spec["audio_channels"],
                "state the channel layout in argv (-ac) and re-encode")
        else:
            row("audio_channels", "format", "PASS", audio.get("channels"),
                spec["audio_channels"], "")
        try:
            rate = int(audio.get("sample_rate"))
        except (TypeError, ValueError):
            rate = None
        if rate != spec["audio_sample_rate"]:
            row("audio_sample_rate", "format", "FAIL", rate,
                spec["audio_sample_rate"],
                "resample explicitly in argv (-ar) and re-encode")
        else:
            row("audio_sample_rate", "format", "PASS", rate,
                spec["audio_sample_rate"], "")

    if audio is not None:
        loud_i, true_peak = measure_loudness(path, commands)
        if loud_i is None:
            # Fail-closed: a required fact that cannot be measured is
            # a FAIL, never a silent pass.
            row("loudness_i", "format", "FAIL", None,
                f"{spec['loudness_i']} +/- {spec['loudness_tol']} LUFS",
                "loudness could not be measured; the check does not pass "
                "what it cannot measure")
            row("true_peak", "format", "FAIL", None,
                f"<= {spec['true_peak_max']} dBTP",
                "true peak could not be measured")
        else:
            ok = abs(loud_i - spec["loudness_i"]) <= spec["loudness_tol"]
            row("loudness_i", "format", "PASS" if ok else "FAIL",
                round(loud_i, 2),
                f"{spec['loudness_i']} +/- {spec['loudness_tol']} LUFS",
                "" if ok else "normalize with two-pass loudnorm to the "
                "profile target (guide section 12) and re-check")
            ok = true_peak <= spec["true_peak_max"]
            row("true_peak", "format", "PASS" if ok else "FAIL",
                round(true_peak, 2), f"<= {spec['true_peak_max']} dBTP",
                "" if ok else "re-normalize with the true-peak ceiling "
                "stated; lossy encoders overshoot, so re-measure")

    if max_duration is not None:
        ok = duration is not None and duration <= max_duration
        row("duration_limit", "judgement", "PASS" if ok else "FAIL",
            None if duration is None else round(duration, 2),
            f"<= {max_duration} s (caller's limit)",
            "" if ok else "the file exceeds the caller's stated limit")

    failed = any(r["status"] == "FAIL" for r in rows)
    stat = os.stat(path)
    probe_summary = {
        "streams": len(streams),
        "duration": duration,
        "video": None if video is None else {
            "codec": video.get("codec_name"),
            "width": video.get("width"),
            "height": video.get("height"),
            "pix_fmt": video.get("pix_fmt"),
        },
        "audio": None if audio is None else {
            "codec": audio.get("codec_name"),
            "channels": audio.get("channels"),
            "sample_rate": audio.get("sample_rate"),
        },
    }
    return {
        "status": "failed" if failed else "passed",
        "tool": TOOL,
        "profile": profile_name,
        "output": os.path.abspath(path),
        "commands": commands,
        "probe": probe_summary,
        "output_identity": {"size": stat.st_size, "mtime_ns": stat.st_mtime_ns},
        "checks": rows,
        "verified": not failed,
    }


def main(argv=None):
    parser = build_parser()
    args = parser.parse_args(argv)
    if args.contract:
        print(json.dumps(contract_json(parser), indent=2))
        return 0
    if not args.input or not args.profile:
        parser.error("input and --profile are required unless --contract is given")
    if not os.path.isfile(args.input):
        print(f"error: input missing: {args.input}", file=sys.stderr)
        return 2
    result = check_file(args.input, args.profile, args.max_duration)
    if args.json:
        print(json.dumps(result, indent=2))
    else:
        if result.get("error"):
            print(f"FAIL probe: {result['error']['message']}")
        for r in result["checks"]:
            print(f"{r['status']:4} {r['name']}: measured={r['measured']} "
                  f"expected={r['expected']}"
                  + (f" | fix: {r['fix']}" if r["fix"] else ""))
        print(f"{'PASS' if result['verified'] else 'FAIL'} "
              f"{args.input} against profile {args.profile}")
    return 0 if result["verified"] else 1


if __name__ == "__main__":
    sys.exit(main())
