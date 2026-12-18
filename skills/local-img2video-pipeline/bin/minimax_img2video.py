#!/usr/bin/env python3
"""MiniMax Hailuo image-to-video via the MiniMax open platform (paid).

Submits POST /v1/video_generation with the still as first frame, polls
GET /v1/query/video_generation, then resolves the file download URL via
GET /v1/files/retrieve and downloads the clip. Hailuo is the strongest
API route for anime stylization in this pipeline.

Auth: $MINIMAX_API_KEY, or a `pass` entry named by $MINIMAX_PASS_PATH.
Missing key = hard failure before any request.

Usage:
    minimax_img2video.py --image-url https://…/still.png \
        --prompt "anime keyframe, hair sways, push-in" --out clip.mp4
    minimax_img2video.py --image-file still.png --prompt "…" --dry-run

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
    encode_image_base64,
    fail,
    poll_until,
    print_dry_run,
    resolve_key,
)

API_BASE = "https://api.minimax.io/v1"
DEFAULT_MODEL = "MiniMax-Hailuo-2.3"
MAX_DURATION_S = 15
MIN_DURATION_S = 1


def build_request(args: argparse.Namespace) -> dict[str, Any]:
    """Build the video_generation request body; validate all inputs."""
    if not MIN_DURATION_S <= args.duration <= MAX_DURATION_S:
        raise ValidationError(
            f"--duration must be {MIN_DURATION_S}..{MAX_DURATION_S}, got {args.duration}"
        )
    if bool(args.image_url) == bool(args.image_file):
        raise ValidationError("pass exactly one of --image-url or --image-file")
    first_frame = args.image_url or encode_image_base64(Path(args.image_file))
    return {
        "model": args.model,
        "prompt": args.prompt,
        "first_frame_image": first_frame,
        "duration": args.duration,
        "resolution": args.resolution,
    }


def require_ok(payload: dict[str, Any], what: str) -> dict[str, Any]:
    """MiniMax wraps results in base_resp; surface its errors verbatim."""
    base = payload.get("base_resp") or {}
    if base.get("status_code", 0) != 0:
        raise ProviderError(f"minimax {what}: {base.get('status_msg')}")
    return payload


def run(args: argparse.Namespace) -> int:
    body = build_request(args)
    key = resolve_key("MINIMAX_API_KEY", "MINIMAX_PASS_PATH", dry_run=args.dry_run)
    headers = {"Authorization": f"Bearer {key}", "Content-Type": "application/json"}
    submit_url = f"{API_BASE}/video_generation"
    if args.dry_run:
        shown = dict(body)
        shown["first_frame_image"] = _shorten(str(shown["first_frame_image"]))
        print_dry_run(
            "minimax",
            "POST",
            submit_url,
            headers,
            shown,
            extra_lines=(
                f"then: GET {API_BASE}/query/video_generation?task_id=<id>",
                f"then: GET {API_BASE}/files/retrieve?file_id=<id>, download to {args.out}",
            ),
        )
        return 0
    client = HttpClient()
    created = require_ok(
        client.request_json("POST", submit_url, headers=headers, body=body),
        "video_generation",
    )
    task_id = created.get("task_id")
    if not task_id:
        raise ProviderError(f"minimax submit returned no task_id: {created}")
    print(f"minimax task {task_id} submitted", file=sys.stderr)
    query_url = f"{API_BASE}/query/video_generation?task_id={task_id}"

    def check() -> str | None:
        payload = require_ok(client.request_json("GET", query_url, headers=headers), "query")
        status = payload.get("status")
        if status == "Success":
            file_id = payload.get("file_id")
            if not file_id:
                raise ProviderError("minimax task Success with no file_id")
            return str(file_id)
        if status in {"Fail", "Failed"}:
            raise ProviderError(f"minimax task failed: {payload}")
        return None

    file_id = poll_until(
        f"minimax task {task_id}",
        timeout_s=args.timeout_s,
        interval_s=args.poll_interval_s,
        check=check,
    )
    retrieve_url = f"{API_BASE}/files/retrieve?file_id={file_id}"
    payload = require_ok(
        client.request_json("GET", retrieve_url, headers=headers), "files/retrieve"
    )
    download_url = (payload.get("file") or {}).get("download_url")
    if not download_url:
        raise ProviderError(f"minimax retrieve returned no download_url: {payload}")
    written = client.download(str(download_url), Path(args.out), headers={})
    print(f"wrote {args.out} ({written} bytes)")
    return 0


def _shorten(value: str) -> str:
    return value if len(value) <= 80 else value[:77] + "…"


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--image-url", default="", help="public URL of the still")
    parser.add_argument("--image-file", default="", help="local still (sent as base64)")
    parser.add_argument("--prompt", required=True, help="motion prompt")
    parser.add_argument("--model", default=DEFAULT_MODEL)
    parser.add_argument("--resolution", default="768P", help="768P or 1080P")
    parser.add_argument("--duration", type=int, default=6)
    parser.add_argument("--out", default="minimax-clip.mp4")
    parser.add_argument("--timeout-s", type=int, default=900)
    parser.add_argument("--poll-interval-s", type=int, default=10)
    parser.add_argument(
        "--dry-run", action="store_true", help="validate and print the request; send nothing"
    )
    args = parser.parse_args()
    try:
        return run(args)
    except I2VError as exc:
        return fail(str(exc))


if __name__ == "__main__":
    sys.exit(main())
