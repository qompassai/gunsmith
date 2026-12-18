#!/usr/bin/env python3
"""Runway image-to-video via the Runway developer API (paid route).

Submits one still image plus a motion prompt to POST /v1/image_to_video,
polls GET /v1/tasks/{id}, and downloads the finished clip.

Auth: $RUNWAYML_API_SECRET, or a `pass` entry named by
$RUNWAYML_PASS_PATH. Missing key = hard failure before any request.

Usage:
    runway_img2video.py --image-url https://…/still.png \
        --prompt "slow push-in, braids sway" --out clip.mp4
    runway_img2video.py --image-file still.png --prompt "…" --dry-run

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

API_BASE = "https://api.dev.runwayml.com/v1"
API_VERSION = "2024-11-06"
DEFAULT_MODEL = "gen4_turbo"
DEFAULT_RATIO = "1280:720"
VALID_DURATIONS_S = (5, 10)


def build_request(args: argparse.Namespace) -> dict[str, Any]:
    """Build the image_to_video request body; validate all inputs."""
    if args.duration not in VALID_DURATIONS_S:
        raise ValidationError(f"--duration must be one of {VALID_DURATIONS_S}, got {args.duration}")
    if bool(args.image_url) == bool(args.image_file):
        raise ValidationError("pass exactly one of --image-url or --image-file")
    prompt_image = args.image_url or encode_image_data_uri(Path(args.image_file))
    return {
        "model": args.model,
        "promptImage": prompt_image,
        "promptText": args.prompt,
        "duration": args.duration,
        "ratio": args.ratio,
    }


def run(args: argparse.Namespace) -> int:
    body = build_request(args)
    key = resolve_key("RUNWAYML_API_SECRET", "RUNWAYML_PASS_PATH", dry_run=args.dry_run)
    headers = {
        "Authorization": f"Bearer {key}",
        "Content-Type": "application/json",
        "X-Runway-Version": API_VERSION,
    }
    submit_url = f"{API_BASE}/image_to_video"
    if args.dry_run:
        print_dry_run(
            "runway",
            "POST",
            submit_url,
            headers,
            {**body, "promptImage": _shorten(body["promptImage"])},
            extra_lines=(
                f"then: GET {API_BASE}/tasks/<task_id> until SUCCEEDED",
                f"then: download output[0] to {args.out}",
            ),
        )
        return 0
    client = HttpClient()
    created = client.request_json("POST", submit_url, headers=headers, body=body)
    task_id = created.get("id")
    if not task_id:
        raise ProviderError(f"runway submit returned no task id: {created}")
    task_url = f"{API_BASE}/tasks/{task_id}"
    print(f"runway task {task_id} submitted", file=sys.stderr)

    def check() -> str | None:
        task = client.request_json("GET", task_url, headers=headers)
        status = task.get("status")
        if status == "SUCCEEDED":
            output = task.get("output") or []
            if not output:
                raise ProviderError("runway task SUCCEEDED with no output")
            return str(output[0])
        if status in {"FAILED", "CANCELLED"}:
            detail = task.get("failure") or status
            raise ProviderError(f"runway task {status}: {detail}")
        return None

    video_url = poll_until(
        f"runway task {task_id}",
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
    parser.add_argument("--image-url", default="", help="public URL of the still")
    parser.add_argument("--image-file", default="", help="local still (sent as data URI)")
    parser.add_argument("--prompt", required=True, help="motion prompt")
    parser.add_argument("--model", default=DEFAULT_MODEL)
    parser.add_argument("--ratio", default=DEFAULT_RATIO)
    parser.add_argument("--duration", type=int, default=5, choices=VALID_DURATIONS_S)
    parser.add_argument("--out", default="runway-clip.mp4")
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
