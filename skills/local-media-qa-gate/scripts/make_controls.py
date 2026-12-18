#!/usr/bin/env python3
"""make_controls.py — synthesise the media-QA gate's positive controls.

Builds one clean control and a set of one-defect files with ffmpeg +
stdlib WAV synthesis, in the spirit of upstream rendercheck's demo:
a gate you cannot watch firing is a gate you do not have.

  python3 make_controls.py OUTDIR

Every planted defect is known by construction (durations, gains and
offsets are chosen here, not measured after the fact). Audio is
synthesised sample-exactly in Python; nothing is played aloud — all
output is files. See references/CHECKS.md for the validation table
these controls feed.
"""

import json
import math
import os
import re
import subprocess
import sys
import wave
from array import array

SR = 48000


def sh(cmd, timeout=900):
    try:
        p = subprocess.run(cmd, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                           stderr=subprocess.PIPE, timeout=timeout)
    except subprocess.TimeoutExpired:
        raise SystemExit("command timed out after %ds: %s" % (
            timeout, " ".join(cmd)))
    if p.returncode != 0:
        raise SystemExit("command failed: %s\n%s" % (
            " ".join(cmd), p.stderr.decode("utf-8", "replace")[-2000:]))
    return p


def measure_lufs(path):
    p = subprocess.run(["ffmpeg", "-nostats", "-i", path, "-map", "0:a:0",
                        "-af", "ebur128=peak=true", "-f", "null", "-"],
                       stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL,
                       stderr=subprocess.PIPE)
    err = p.stderr.decode("utf-8", "replace")
    idx = err.rfind("Summary:")
    m = re.search(r"I:\s+(-?[\d.]+)\s+LUFS", err[idx:] if idx >= 0 else "")
    return float(m.group(1)) if m else None


# --- sample-exact audio synthesis ------------------------------------------

def tone(freq, gain):
    return lambda t: gain * math.sin(2 * math.pi * freq * t)


def silence():
    return lambda t: 0.0


def mix(*fns):
    return lambda t: sum(f(t) for f in fns)


def pulsed(base_fn, period, on_s, gain=1.0):
    def f(t):
        return base_fn(t) * gain if (t % period) < on_s else 0.0
    return f


def bursts(base_fn, windows):
    def f(t):
        for a, b in windows:
            if a <= t < b:
                return base_fn(t)
        return 0.0
    return f


def render(path, segments, channels=1, sr=SR, clamp=True, fade_out=0.0):
    """segments: [(duration_s, fn(t_global)->float)]. Writes a WAV."""
    total = sum(d for d, _ in segments)
    n = int(total * sr)
    buf = array("h")
    t0 = 0.0
    seg_idx = 0
    seg_end = segments[0][0]
    for i in range(n):
        t = i / sr
        while seg_idx < len(segments) - 1 and t >= t0 + seg_end:
            t0 += seg_end
            seg_idx += 1
            seg_end = segments[seg_idx][0]
        v = segments[seg_idx][1](t)
        if fade_out and t > total - fade_out:
            v *= (total - t) / fade_out
        if clamp:
            v = max(-1.0, min(1.0, v))
        s = int(round(v * 32767))
        for _ in range(channels):
            buf.append(s)
    with wave.open(path, "wb") as w:
        w.setnchannels(channels)
        w.setsampwidth(2)
        w.setframerate(sr)
        w.writeframes(buf.tobytes())
    return path


def calibrate(path, segments, target=-16.0, channels=1, iters=4, **kw):
    """Render, measure integrated LUFS, rescale all gains, repeat.
    segments carry a mutable gain via closure scaling: we simply scale
    the rendered file with ffmpeg volume on later iterations."""
    render(path, segments, channels=channels, **kw)
    for _ in range(iters):
        lufs = measure_lufs(path)
        if lufs is None or abs(lufs - target) <= 0.3:
            break
        factor = 10 ** ((target - lufs) / 20.0)
        tmp = path + ".tmp.wav"
        sh(["ffmpeg", "-y", "-v", "error", "-i", path,
            "-af", "volume=%.4f" % factor, tmp])
        os.replace(tmp, path)
    return path


def mux(video_cmd_inputs, audio_wav, out, extra=None):
    cmd = ["ffmpeg", "-y", "-v", "error"] + video_cmd_inputs + \
          ["-i", audio_wav, "-c:v", "libx264", "-preset", "ultrafast",
           "-crf", "18", "-c:a", "aac", "-b:a", "192k"]
    if extra:
        cmd += extra
    cmd.append(out)
    sh(cmd)
    return out


def lavfi(src):
    return ["-f", "lavfi", "-i", src]


def words_text(n, intro):
    words = intro.split()
    filler = ("the narration continues in a steady measured voice while "
              "the pictures change and the story moves forward").split()
    i = 0
    while len(words) < n:
        words.append(filler[i % len(filler)])
        i += 1
    return " ".join(words[:n])


def vtt(cues):
    def ts(s):
        return "00:%02d:%06.3f" % (int(s // 60), s % 60)
    out = ["WEBVTT", ""]
    for a, b, text in cues:
        out.append("%s --> %s" % (ts(a), ts(b)))
        out.append(text)
        out.append("")
    return "\n".join(out)


BURST_WINDOWS = [(2.0, 2.9), (8.0, 8.9), (14.0, 14.9),
                 (20.0, 20.9), (26.0, 26.9), (32.0, 32.9)]
LIP_WINDOWS = [(1.5, 2.0), (4.5, 5.0), (7.5, 8.0), (10.5, 11.0), (13.5, 14.0)]


def main():
    outdir = sys.argv[1] if len(sys.argv) > 1 else "media-qa-controls"
    os.makedirs(outdir, exist_ok=True)
    P = lambda n: os.path.join(outdir, n)
    manifest = []

    bed = tone(220, 0.012)          # -38 dBFS peak continuous bed
    burst_tone = tone(880, 0.30)
    clean_fn = mix(bed, pulsed(burst_tone, 1.2, 0.8))

    # -- the clean control -------------------------------------------------
    calibrate(P("clean-audio.wav"), [(12.0, clean_fn)], channels=2,
              fade_out=0.5)
    mux(lavfi("testsrc2=size=1280x720:rate=30:duration=12"),
        P("clean-audio.wav"), P("clean.mp4"))
    manifest.append({"file": "clean.mp4", "expect": "PASS all applicable"})
    cues = [(k * 1.2, k * 1.2 + 0.8,
             "I'm Alex speaking" if k == 0 else "words flow on")
            for k in range(10)]
    with open(P("narration.vtt"), "w") as f:
        f.write(vtt(cues))
    manifest.append({"file": "narration.vtt",
                     "expect": "30 words, cues on the clean file's bursts"})

    # -- dead air: 6 s of true silence mid-file -----------------------------
    da_fn1 = mix(bed, pulsed(burst_tone, 1.2, 0.8))
    calibrate(P("dead-air-audio.wav"),
              [(5.0, da_fn1), (6.0, silence()), (5.0, da_fn1)], fade_out=0.5)
    mux(lavfi("testsrc2=size=1280x720:rate=30:duration=16"),
        P("dead-air-audio.wav"), P("defect-dead-air.mp4"))
    manifest.append({"file": "defect-dead-air.mp4",
                     "expect": "dead_air FAIL (6.0s silence)"})

    # -- black run: 3 s of noisy black (noise defeats freezedetect) ---------
    calibrate(P("black-audio.wav"), [(12.0, clean_fn)], fade_out=0.5)
    sh(["ffmpeg", "-y", "-v", "error",
        "-f", "lavfi", "-i", "testsrc2=size=1280x720:rate=30:duration=4",
        "-f", "lavfi", "-i", "color=black:size=1280x720:rate=30:duration=3",
        "-f", "lavfi", "-i", "testsrc2=size=1280x720:rate=30:duration=5",
        "-i", P("black-audio.wav"),
        "-filter_complex",
        "[0:v]format=yuv420p[a];[1:v]noise=alls=6:allf=t,format=yuv420p[b];"
        "[2:v]format=yuv420p[c];[a][b][c]concat=n=3:v=1:a=0[v]",
        "-map", "[v]", "-map", "3:a", "-c:v", "libx264", "-preset",
        "ultrafast", "-crf", "18", "-c:a", "aac", "-b:a", "192k",
        P("defect-black.mp4")])
    manifest.append({"file": "defect-black.mp4",
                     "expect": "black_frames FAIL (3.0s black)"})

    # -- frozen run: one frame held 4 s --------------------------------------
    sh(["ffmpeg", "-y", "-v", "error", "-f", "lavfi", "-i",
        "testsrc2=size=1280x720:rate=30:duration=1",
        "-frames:v", "1", P("held-frame.png")])
    calibrate(P("frozen-audio.wav"), [(12.0, clean_fn)], fade_out=0.5)
    sh(["ffmpeg", "-y", "-v", "error",
        "-f", "lavfi", "-i", "testsrc2=size=1280x720:rate=30:duration=4",
        "-loop", "1", "-t", "4", "-i", P("held-frame.png"),
        "-f", "lavfi", "-i", "testsrc2=size=1280x720:rate=30:duration=4",
        "-i", P("frozen-audio.wav"),
        "-filter_complex",
        "[0:v]format=yuv420p[a];[1:v]scale=1280:720,fps=30,format=yuv420p[b];"
        "[2:v]format=yuv420p[c];[a][b][c]concat=n=3:v=1:a=0[v]",
        "-map", "[v]", "-map", "3:a", "-c:v", "libx264", "-preset",
        "ultrafast", "-crf", "18", "-c:a", "aac", "-b:a", "192k",
        P("defect-frozen.mp4")])
    manifest.append({"file": "defect-frozen.mp4",
                     "expect": "frozen FAIL (4.0s freeze)"})

    # -- loudness off-preset: the clean track 18 dB down ---------------------
    sh(["ffmpeg", "-y", "-v", "error", "-i", P("clean-audio.wav"),
        "-af", "volume=0.126", P("quiet-audio.wav")])
    mux(lavfi("testsrc2=size=1280x720:rate=30:duration=12"),
        P("quiet-audio.wav"), P("defect-quiet.mp4"))
    manifest.append({"file": "defect-quiet.mp4",
                     "expect": "loudness FAIL (~-34 LUFS vs -16 target)"})

    # -- narration base for captions / pace / speaker ------------------------
    narr_fn = mix(tone(220, 0.0063), bursts(tone(700, 0.25), BURST_WINDOWS))
    render(P("narration-audio.wav"), [(36.0, narr_fn)])
    mux(lavfi("testsrc2=size=640x360:rate=30:duration=36"),
        P("narration-audio.wav"), P("narration36.mp4"))
    manifest.append({"file": "narration36.mp4",
                     "expect": "base for the script checks"})
    with open(P("captions-clean.vtt"), "w") as f:
        f.write(vtt([(a - 0.1, b + 0.1, "speech happens here")
                     for a, b in BURST_WINDOWS]))
    with open(P("captions-late.vtt"), "w") as f:
        f.write(vtt([(a + 3.0, b + 3.0, "speech happens here")
                     for a, b in BURST_WINDOWS]))
    with open(P("narration.txt"), "w") as f:
        f.write(words_text(96, "I'm Alex and this is the narration"))
    with open(P("fast.txt"), "w") as f:
        f.write(words_text(300, "I'm Alex and this is the narration"))
    with open(P("wrongname.txt"), "w") as f:
        f.write(words_text(96, "I'm Jordan and this is the narration"))
    manifest.append({"file": "captions-late.vtt",
                     "expect": "captions FAIL (offset +3.0s)"})
    manifest.append({"file": "fast.txt",
                     "expect": "pace FAIL (300 words / 36s = 500 WPM)"})
    manifest.append({"file": "wrongname.txt",
                     "expect": "speaker FAIL (Jordan, Alex assigned)"})

    # -- clipping: hard-clamped bursts ---------------------------------------
    clip_fn = mix(tone(220, 0.0063),
                  pulsed(tone(440, 1.5), 1.0, 0.05))
    render(P("defect-clipping.wav"), [(8.0, clip_fn)], fade_out=0.3)
    manifest.append({"file": "defect-clipping.wav",
                     "expect": "clipping FAIL (samples at 0 dBFS)"})

    # -- true peak: fs/4 sine at 45 deg phase — samples peak at 0.707*G,
    #    the reconstructed waveform peaks at G ------------------------------
    tp_fn = mix(tone(220, 0.0063),
                bursts(lambda t: 1.30 * math.sin(2 * math.pi * 12000 * t
                                                 + math.pi / 4),
                       [(2.0, 2.06), (4.0, 4.06), (6.0, 6.06),
                        (8.0, 8.06), (10.0, 10.06)]))
    render(P("defect-truepeak.wav"), [(12.0, tp_fn)], clamp=False)
    manifest.append({"file": "defect-truepeak.wav",
                     "expect": "true_peak FAIL (~+2.3 dBTP, no clipped "
                             "samples)"})

    # -- silent track ---------------------------------------------------------
    render(P("silence-audio.wav"), [(8.0, silence())])
    mux(lavfi("testsrc2=size=640x360:rate=30:duration=8"),
        P("silence-audio.wav"), P("defect-silent.mp4"))
    manifest.append({"file": "defect-silent.mp4",
                     "expect": "has_sound FAIL (zero track)"})

    # -- truncation: pattern cut mid-burst at EOF ------------------------------
    render(P("defect-truncated.wav"),
           [(5.6, pulsed(tone(880, 0.30), 1.0, 0.7))])
    manifest.append({"file": "defect-truncated.wav",
                     "expect": "truncation FAIL (ends mid-burst)"})

    # -- streams misaligned: 12 s picture, 8 s sound ----------------------------
    calibrate(P("short-audio.wav"), [(8.0, clean_fn)], fade_out=0.5)
    mux(lavfi("testsrc2=size=640x360:rate=30:duration=12"),
        P("short-audio.wav"), P("defect-misaligned.mp4"))
    manifest.append({"file": "defect-misaligned.mp4",
                     "expect": "streams_aligned FAIL (12s vs 8s)"})

    # -- duration / format / audio-format defects (caught via expectations) ----
    render(P("tone-10s.wav"), [(10.0, tone(440, 0.2))])
    mux(lavfi("testsrc2=size=640x360:rate=30:duration=10"),
        P("tone-10s.wav"), P("defect-short.mp4"))
    manifest.append({"file": "defect-short.mp4",
                     "expect": "duration FAIL with --expect-duration 24"})
    mux(lavfi("testsrc2=size=640x360:rate=30:duration=6"),
        P("tone-10s.wav"), P("defect-format.mp4"))
    render(P("defect-audioformat.wav"), [(6.0, tone(440, 0.2))], sr=22050)
    manifest.append({"file": "defect-audioformat.wav",
                     "expect": "audio_format FAIL with --expect-channels 2 "
                             "--expect-rate 48000 (file is mono 22050 Hz)"})

    # -- loudness range: a 30 s crescendo. (Alternating loud/quiet blocks
    #    do NOT work as this control: the EBU LRA relative gate excludes
    #    short-term values below integrated-20 LU, so quiet blocks drop
    #    out of the statistic entirely — measured 8.7 LU on a two-level
    #    file whose levels sit 30 LU apart. A continuous ramp keeps its
    #    whole span inside the gate.) --------------------------------------
    def crescendo(t):
        return (0.018 * (31.1 ** (t / 30.0))) * math.sin(2 * math.pi * 330 * t)
    render(P("defect-lra.wav"), [(30.0, crescendo)])
    manifest.append({"file": "defect-lra.wav",
                     "expect": "loudness_range FAIL (crescendo, LRA ~24 LU)"})

    # -- lip sync: flashing box vs tone bursts, aligned and +0.8 s -------------
    enable = "gt(%s,0)" % "+".join("between(t,%.1f,%.1f)" % w
                                    for w in LIP_WINDOWS)
    lip_video = ("color=black:size=320x180:rate=30:duration=16,"
                 "drawbox=x=100:y=60:w=120:h=60:color=white:t=fill:"
                 "enable='%s',format=yuv420p" % enable)
    # Encode the lip video once, video-only, with a bounded thread count
    # (an unbounded x264 thread pool wedged on this exact encode during
    # the adaptation lane), then stream-copy it into both muxes.
    sh(["ffmpeg", "-y", "-v", "error", "-f", "lavfi", "-i", lip_video,
        "-c:v", "libx264", "-preset", "ultrafast", "-crf", "18",
        "-threads", "2", "-an", P("lip-video.mp4")])
    lip_fn = bursts(tone(660, 0.30), LIP_WINDOWS)
    render(P("lip-audio.wav"), [(16.0, lip_fn)])
    sh(["ffmpeg", "-y", "-v", "error", "-i", P("lip-video.mp4"),
        "-i", P("lip-audio.wav"), "-c:v", "copy", "-c:a", "aac",
        "-b:a", "192k", P("lipsync-clean.mp4")])
    # The late track is the same burst pattern rebuilt 1.0 s later.
    # NOTE (2026-11-27, primo): the time-shifted burst tracks (+0.8 s
    # and +1.0 s alike) make primo's ffmpeg n9.1 native AAC encoder
    # spin forever (100% CPU, futex wait, header-only output), while
    # the unshifted track encodes fine and decoding any of them is
    # fine — isolated by probe, mechanism unknown. So this one control
    # carries MP3 audio; the gate decodes any codec, and the planted
    # defect (audio 1.0 s late) is unaffected. Evidence: RECORD.md of
    # the adaptation lane (~/workspace/rendercheck-adapt-20261127/).
    late_fn = bursts(tone(660, 0.30),
                     [(a + 1.0, b + 1.0) for a, b in LIP_WINDOWS])
    render(P("lip-audio-late.wav"), [(16.0, late_fn)])
    sh(["ffmpeg", "-y", "-v", "error", "-i", P("lip-video.mp4"),
        "-i", P("lip-audio-late.wav"), "-c:v", "copy", "-c:a",
        "libmp3lame", "-b:a", "192k", P("defect-lipsync.mp4")])
    manifest.append({"file": "defect-lipsync.mp4",
                     "expect": "lip_sync FAIL (audio +1.0s late)"})
    manifest.append({"file": "lipsync-clean.mp4",
                     "expect": "lip_sync PASS (aligned)"})

    # -- stills ------------------------------------------------------------------
    sh(["ffmpeg", "-y", "-v", "error", "-f", "lavfi", "-i",
        "color=gray:size=640x360:duration=1", "-frames:v", "1", P("blank.png")])
    sh(["ffmpeg", "-y", "-v", "error", "-f", "lavfi", "-i",
        "gradients=size=640x360", "-frames:v", "1", P("gradient.png")],
       timeout=120)
    manifest.append({"file": "blank.png",
                     "expect": "not_blank FAIL (flat canvas)"})
    manifest.append({"file": "gradient.png",
                     "expect": "not_blank PASS"})

    # -- corrupt file: fail-closed probe control ---------------------------------
    with open(P("corrupt.mp4"), "w") as f:
        f.write("this is not an mp4 file, it is a text file with delusions\n")
    manifest.append({"file": "corrupt.mp4",
                     "expect": "probe FAIL, exit 1 (fail-closed)"})

    with open(P("manifest.json"), "w") as f:
        json.dump(manifest, f, indent=2)
    print("controls written to %s (%d entries)" % (outdir, len(manifest)))


if __name__ == "__main__":
    main()
