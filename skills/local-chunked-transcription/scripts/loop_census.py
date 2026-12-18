#!/usr/bin/env python3
"""Repetition/loop census for the chunked-transcription lane.

Purpose: measure how much of a whisper transcript is repetition
loops (the same segment text hallucinated again and again over
near-silent audio) instead of recoverable narration, so a
manifest can record the recoverable share beside the stitch
verify.

Counting rule (rule id ``normalized-segment-v1``) — one rule for
every transcript, never fitted per episode:

1. A *phrase* is one transcript segment's text after
   normalisation: Unicode casefold, whitespace runs collapsed
   to single spaces, ends trimmed. Punctuation is RETAINED as
   part of the identity (see the note below).
2. Within one scope (a single chunk, or the whole stitched
   transcript), count how many segments carry each distinct
   normalised phrase.
3. A phrase is a *loop phrase* when its count is strictly
   greater than ``LOOP_THRESHOLD`` (>8, i.e. 9 or more
   occurrences — the hand-measurement definition this census
   reproduces).
4. ``loop_segments`` is the number of segments whose phrase is
   a loop phrase; ``loop_share = loop_segments / segments``.
   ``recoverable_segments = segments - loop_segments`` is the
   recoverable-narration estimate a downstream reader should
   use instead of the raw segment count.

Why punctuation is retained: it is the least destructive
normalisation that still merges case/whitespace variants of
the same loop, and the alternative measurably miscounts.
Stripping punctuation turns punctuation-only loop segments
(a common whisper artefact over silence) into empty
non-phrases and merges distinct phrases; on the Fitness Girl
playlist that variant undercounts episode 3 by 78 segments
(87.0% against the hand-measured 89.5%). A minimum-phrase-
length filter was likewise tested and rejected: episode 4's
loop is a short phrase, and requiring >=2 words collapses its
share from 75.4% to 33.6%. Both rejected variants are recorded
in the T-8 report, not hidden.

Frequencies are counted independently inside each scope: a
per-chunk share uses that chunk's own counts, and the overall
share uses the whole stitched transcript's counts. The same
rule therefore applies at both scales; a loop split across a
chunk seam can score lower per chunk than overall, which is
expected and honest, not a defect to tune away.

Clean-room property: this tool prints counts and shares only.
Segment text is read to be counted and is never written to
stdout, to a file, or to a manifest line.

Inputs (file processing only; nothing is played — AUDIO
SILENCE RULE):
- a video directory holding ``transcript.srt`` plus
  ``chunks/chunk<N>.srt`` (the lane's layout on disk), or
- one or more explicit ``.srt`` / ``.json`` / ``.txt`` segment
  files (``.txt`` = whisper plain output, one segment per
  line).

Output: a counts table by default, or with ``--manifest`` the
manifest lines to paste beside ``stitch_verify`` in
MANIFEST.md.

Failure behaviour: unreadable or malformed inputs raise
``CensusError`` and the process exits 2 with the reason on
stderr; no partial output is emitted. All reads are bounded
by the ``MAX_*`` constants below.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from collections import Counter
from dataclasses import dataclass
from pathlib import Path

LOOP_THRESHOLD = 8  # a phrase loops when repeated MORE than this many times
RULE_ID = "normalized-segment-v1"

MAX_FILE_BYTES = 64 * 1024 * 1024
MAX_SEGMENTS = 1_000_000

_CHUNK_SRT_RE = re.compile(r"chunk(\d+)\.srt\Z")
_TIMESTAMP_RE = re.compile(r"\d{2}:\d{2}:\d{2}[,.]\d{3}\s*-->")


class CensusError(Exception):
    """An input could not be read as transcript segments."""


@dataclass(frozen=True)
class ScopeResult:
    """Census outcome for one scope (one chunk, or a whole transcript)."""

    label: str
    segments: int
    loop_segments: int
    loop_phrases: int

    @property
    def loop_share_pct(self) -> float:
        if self.segments == 0:
            return 0.0
        return 100.0 * self.loop_segments / self.segments

    @property
    def recoverable_segments(self) -> int:
        return self.segments - self.loop_segments


def normalize_phrase(text: str) -> str:
    """Return the counting identity of one segment's text.

    Contract: Unicode casefold; whitespace runs collapse to
    single spaces; ends trimmed; punctuation retained. Pure
    function, no I/O, no state.
    """
    return " ".join(text.casefold().split())


def census_segments(texts: list[str], label: str, *, threshold: int) -> ScopeResult:
    """Apply the counting rule to one scope's segment texts.

    ``texts`` is already bounded by the caller's read path.
    Returns counts only; the texts themselves are never
    retained in the result.
    """
    if len(texts) > MAX_SEGMENTS:
        raise CensusError(f"{label}: {len(texts)} segments over MAX_SEGMENTS={MAX_SEGMENTS}")
    counts: Counter[str] = Counter()
    phrases: list[str] = []
    for text in texts:
        phrase = normalize_phrase(text)
        phrases.append(phrase)
        if phrase:
            counts[phrase] += 1
    loop_phrases = {phrase for phrase, n in counts.items() if n > threshold}
    loop_segments = sum(1 for phrase in phrases if phrase in loop_phrases)
    return ScopeResult(
        label=label,
        segments=len(texts),
        loop_segments=loop_segments,
        loop_phrases=len(loop_phrases),
    )


def _read_bounded(path: Path) -> str:
    """Read one input file as UTF-8 text under the size bound."""
    try:
        size_bytes = path.stat().st_size
    except OSError as exc:
        raise CensusError(f"{path}: cannot stat ({exc.strerror or exc})") from exc
    if size_bytes > MAX_FILE_BYTES:
        raise CensusError(f"{path}: {size_bytes} bytes over MAX_FILE_BYTES={MAX_FILE_BYTES}")
    try:
        return path.read_text(encoding="utf-8", errors="replace")
    except OSError as exc:
        raise CensusError(f"{path}: cannot read ({exc.strerror or exc})") from exc


def segments_from_srt(path: Path) -> list[str]:
    """Extract segment texts from an .srt file (timestamps discarded)."""
    raw = _read_bounded(path)
    segments: list[str] = []
    for block in re.split(r"\r?\n\s*\r?\n", raw.strip()):
        lines = [line.strip() for line in block.splitlines() if line.strip()]
        text_lines = [line for line in lines if not line.isdigit() and "-->" not in line]
        if not text_lines:
            continue
        if not any(_TIMESTAMP_RE.search(line) for line in lines):
            block_no = len(segments) + 1
            raise CensusError(f"{path}: srt block {block_no} has no timestamp line")
        segments.append(" ".join(text_lines))
    if not segments:
        raise CensusError(f"{path}: no segments found")
    return segments


def segments_from_txt(path: Path) -> list[str]:
    """Extract segment texts from whisper .txt output (one segment per line)."""
    raw = _read_bounded(path)
    segments = [line.strip() for line in raw.splitlines() if line.strip()]
    if not segments:
        raise CensusError(f"{path}: no segments found")
    return segments


def segments_from_json(path: Path) -> list[str]:
    """Extract segment texts from whisper.cpp .json output."""
    raw = _read_bounded(path)
    try:
        data = json.loads(raw)
    except json.JSONDecodeError as exc:
        raise CensusError(f"{path}: invalid JSON ({exc})") from exc
    entries = data.get("transcription") if isinstance(data, dict) else None
    if not isinstance(entries, list):
        raise CensusError(f"{path}: JSON has no 'transcription' segment list")
    segments: list[str] = []
    for entry in entries:
        if isinstance(entry, dict) and isinstance(entry.get("text"), str):
            segments.append(entry["text"].strip())
    if not segments:
        raise CensusError(f"{path}: no segments found")
    return segments


def segments_from_file(path: Path) -> list[str]:
    """Dispatch on suffix: .srt, .txt, or .json segment files only."""
    suffix = path.suffix.lower()
    if suffix == ".srt":
        return segments_from_srt(path)
    if suffix == ".txt":
        return segments_from_txt(path)
    if suffix == ".json":
        return segments_from_json(path)
    raise CensusError(f"{path}: unsupported suffix {suffix!r} (want .srt, .txt, or .json)")


def census_video_dir(video_dir: Path, *, threshold: int) -> list[ScopeResult]:
    """Census one lane video directory: each chunk, then the stitched whole.

    Expects ``transcript.srt`` and ``chunks/chunk<N>.srt``.
    Chunk scopes come first in chunk-number order; the overall
    scope (label ``overall``) is last and is counted from the
    stitched file, not by summing chunk results.
    """
    stitched = video_dir / "transcript.srt"
    if not stitched.is_file():
        raise CensusError(f"{video_dir}: no transcript.srt (not a lane video directory)")
    chunk_files: list[tuple[int, Path]] = []
    chunks_dir = video_dir / "chunks"
    if chunks_dir.is_dir():
        for child in chunks_dir.iterdir():
            match = _CHUNK_SRT_RE.match(child.name)
            if match and child.is_file():
                chunk_files.append((int(match.group(1)), child))
    results: list[ScopeResult] = []
    for number, chunk_path in sorted(chunk_files):
        texts = segments_from_file(chunk_path)
        results.append(census_segments(texts, f"chunk{number}", threshold=threshold))
    overall_texts = segments_from_file(stitched)
    results.append(census_segments(overall_texts, "overall", threshold=threshold))
    return results


def format_table(results: list[ScopeResult]) -> str:
    """Render the counts table (counts and shares only, never text)."""
    header = (
        f"{'scope':<10} {'segments':>9} {'loop_segs':>10} "
        f"{'loop_%':>7} {'recov_segs':>11} {'loop_phrases':>13}"
    )
    lines = [header]
    for result in results:
        lines.append(
            f"{result.label:<10} {result.segments:>9} {result.loop_segments:>10} "
            f"{result.loop_share_pct:>6.1f}% {result.recoverable_segments:>11} "
            f"{result.loop_phrases:>13}"
        )
    return "\n".join(lines)


def format_manifest(results: list[ScopeResult], *, threshold: int) -> str:
    """Render the MANIFEST.md lines that sit beside ``stitch_verify``.

    The overall line is emitted first (the headline a reader
    sees next to the stitch verify), then one line per chunk
    in chunk order. Percentages carry one decimal place.
    """
    overall = next((r for r in results if r.label == "overall"), None)
    if overall is None:
        raise CensusError("manifest output needs an 'overall' scope")
    recoverable_pct = 100.0 - overall.loop_share_pct
    lines = [
        f"- loop_census: rule={RULE_ID} threshold_repeats=>{threshold} "
        f"segments={overall.segments} loop_segments={overall.loop_segments} "
        f"loop_share={overall.loop_share_pct:.1f}% "
        f"recoverable_segments={overall.recoverable_segments} "
        f"recoverable_share={recoverable_pct:.1f}% loop_phrases={overall.loop_phrases}"
    ]
    for result in results:
        if result.label == "overall":
            continue
        lines.append(
            f"- loop_census_{result.label}: segments={result.segments} "
            f"loop_segments={result.loop_segments} loop_share={result.loop_share_pct:.1f}%"
        )
    return "\n".join(lines)


def parse_args(argv: list[str]) -> argparse.Namespace:
    """Parse the CLI contract (see module docstring)."""
    parser = argparse.ArgumentParser(
        description="Repetition/loop census for chunked-transcription transcripts. Counts only."
    )
    parser.add_argument("video_dir", nargs="?", type=Path, help="lane video directory to census")
    parser.add_argument(
        "--file",
        dest="files",
        action="append",
        type=Path,
        default=[],
        help="explicit .srt/.txt/.json segment file (repeatable; each is its own scope)",
    )
    parser.add_argument(
        "--threshold",
        type=int,
        default=LOOP_THRESHOLD,
        help="loop if repeated > this many times (default 8, the documented rule)",
    )
    parser.add_argument(
        "--manifest",
        action="store_true",
        help="emit MANIFEST.md lines instead of the table",
    )
    args = parser.parse_args(argv)
    if args.video_dir is None and not args.files:
        parser.error("give a video directory or at least one --file")
    if args.threshold < 0:
        parser.error("--threshold must be >= 0")
    return args


def main(argv: list[str] | None = None) -> int:
    """Entry point: census the requested scopes, print counts only."""
    args = parse_args(sys.argv[1:] if argv is None else argv)
    try:
        results: list[ScopeResult] = []
        if args.video_dir is not None:
            results.extend(census_video_dir(args.video_dir, threshold=args.threshold))
        file_texts: list[str] = []
        for path in args.files:
            texts = segments_from_file(path)
            file_texts.extend(texts)
            results.append(census_segments(texts, path.stem, threshold=args.threshold))
        if args.manifest:
            if file_texts and not any(r.label == "overall" for r in results):
                overall = census_segments(file_texts, "overall", threshold=args.threshold)
                results = [overall, *results]
            print(format_manifest(results, threshold=args.threshold))
        else:
            print(format_table(results))
    except CensusError as exc:
        print(f"loop_census: error: {exc}", file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
