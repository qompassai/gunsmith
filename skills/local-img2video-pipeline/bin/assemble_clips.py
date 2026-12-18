#!/usr/bin/env python3
"""FINISH stage: assemble generated clips into one deterministic master.

Concatenates clips in the order given, normalizes them to a single
canvas/fps/codec, and optionally (a) applies a uniform chromatic-
aberration pass (rgbashift — the style grammar's impact-hit treatment,
applied per sequence here; per-shot hits belong to the shot list) and
(b) renders a 4x4 contact sheet for the usual Pax QA pass.

Deterministic by construction: fixed encoder settings, fixed thread
count, metadata stripped, no wall-clock input anywhere. The master is
silent by default — matching the trailer pipeline, where the audio
master is built separately and muxed at the end. Pass --with-audio to
keep clip audio (AAC) instead.

Requires ffmpeg (and ffprobe for the contact sheet) on PATH.

Usage:
    assemble_clips.py clip1.mp4 clip2.mp4 --out master.mp4 \
        --contact-sheet sheet.png
    assemble_clips.py --clips-file shots.txt --out master.mp4 --dry-run

Exit codes: 0 success (or a successful dry run), 1 expected failure.
"""

from __future__ import annotations

import argparse
import json
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from i2v_common import I2VError, ValidationError, fail

FFMPEG_TIMEOUT_S = 1_800
MAX_ABERRATION_PX = 20
MAX_CLIPS = 64
SHEET_TILE = 4
SHEET_TILE_PX = (480, 270)


class ToolError(I2VError):
    """An external tool (ffmpeg/ffprobe) is missing or failed."""


def require_tool(name: str) -> str:
    path = shutil.which(name)
    if path is None:
        raise ToolError(f"{name} not found on PATH")
    return path


def validate_clips(clips: list[str]) -> list[Path]:
    if not clips:
        raise ValidationError("no clips given")
    if len(clips) > MAX_CLIPS:
        raise ValidationError(f"at most {MAX_CLIPS} clips, got {len(clips)}")
    paths = [Path(clip) for clip in clips]
    for path in paths:
        if not path.is_file():
            raise ValidationError(f"clip not found: {path}")
    return paths


def run_tool(argv: list[str], *, dry_run: bool) -> str:
    """Run one external tool with bounds, or just print its argv."""
    if dry_run:
        print("WOULD RUN:", json.dumps(argv))
        return ""
    try:
        proc = subprocess.run(
            argv,
            shell=False,
            capture_output=True,
            text=True,
            timeout=FFMPEG_TIMEOUT_S,
            check=False,
        )
    except subprocess.TimeoutExpired as exc:
        raise ToolError(f"timed out running {argv[0]}") from exc
    except OSError as exc:
        raise ToolError(f"could not launch {argv[0]}: {exc}") from exc
    if proc.returncode != 0:
        raise ToolError(f"{argv[0]} failed: {proc.stderr[-1_000:]}")
    return proc.stdout


def probe_duration_s(ffprobe: str, clip: Path, *, dry_run: bool) -> float:
    argv = [
        ffprobe,
        "-v",
        "error",
        "-show_entries",
        "format=duration",
        "-of",
        "json",
        str(clip),
    ]
    out = run_tool(argv, dry_run=dry_run)
    if dry_run:
        return 1.0
    try:
        return float(json.loads(out)["format"]["duration"])
    except (ValueError, KeyError, TypeError) as exc:
        raise ToolError(f"could not probe duration of {clip}") from exc


def build_filter(args: argparse.Namespace) -> str:
    width, height = args.width, args.height
    chain = (
        f"scale={width}:{height}:force_original_aspect_ratio=decrease,"
        f"pad={width}:{height}:(ow-iw)/2:(oh-ih)/2,"
        f"fps={args.fps},setsar=1"
    )
    if args.aberration > 0:
        px = args.aberration
        chain += f",rgbashift=rh={px}:bh={-px}"
    return chain


def assemble(args: argparse.Namespace, clips: list[Path]) -> None:
    ffmpeg = require_tool("ffmpeg")
    with tempfile.TemporaryDirectory(prefix="i2v-assemble-") as tmp:
        list_path = Path(tmp) / "concat.txt"
        lines = []
        for clip in clips:
            escaped = str(clip.resolve()).replace("'", "'\\''")
            lines.append(f"file '{escaped}'")
        list_path.write_text("\n".join(lines) + "\n", encoding="utf-8")
        argv = [
            ffmpeg,
            "-y",
            "-f",
            "concat",
            "-safe",
            "0",
            "-i",
            str(list_path),
            "-vf",
            build_filter(args),
            "-c:v",
            "libx264",
            "-preset",
            "medium",
            "-crf",
            "18",
            "-pix_fmt",
            "yuv420p",
            "-threads",
            "4",
            "-map_metadata",
            "-1",
        ]
        argv += ["-c:a", "aac", "-b:a", "192k"] if args.with_audio else ["-an"]
        argv += ["-movflags", "+faststart", args.out]
        run_tool(argv, dry_run=args.dry_run)
    if not args.dry_run:
        size = Path(args.out).stat().st_size
        print(f"wrote {args.out} ({size} bytes from {len(clips)} clips)")


def contact_sheet(args: argparse.Namespace, clips: list[Path]) -> None:
    ffmpeg = require_tool("ffmpeg")
    ffprobe = require_tool("ffprobe")
    total_s = sum(probe_duration_s(ffprobe, clip, dry_run=args.dry_run) for clip in clips)
    tiles = SHEET_TILE * SHEET_TILE
    step_s = max(total_s / tiles, 0.1)
    tile_w, tile_h = SHEET_TILE_PX
    argv = [
        ffmpeg,
        "-y",
        "-i",
        args.out,
        "-vf",
        f"fps=1/{step_s:.3f},scale={tile_w}:{tile_h},tile={SHEET_TILE}x{SHEET_TILE}",
        "-frames:v",
        "1",
        args.contact_sheet,
    ]
    run_tool(argv, dry_run=args.dry_run)
    if not args.dry_run:
        print(f"wrote {args.contact_sheet} (contact sheet, {total_s:.1f}s span)")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("clips", nargs="*", help="clips in playback order")
    parser.add_argument("--clips-file", default="", help="text file with one clip path per line")
    parser.add_argument("--out", required=True)
    parser.add_argument(
        "--contact-sheet", default="", help="also write a 4x4 contact sheet PNG here"
    )
    parser.add_argument(
        "--aberration",
        type=int,
        default=0,
        help=f"chromatic aberration shift px (0..{MAX_ABERRATION_PX})",
    )
    parser.add_argument("--width", type=int, default=1920)
    parser.add_argument("--height", type=int, default=1080)
    parser.add_argument("--fps", type=int, default=24)
    parser.add_argument(
        "--with-audio", action="store_true", help="keep clip audio instead of a silent master"
    )
    parser.add_argument(
        "--dry-run", action="store_true", help="print the exact ffmpeg commands; run nothing"
    )
    args = parser.parse_args()
    try:
        if not 0 <= args.aberration <= MAX_ABERRATION_PX:
            raise ValidationError(f"--aberration must be 0..{MAX_ABERRATION_PX}")
        clip_names = list(args.clips)
        if args.clips_file:
            clip_names += [
                line.strip()
                for line in Path(args.clips_file).read_text(encoding="utf-8").splitlines()
                if line.strip()
            ]
        clips = validate_clips(clip_names)
        assemble(args, clips)
        if args.contact_sheet:
            contact_sheet(args, clips)
        return 0
    except I2VError as exc:
        return fail(str(exc))


if __name__ == "__main__":
    sys.exit(main())
