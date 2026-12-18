#!/usr/bin/env python3
"""Free still generation via Pollinations (no key, rate-limited).

GET https://image.pollinations.ai/prompt/{prompt} returns a generated
image directly. This is the pipeline's zero-cost still route: anonymous
access is throttled (about one request per 15 s), output may carry a
watermark depending on model/settings, and the model catalog rotates —
treat it as a drafting route, not a finals route. Verified live on
2026-10-12: HTTP 200 with a real 512x512 JPEG for a style prompt.

No auth. No key is read or needed.

Usage:
    pollinations_still.py --prompt "anime keyframe, rim light" \
        --out still.jpg --seed 42
    pollinations_still.py --prompt "…" --dry-run

Exit codes: 0 success (or a successful dry run), 1 expected failure.
"""

from __future__ import annotations

import argparse
import sys
import urllib.parse
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from i2v_common import HttpClient, I2VError, ValidationError, fail

API_BASE = "https://image.pollinations.ai/prompt"
MAX_DIMENSION_PX = 2_048
MIN_DIMENSION_PX = 64


def build_url(args: argparse.Namespace) -> str:
    """Build the generation URL; validate all inputs."""
    for name in ("width", "height"):
        value = getattr(args, name)
        if not MIN_DIMENSION_PX <= value <= MAX_DIMENSION_PX:
            raise ValidationError(
                f"--{name} must be {MIN_DIMENSION_PX}..{MAX_DIMENSION_PX}, got {value}"
            )
    if not args.prompt.strip():
        raise ValidationError("--prompt must not be empty")
    query = urllib.parse.urlencode(
        {
            "width": args.width,
            "height": args.height,
            "seed": args.seed,
            "model": args.model,
            "nologo": "true",
        }
    )
    return f"{API_BASE}/{urllib.parse.quote(args.prompt, safe='')}?{query}"


def run(args: argparse.Namespace) -> int:
    url = build_url(args)
    if args.dry_run:
        print("DRY RUN — pollinations: no request will be sent")
        print(f"GET {url}")
        print(f"then: save response body to {args.out}")
        return 0
    client = HttpClient()
    written = client.download(url, Path(args.out), headers={})
    print(f"wrote {args.out} ({written} bytes)")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--prompt", required=True)
    parser.add_argument("--model", default="flux")
    parser.add_argument("--width", type=int, default=1024)
    parser.add_argument("--height", type=int, default=1024)
    parser.add_argument("--seed", type=int, default=42)
    parser.add_argument("--out", default="pollinations-still.jpg")
    parser.add_argument("--dry-run", action="store_true", help="print the URL; send nothing")
    args = parser.parse_args()
    try:
        return run(args)
    except I2VError as exc:
        return fail(str(exc))


if __name__ == "__main__":
    sys.exit(main())
