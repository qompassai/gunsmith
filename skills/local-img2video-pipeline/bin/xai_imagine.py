#!/usr/bin/env python3
"""Grok Imagine via the xAI API: stills and image-to-video (paid route).

Subcommands:
    still  POST /v1/images/generations  -> downloads each returned image
    video  POST /v1/videos/generations  -> polls GET /v1/videos/{id},
           downloads the finished clip (text-to-video when no image given)

xAI's Imagine API is first-party (docs.x.ai), async for video, and the
only API that exposes Grok Imagine directly. There is no verified free
API tier: usage is metered per image / per video second. The consumer
Grok app free plan is a separate, watermarked, non-API surface.

Auth: $XAI_API_KEY, or a `pass` entry named by $XAI_PASS_PATH.
Missing key = hard failure before any request.

Usage:
    xai_imagine.py still --prompt "anime keyframe, rim light" --out-dir stills
    xai_imagine.py video --image-url https://…/still.png \
        --prompt "braids sway, slow push-in" --duration 6 --out clip.mp4
    xai_imagine.py video --prompt "…" --dry-run

Exit codes: 0 success (or a successful dry run), 1 expected failure.
"""

from __future__ import annotations

import argparse
import sys
from pathlib import Path
from typing import Any

sys.path.insert(0, str(Path(__file__).resolve().parent))
from i2v_common import (
    HttpClient,
    I2VError,
    ProviderError,
    ValidationError,
    encode_image_data_uri,
    fail,
    poll_until,
    print_dry_run,
    resolve_key,
)

API_BASE = "https://api.x.ai/v1"
IMAGE_MODEL = "grok-imagine-image"
VIDEO_MODEL = "grok-imagine-video"
MAX_DURATION_S = 15
MAX_STILLS = 10


def headers_for(key: str) -> dict[str, str]:
    return {"Authorization": f"Bearer {key}", "Content-Type": "application/json"}


def run_still(args: argparse.Namespace) -> int:
    if not 1 <= args.n <= MAX_STILLS:
        raise ValidationError(f"--n must be 1..{MAX_STILLS}, got {args.n}")
    body: dict[str, Any] = {
        "model": args.model,
        "prompt": args.prompt,
        "n": args.n,
        "aspect_ratio": args.aspect_ratio,
        "response_format": "url",
    }
    key = resolve_key("XAI_API_KEY", "XAI_PASS_PATH", dry_run=args.dry_run)
    headers = headers_for(key)
    url = f"{API_BASE}/images/generations"
    if args.dry_run:
        print_dry_run(
            "xai",
            "POST",
            url,
            headers,
            body,
            extra_lines=(f"then: download data[].url into {args.out_dir}/",),
        )
        return 0
    client = HttpClient()
    payload = client.request_json("POST", url, headers=headers, body=body)
    items = payload.get("data") or []
    if not items:
        raise ProviderError(f"xai still returned no images: {payload}")
    out_dir = Path(args.out_dir)
    out_dir.mkdir(parents=True, exist_ok=True)
    for index, item in enumerate(items):
        image_url = item.get("url")
        if not image_url:
            raise ProviderError(f"xai still item {index} has no url: {item}")
        dest = out_dir / f"grok-still-{index:02d}.jpg"
        written = client.download(str(image_url), dest, headers={})
        print(f"wrote {dest} ({written} bytes)")
    return 0


def build_video_body(args: argparse.Namespace) -> dict[str, Any]:
    if not 1 <= args.duration <= MAX_DURATION_S:
        raise ValidationError(f"--duration must be 1..{MAX_DURATION_S}, got {args.duration}")
    if args.image_url and args.image_file:
        raise ValidationError("pass at most one of --image-url or --image-file")
    body: dict[str, Any] = {
        "model": args.model,
        "prompt": args.prompt,
        "duration": args.duration,
        "resolution": args.resolution,
        "aspect_ratio": args.aspect_ratio,
    }
    if args.image_url:
        body["image"] = {"url": args.image_url}
    elif args.image_file:
        body["image"] = {"url": encode_image_data_uri(Path(args.image_file))}
    return body


def find_video_url(payload: Any) -> str | None:
    """Tolerant extraction: video.url, then any nested mp4/webm URL."""
    if isinstance(payload, dict):
        video = payload.get("video")
        if isinstance(video, dict) and isinstance(video.get("url"), str):
            return video["url"]
        for value in payload.values():
            found = find_video_url(value)
            if found:
                return found
    if isinstance(payload, list):
        for item in payload:
            found = find_video_url(item)
            if found:
                return found
    if (
        isinstance(payload, str)
        and payload.startswith("https://")
        and (".mp4" in payload or ".webm" in payload)
    ):
        return payload
    return None


def run_video(args: argparse.Namespace) -> int:
    body = build_video_body(args)
    key = resolve_key("XAI_API_KEY", "XAI_PASS_PATH", dry_run=args.dry_run)
    headers = headers_for(key)
    submit_url = f"{API_BASE}/videos/generations"
    if args.dry_run:
        shown = dict(body)
        if "image" in shown:
            shown["image"] = {"url": _shorten(str(shown["image"]["url"]))}
        poll_note = (
            f"then: GET {API_BASE}/videos/<request_id> until status=done; download to {args.out}"
        )
        print_dry_run(
            "xai",
            "POST",
            submit_url,
            headers,
            shown,
            extra_lines=(poll_note,),
        )
        return 0
    client = HttpClient()
    created = client.request_json("POST", submit_url, headers=headers, body=body)
    request_id = created.get("request_id") or created.get("id")
    if not request_id:
        raise ProviderError(f"xai submit returned no request_id: {created}")
    poll_url = f"{API_BASE}/videos/{request_id}"
    print(f"xai video request {request_id} submitted", file=sys.stderr)

    def check() -> str | None:
        payload = client.request_json("GET", poll_url, headers=headers)
        status = payload.get("status")
        if status == "done":
            video_url = find_video_url(payload)
            if not video_url:
                raise ProviderError(f"xai done but no video URL: {payload}")
            return video_url
        if status in {"failed", "expired"}:
            raise ProviderError(f"xai video {status}: {payload}")
        return None

    video_url = poll_until(
        f"xai video {request_id}",
        timeout_s=args.timeout_s,
        interval_s=args.poll_interval_s,
        check=check,
    )
    written = client.download(video_url, Path(args.out), headers={})
    print(f"wrote {args.out} ({written} bytes)")
    return 0


def _shorten(value: str) -> str:
    return value if len(value) <= 80 else value[:77] + "…"


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    sub = parser.add_subparsers(dest="command", required=True)

    still = sub.add_parser("still", help="generate still image(s)")
    still.add_argument("--prompt", required=True)
    still.add_argument("--model", default=IMAGE_MODEL)
    still.add_argument("--n", type=int, default=1)
    still.add_argument("--aspect-ratio", default="16:9")
    still.add_argument("--out-dir", default="grok-stills")
    still.add_argument("--dry-run", action="store_true")
    still.set_defaults(handler=run_still)

    video = sub.add_parser("video", help="generate a video clip")
    video.add_argument("--prompt", required=True)
    video.add_argument("--model", default=VIDEO_MODEL)
    video.add_argument("--image-url", default="")
    video.add_argument("--image-file", default="")
    video.add_argument("--duration", type=int, default=6)
    video.add_argument("--resolution", default="720p", choices=("480p", "720p"))
    video.add_argument("--aspect-ratio", default="16:9")
    video.add_argument("--out", default="grok-clip.mp4")
    video.add_argument("--timeout-s", type=int, default=900)
    video.add_argument("--poll-interval-s", type=int, default=10)
    video.add_argument("--dry-run", action="store_true")
    video.set_defaults(handler=run_video)

    args = parser.parse_args()
    try:
        return int(args.handler(args))
    except I2VError as exc:
        return fail(str(exc))


if __name__ == "__main__":
    sys.exit(main())
