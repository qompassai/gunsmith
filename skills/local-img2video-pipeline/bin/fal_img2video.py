#!/usr/bin/env python3
"""Image-to-video via the fal.ai queue API (aggregator route).

One script fronts every fal-hosted video model — MiniMax Hailuo,
Kling, Luma, Wan, Grok Imagine — because fal's queue protocol is the
same for all of them: POST https://queue.fal.run/{model}, poll the
returned status_url, then GET the response_url for the result payload.

Auth: $FAL_KEY, or a `pass` entry named by $FAL_PASS_PATH.
Missing key = hard failure before any request.

Usage:
    fal_img2video.py --image-url https://…/still.png \
        --prompt "…" --out clip.mp4
    fal_img2video.py --model fal-ai/kling-video/v2.5-turbo/pro/image-to-video \
        --image-url https://…/still.png --prompt "…" --dry-run

Model-specific parameters beyond prompt/image_url/duration go through
--extra-json (a single JSON object merged into the request body).

Exit codes: 0 success (or a successful dry run), 1 expected failure.
"""

from __future__ import annotations

import argparse
import json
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

QUEUE_BASE = "https://queue.fal.run"
DEFAULT_MODEL = "minimax/hailuo-03/image-to-video"
_DONE_STATUSES = frozenset({"COMPLETED"})
_FAILED_STATUSES = frozenset({"FAILED", "ERROR", "CANCELLED"})


def build_request(args: argparse.Namespace) -> dict[str, Any]:
    """Build the fal request body; validate all inputs."""
    if bool(args.image_url) == bool(args.image_file):
        raise ValidationError("pass exactly one of --image-url or --image-file")
    body: dict[str, Any] = {
        "prompt": args.prompt,
        "image_url": args.image_url or encode_image_data_uri(Path(args.image_file)),
    }
    if args.duration > 0:
        body["duration"] = str(args.duration)
    if args.extra_json:
        try:
            extra = json.loads(args.extra_json)
        except ValueError as exc:
            raise ValidationError(f"--extra-json is not valid JSON: {exc}") from exc
        if not isinstance(extra, dict):
            raise ValidationError("--extra-json must be a JSON object")
        body.update(extra)
    return body


def find_video_url(payload: Any) -> str | None:
    """Extract the first plausible video URL from a fal result payload."""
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
    return None


def run(args: argparse.Namespace) -> int:
    body = build_request(args)
    key = resolve_key("FAL_KEY", "FAL_PASS_PATH", dry_run=args.dry_run)
    headers = {"Authorization": f"Key {key}", "Content-Type": "application/json"}
    submit_url = f"{QUEUE_BASE}/{args.model}"
    if args.dry_run:
        shown = dict(body)
        shown["image_url"] = _shorten(str(shown["image_url"]))
        print_dry_run(
            "fal",
            "POST",
            submit_url,
            headers,
            shown,
            extra_lines=(
                "then: GET <status_url> until COMPLETED",
                f"then: GET <response_url>, download video.url to {args.out}",
            ),
        )
        return 0
    client = HttpClient()
    created = client.request_json("POST", submit_url, headers=headers, body=body)
    status_url = created.get("status_url")
    response_url = created.get("response_url")
    if not status_url or not response_url:
        raise ProviderError(f"fal submit returned no queue URLs: {created}")
    print(f"fal request {created.get('request_id')} submitted", file=sys.stderr)

    def check() -> dict[str, Any] | None:
        status_payload = client.request_json("GET", str(status_url), headers=headers)
        status = status_payload.get("status")
        if status in _DONE_STATUSES:
            return client.request_json("GET", str(response_url), headers=headers)
        if status in _FAILED_STATUSES:
            raise ProviderError(f"fal job {status}: {status_payload}")
        return None

    result = poll_until(
        f"fal job for {args.model}",
        timeout_s=args.timeout_s,
        interval_s=args.poll_interval_s,
        check=check,
    )
    video_url = find_video_url(result)
    if not video_url:
        raise ProviderError(f"fal result has no video URL: {str(result)[:500]}")
    written = client.download(video_url, Path(args.out), headers={})
    print(f"wrote {args.out} ({written} bytes)")
    return 0


def _shorten(value: str) -> str:
    return value if len(value) <= 80 else value[:77] + "…"


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--image-url", default="", help="public URL of the still")
    parser.add_argument(
        "--image-file", default="", help="local still (sent as data URI; not all models accept it)"
    )
    parser.add_argument("--prompt", required=True, help="motion prompt")
    parser.add_argument(
        "--model", default=DEFAULT_MODEL, help="fal model id, e.g. minimax/hailuo-03/image-to-video"
    )
    parser.add_argument("--duration", type=int, default=0, help="seconds; 0 = omit (model default)")
    parser.add_argument("--extra-json", default="", help="JSON object merged into the request body")
    parser.add_argument("--out", default="fal-clip.mp4")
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
