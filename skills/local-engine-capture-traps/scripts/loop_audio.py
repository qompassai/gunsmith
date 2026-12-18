#!/usr/bin/env python3
# Adapted from htdt/godogen (MIT), HEAD 07eaa1d11e82dc15bfdee1fcda994ec09cb6d965.
# Fresh estate re-implementation; behaviour re-derived, code written for this skill.
# This version is WAV-in / WAV-out on the standard library only -- it never
# shells out, never touches the network, and never plays audio.
#
# MIT License
#
# Copyright 2026 Alex Ermolov
#
# Permission is hereby granted, free of charge, to any person obtaining a copy of
# this software and associated documentation files (the "Software"), to deal in
# the Software without restriction, including without limitation the rights to
# use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies
# of the Software, and to permit persons to whom the Software is furnished to do
# so, subject to the following conditions:
#
# The above copyright notice and this permission notice shall be included in all
# copies or substantial portions of the Software.
#
# THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
# IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
# FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
# AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
# LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
# OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
# SOFTWARE.
"""Cut a seamlessly looping WAV out of a longer WAV file.

The loop body is `length` seconds starting at `start`. The audio that
follows the body is equal-power crossfaded into the body's head, so when
the finished file wraps from its last sample back to its first, the join
is the crossfade the listener already heard -- no click, no gap, and no
embedded loop points are needed.

    loop_audio.py track.wav --bpm 120 --bars 8 -o loop.wav
    loop_audio.py track.wav --bpm 120 --bars 8 --start-bars 2 -o loop.wav
    loop_audio.py rain.wav  --start 1 --length 20 -o rain_loop.wav

Stdout is one JSON object: {"ok", "path", "start", "length", "xfade"}.
Files only: this tool reads and writes WAV files and plays nothing.
"""

import argparse
import json
import sys
import wave
from pathlib import Path

import numpy as np

_DTYPES = {1: np.uint8, 2: np.int16, 3: None, 4: np.int32}  # 3 = 24-bit, handled below
_CENTRES = {1: 128.0, 2: 0.0, 4: 0.0}
_SCALES = {1: 128.0, 2: 32768.0, 4: 2147483648.0}


def fail(message):
    print(json.dumps({"ok": False, "error": message}))
    sys.exit(1)


def read_wav(path):
    """Read a PCM WAV into (float32 array [frames, channels], params dict)."""
    with wave.open(str(path), "rb") as handle:
        params = {"channels": handle.getnchannels(), "sampwidth": handle.getsampwidth(),
                  "rate": handle.getframerate(), "nframes": handle.getnframes()}
        raw = handle.readframes(params["nframes"])
    width, channels = params["sampwidth"], params["channels"]
    if width == 3:  # 24-bit PCM: widen to int32 by hand
        triplets = np.frombuffer(raw, dtype=np.uint8).reshape(-1, 3).astype(np.int32)
        ints = (triplets[:, 0] | (triplets[:, 1] << 8) | (triplets[:, 2] << 16))
        ints = np.where(ints >= 1 << 23, ints - (1 << 24), ints)
        audio = ints.astype(np.float32) / float(1 << 23)
    else:
        dtype = _DTYPES[width]
        ints = np.frombuffer(raw, dtype=dtype)
        audio = (ints.astype(np.float32) - _CENTRES[width]) / _SCALES[width]
    return audio.reshape(-1, channels), params


def write_wav(path, audio, params):
    """Write a float32 [frames, channels] array back out as PCM WAV."""
    width, channels = params["sampwidth"], params["channels"]
    clipped = np.clip(audio, -1.0, 1.0)
    if width == 3:
        ints = (clipped * float(1 << 23)).astype(np.int32)
        ints = np.where(ints < 0, ints + (1 << 24), ints)
        packed = np.empty((ints.size, 3), dtype=np.uint8)
        flat = ints.ravel()
        packed[:, 0] = flat & 0xFF
        packed[:, 1] = (flat >> 8) & 0xFF
        packed[:, 2] = (flat >> 16) & 0xFF
        raw = packed.tobytes()
    elif width == 1:
        raw = (clipped * _SCALES[1] + _CENTRES[1]).astype(np.uint8).tobytes()
    else:
        dtype = _DTYPES[width]
        raw = (clipped * _SCALES[width]).astype(dtype).tobytes()
    with wave.open(str(path), "wb") as handle:
        handle.setnchannels(channels)
        handle.setsampwidth(width)
        handle.setframerate(params["rate"])
        handle.writeframes(raw)


def make_loop(audio, rate, start, length, xfade):
    """Return the crossfaded loop body, or raise ValueError if it cannot fit."""
    s, n, x = int(start * rate), int(length * rate), int(xfade * rate)
    if s < 0 or n <= 0 or x < 0 or x > n:
        raise ValueError(f"bad start/length/xfade in samples: start={s} length={n} xfade={x}")
    if s + n + x > len(audio):
        raise ValueError(
            f"need {start + length + xfade:.2f} s of audio from the start of the file, "
            f"input is {len(audio) / rate:.2f} s -- shorten --length/--bars or move --start earlier")
    loop = audio[s:s + n].copy()
    if x:
        t = np.linspace(0.0, 1.0, x, dtype=np.float32)[:, None]
        loop[:x] = audio[s:s + x] * np.sqrt(t) + audio[s + n:s + n + x] * np.sqrt(1.0 - t)
    return loop


def resolve_timing(args):
    """Resolve (start, length) in seconds from the seconds/bars argument mix."""
    bar = args.beats_per_bar * 60.0 / args.bpm if args.bpm else None
    length = args.bars * bar if (bar and args.bars) else args.length
    start = args.start_bars * bar if (bar and args.start_bars is not None) else args.start
    return start, length


def main(argv=None):
    parser = argparse.ArgumentParser(
        description="Cut a seamless loop out of a WAV file (files only, nothing played)")
    parser.add_argument("input", help="Input .wav")
    parser.add_argument("-o", "--output", required=True, help="Output .wav")
    parser.add_argument("--start", type=float, default=0.0, help="Loop start, seconds (default 0)")
    parser.add_argument("--length", type=float, help="Loop length, seconds")
    parser.add_argument("--bpm", type=float, help="Tempo; with --bars sets the length (4/4 default)")
    parser.add_argument("--bars", type=int, help="Loop length in bars (needs --bpm)")
    parser.add_argument("--start-bars", type=int,
                        help="Loop start in bars (needs --bpm); overrides --start")
    parser.add_argument("--beats-per-bar", type=int, default=4)
    parser.add_argument("--xfade", type=float, default=0.5, help="Crossfade seconds (default 0.5)")
    args = parser.parse_args(argv)

    if Path(args.output).suffix.lower() != ".wav":
        fail("this estate version writes .wav only (standard-library route)")
    start, length = resolve_timing(args)
    if not length or length <= 0:
        fail("give --length, or --bpm with --bars")

    try:
        audio, params = read_wav(args.input)
    except (OSError, wave.Error, EOFError) as exc:
        fail(f"cannot read {args.input}: {exc}")
    try:
        loop = make_loop(audio, params["rate"], start, length, args.xfade)
    except ValueError as exc:
        fail(str(exc))
    write_wav(args.output, loop, params)
    print(json.dumps({"ok": True, "path": args.output, "start": round(start, 3),
                      "length": round(length, 3), "xfade": args.xfade}))
    return 0


if __name__ == "__main__":
    sys.exit(main())
