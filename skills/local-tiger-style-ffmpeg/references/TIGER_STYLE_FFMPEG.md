# Tiger Style for FFmpeg

An independent adaptation of TigerBeetle's Tiger Style to
ffmpeg/ffprobe pipelines; not an official TigerBeetle standard.
Hierarchy: (1) correctness, invariants, resource bounds, authority
boundaries; (2) predictable resource use, measured costs; (3)
readability, review, testing, maintenance.

One ffmpeg line can silently re-encode, change colour range, drop a
stream, reinterpret timestamps, and report success while doing all
four. Treat every invocation as a small program with a contract; what
it did is what the output probe proves, not what the command appears
to do.

**MUST** = safety requirement; **SHOULD** = default, changeable with
documented reason. **Verified 2026-11-26** facts were checked by run
that date (hatch directly, primo via `~/workspace/bin/primo-ssh`);
unmarked claims are general documented behaviour; unchecked claims are
**UNVERIFIED** and carry no load.

## 1. The Tiger Style Contract

Record **input → validation → bounded computation → validated change →
commit → cleanup**: input `ffprobe` census + SHA-256; input checked
against the declared contract (codecs, rate class, streams,
dimensions); one named converter, one argv array, named bounds
(frames, tiles, passes, scratch, timeout); output probed against the
output contract and hashed; output lands at its deliverable path only
after validation; scratch deleted at task end (§16), keeping
deliverables, cited frames, measurement artefacts, run records.
Failure MUST leave state unchanged or quarantined, never
indistinguishable from success.

## 2. Toolchain and Machine Pairing

Behaviour is build behaviour; defaults shift between majors. Probe
the running machine — `ffmpeg -version | head -1` plus census of named
encoders/filters (`-hide_banner -encoders`, `-filters`) — record both.

- **Machines differ, verified 2026-11-26:** hatch `8.1.2` (Ubuntu,
  gcc 13); primo `n9.1`. Verified on one = hypothesis on the other;
  cross-machine byte identity is never claimed.
- **Encoders on BOTH, verified 2026-11-26:** `libx264`, `libx265`,
  `libvpx-vp9`, `libwebp`/`libwebp_anim`, `libaom-av1`, native `gif`,
  `png`, `libopus`, `libmp3lame`, native `aac`; `apng` in hatch census.
- **Filters on BOTH, verified 2026-11-26:** `fps`, `scale`, `tile`,
  `crop`, `transpose`, `thumbnail`, `palettegen`, `paletteuse`,
  `split`, `blackdetect`, `scdet`, `freezedetect`, `silencedetect`,
  `loudnorm`, `astats`.
- **Primo-only, verified 2026-11-26:** hwaccels `cuda`, `vaapi`,
  `vdpau`, `qsv`, `drm`, `opencl`, `vulkan`, `amf`; GPU filters e.g.
  `scale_vulkan`, `transpose_cuda`, `scale_cuda`. Hardware paths are
  primo converters, not portable: name the machine in the contract,
  keep a CPU reference as determinism baseline; GPU output is not
  promised to match CPU pixel-for-pixel.
- **No LSP/formatter/DAP for ffmpeg lines.** Pairing: `ffprobe`,
  contract + post-probe, `local-tiger-style-bash` wrappers
  (bash-language-server, shfmt, shellcheck zero, bats). Shellcheck
  pass ≠ ffmpeg validation.
- A converter names the ffmpeg version line it was verified against;
  on version change re-run its golden suite (§18) before trusting it.

## 3. Probing: ffprobe Before and After

No conversion against an unprobed input; no output believed without a
probe. Standard census:

```bash
ffprobe -v error -show_entries \
  stream=codec_type,codec_name,width,height,pix_fmt,r_frame_rate,avg_frame_rate,rotation \
  -show_entries stream_tags=rotate \
  -show_entries format=duration,size \
  -of default=noprint_wrappers=1 input.mp4
```

Pre-probe MUST establish: streams (missing audio is normal, but an
audio-assuming converter MUST reject, not emit silent video-only);
codec/`pix_fmt` touched; rate class (`avg_` vs `r_frame_rate`
divergence = VFR, §14); rotation tag/displaymatrix (state autorotate
display vs stored orientation); colour metadata (space/range/primaries/transfer,
absence recorded, §7); duration/frame expectations for bounds (§9).
Post-probe compares output field-by-field to contract. Exit 0 +
matching post-probe + SHA-256 = worked.

## 4. Named Converters

Every conversion is named and versioned — the unit of reuse, review,
golden testing. Bump the version when argv, normalization, or pinned
ffmpeg version changes.

| Converter | Job | Output of record |
| --- | --- | --- |
| `frames-grid@1` | Sampled frame extraction | PNG, fps divisor + cap named |
| `contact-sheet@1` | Tiled frame overview | PNG/JPEG sheet, tile geometry named |
| `audio-pull@1` | Audio for transcription/analysis | WAV `pcm_s16le` unless contract says otherwise |
| `gif-assembly@1` | Sprite strip / frames → GIF | Two-step palette GIF (§11) |
| `loop-measure@1` | Frame-diff loop analysis | CSV diff values + method note |
| `finish-encode@1` | Delivery encode | Explicit codec/CRF/preset, two-pass if size-bound |
| `remux@1` | Container change only | `-c copy` under §6 |
| `reframe@1` | Exact size/aspect (pad, crop, blurred fill), fps conform | §25 discipline; `scripts/reframe.sh` |
| `delivery-check@1` | File vs named delivery profile | PASS/WARN/FAIL rows, §24; `scripts/delivery-check.py` |

Converters are named wrappers — Tiger Style Bash functions/scripts
(argv array, contract comment, named bound constants) or script
converters (§22) — not shell history. Exploration may
be one-off; cited/shipped/built-on results MUST be reproduced by the
named converter and recorded.

## 5. Quality Is Explicit: No Silent Re-Encodes

Every re-encode carries explicit quality: `-crf`+`-preset`
(x264/x265), `-crf`/`-b:v` (VP9/AV1), `-quality` (WebP). Defaults
(x264 CRF 23, medium) are a library author's guess, not policy.
Lossless intent uses a lossless path and says so (PNG frames, `-crf 0`
/ lossless video modes, PCM audio); "visually lossless" is written
with its CRF. Lossy re-encode compounds: decode once to lossless
interchange, work there, encode once at the end; each extra lossy
generation is justified in the record. Two-pass is REQUIRED under a
size bound (platform/README weight); CRF-only is quality-bound. State
which bound governed.

## 6. Stream Copy Discipline

`-c copy` copies packets; it does not convert, retime reliably, or fix
anything. Claim it only when the pre-probe shows source streams
already satisfy the output contract and container, and the post-probe
confirms codec, dimensions, duration. Container change, timestamp
surgery, codec change are three operations — name one. Copy cuts land
on keyframes: verify actual in/out by probe/frame, never assume
requested timestamps. Copy preserves VFR timing others reinterpret;
a CFR contract requires re-encode or explicit re-timing.

## 7. Colour Space and Range

The classic silent corruption: limited BT.601 reinterpreted as full
BT.709, washing/crushing every frame while the command "works." The
output contract MUST state `pix_fmt`, colour space, and range
(`tv`/`pc`). On resolution/`pix_fmt`/container change, pin
interpretation where source is untagged or filters could reinterpret:
`scale` `in/out_color_matrix`, `in/out_range`, or
`-colorspace`/`-color_range`. `pix_fmt` change is lossy (`yuv420p`
from RGB/`yuv444p` discards chroma): name target and why (delivery
compatibility is valid; defaulting is not). Judging frames are PNG at
display resolution of record; JPEG sheets are overviews, never
judging evidence.

## 8. Determinism and Its Limits

D-1397 (frozen input + command → byte-identical double render)
applies where reproducibility is claimed. Deterministic: decoding,
fixed filtering, PNG, single-threaded pinned software encoding on a
pinned binary — hence PNG interchange. Breakers: threaded x264/x265
thread-count/scheduling variance (pin `-threads` or claim decoded
identity); container metadata; GPU vs CPU/driver variance (primo
NVIDIA; TOOLS.md); different majors. Handling: lossless intermediates,
claims scoped to (input hash, converter, machine, version), gate =
**decoded-pixel comparison**, file hash supporting — animation's twin
criterion: byte identity minus volatile metadata, measured GPU noise
floor.

## 9. Bounded Work

Inputs are unbounded ("short clip" = 4K60 for an hour). Name bounds:
frames = fps divisor AND cap (`fps=1/4` + `-frames:v 240`); sheets =
tile geometry + max tiles (`tile=6x4`, capped grid); scratch = one
named dir, accepted size; encode = named wrapper `timeout` (600 s
default, longer with reason); output size = two-pass if size-bound
(§5); audio pull = full track or named `-t`, stated. Measurement runs
on a downscaled proxy (extraction standard 320×180 luma; proxy scale
in the method record, §13); full resolution is for cited frames, not
statistics.

## 10. Extraction Patterns

- **Frame grids:** `-vf fps=<divisor>` PNG + cap, divisor from probed
  duration to land inside cap; both recorded. Cited frames
  re-extracted at judging resolution, never lifted from proxy grid.
- **Contact sheets:** `tile` over capped grid, geometry named;
  orientation only — claims cite frames, not sheet cells.
- **Audio pulls:** `-vn -c:a pcm_s16le` WAV (anime-nyan/extraction
  shape); no audio stream fails the contract loudly, no silent
  no-file success.
- **Cut lists:** scene detection at TWO thresholds; agreement, or the
  disagreement, stated (§13).
- **Single frame:** `-ss` before `-i` for grids; cited frames use the
  exact shape (§14) with timestamp verified against actual PTS.
  Keyframe-snapped timestamps are a known failure mode.

## 11. GIF and Animation Assembly

Naive `-i in.mp4 out.gif` is banned for deliverables. REQUIRED:
`palettegen` from actual frames, `paletteuse` named dithering
(`bayer`+`bayer_scale`, or justified `floyd_steinberg`); palette is
scratch unless GIF under study. Contract: fps (authored/stated rate),
dimensions, loop (`-loop 0` stated). Sprite strips enter as PNG;
verify GIF by decoding back (count, dimensions, per-frame vs strip);
timing from strip spec. Loops: report last-to-first diff, say
construction-closed vs envelope closure. Consider animated WebP where
accepted; record choice; GIF is README/GitHub default.

## 12. Audio: Silent Processing

**No audible testing unless the Owner presses play or authorizes
playback.** Generation, QC, measurement as files only: never `ffplay`
(banned in pipelines), `paplay`, or any audio device, any machine.
Claims are numeric: `loudnorm` analysis JSON recorded, `astats`,
`silencedetect` with named `noise=`/`d=`. Normalization deliverable =
two-pass `loudnorm` (measure, apply measured values); single-pass is
a different algorithm — record which ran. Transcription pulls follow
`audio-pull@1`; WAV is interchange of record. Channel layout/sample
rate are contract fields; downmix/resample stated in argv (`-ac`,
`-ar`), never hidden.

## 13. Measurement Honesty

Instrument is part of claim; numbers cite run artefacts. Scene:
filter (`scdet`/`select='gt(scene,T)'`), threshold, timestamp fps;
verdict lists two thresholds + agreement; post-hoc choice disclosed.
`blackdetect` `d=`/`pix_th=` stated (`0.10`≠`0.02`: letterbox/fades
between). Loop: diff on named crop/proxy, autocorrelation period +
peak; weak peak = weak claim, re-measure; keep CSV. Freeze/silence
thresholds stated. Trap: non-speech detection hallucinates;
single-threshold scans invent fade cuts, miss matched-lighting cuts.
Verdicts need two instruments/thresholds.

## 14. Timestamps, Frame Rate, and VFR

Contract states rate class. VFR MUST be normalized deliberately (`fps`
to stated CFR, or named `-vsync`) before frame-indexed claims; raw VFR
frame numbers are meaningless. Frame-indexed basis: decode-order count
from frame 0 at probed rate on the normalized stream. `-ss` before
`-i` = keyframe seek (fast, can land early); after `-i` = decode and
discard (slow, exact) — use and record the shape the accuracy claim
needs. Record `start_time` ≠ 0 (common in captured/streamed media);
timestamp claims are relative to a stated zero.

## 15. Failure Handling and Partial Outputs

Exit 0 is necessary, not sufficient: missing streams (mapping), zero
frames (filter mismatch), truncated tails all exit 0. Post-probe (§3)
is the success criterion. Write to a scratch name, validate, move into
place; failed runs leave nothing partial at the deliverable path.
Overwrite is deliberate — prompting hangs pipelines, unexamined
overwrite loses data. Converters write new files; replacing a
deliverable is explicit in the record, for script converters an
explicit `--overwrite` (§25); `-y` only for scratch targets or decided
replacements. Capture stderr bounded, keep the tail on failure;
`-v error`/`warning` stated — total silence hides stream-mapping
decisions.

## 16. Scratch Discipline

One named scratch dir per task (grids, proxies, WAVs, palettes,
two-pass logs, raw decodes), deleted at task end. A 55 MB+ raw decode
is an intermediate, not an artefact. Survives: deliverables, cited
judging-resolution frames, measurement CSVs, frozen scene specs, run
records. Kept intermediates are named in the record with why.

## 17. Tier A and Studied Media

Held-reference/studied media is processed in its own tree; inputs never
enter estate asset trees, outputs never ship; extraction output is
measurement with provenance and content labels stamped at birth. Same
converter discipline — Tier A is a handling rule, not licence for
sloppy pipelines; cited census numbers meet §13. Nothing here
authorizes executing studied software; ffmpeg reads media only.

## 18. Testing

Suites are **half validation, half adversarial**, on the pinned
machine + version, re-run on version change. Validation: known-clip
round-trips probed field-by-field, known-frame pixel equality,
determinism (hash, or decoded content per §8), GIF count/dimensions/
loop by decoding. Adversarial: VFR, rotation-tagged, missing-audio,
odd-dimension, corrupt/truncated, zero/single-frame, untagged-colour
inputs; wrong delivery shape FAILs `delivery-check@1` by name (and a
conforming file passes); changed input under a plan refused;
destination = input refused, hash untouched. Full cases:
`TESTING_AND_REVIEW.md`.

## 19. Review Checklist

The 16-item checklist (machine/input probes, contract, quality, copy
evidence, colour, bounds, measurement, determinism, silence, post-probe,
Tier A, §§22–26 script discipline) is in `TESTING_AND_REVIEW.md`; run it
before calling a converter or deliverable done.

## 20. Anti-Patterns

The 12-row table (pattern, why it fails, section that forbids it) is in
`TESTING_AND_REVIEW.md`.

## 21. Reference Converter

Worked `frames-grid@1` bash wrapper (contract header, bounds
constants, pre/post-probe, scratch-then-commit, result line):
`REFERENCE_CONVERTER.md`. Its omissions are contract statements: no
quality knobs (PNG lossless), no audio (outside contract), no colour
reinterpretation (PNG decode, display orientation).

## 22. The Machine-Readable Contract (SPEC)

§§22–26 adapt kajisho5/ffmpeg-skill (MIT; `UPSTREAM.md`); detail in
`SCRIPT_CONVERTERS.md`. Comments can't be consumed/tested/diffed, so
script converters print `--contract --json`, `input_schema` **derived
from their own parser** (argparse; bash option table). Hand-maintained
schema is a defect: silent drift, trusted by other tools. Only
parser-inexpressible facts are a hand table: `role`, `capabilities`
(always + conditional), `verification`, `mutates_input` (always
`false`), stability/version. Suite tests emitted = parser flag set.
Wrapper bash functions carry §21 header + §23 line; tool-consumed
converters graduate to scripts. Reference:
`scripts/delivery-check.py --contract --json`.

## 23. Verify-After-Edit: The Structured Result

Script runs return JSON (`--json`) or the §21 result line: `status`
(`passed`/`failed`; partial = `failed`, shortfall named, no third
label), `output`, `commands` (argv arrays actually run), `probe`
(post-probe summary), `output_identity` `{size, mtime_ns}` (later
stages check identity, not path), `checks`/`verified` (contract-named
verification steps + verdict; a skipped step = not verified), and on
failure `error: {kind, reason, message}` — stable `kind`
(`input`/`ffmpeg`/`output`/`missing_tool`/`timeout`/`verification`/
`interrupted`) and branchable `reason` (`output_exists`,
`plan_inputs_changed`, `probe_failed`, …). Self-decided warnings/
fallbacks are diagnostics, not buried stderr. The result document,
not exit 0, is the success claim.

## 24. Delivery Checks

Measurement = what a file is; delivery check = whether it ships.
`delivery-check@1`: named profile from one shared table (new targets
are rows, never converter flags). Rows: measured, expected,
`PASS`/`WARN`/`FAIL`, non-PASS naming fix + repairing converter;
`format` (codec, `pix_fmt`, colour, dimensions, fps, audio, loudness,
true peak) vs `judgement` (caller policy: WARN, FAIL if stated as
theirs). Fail-closed: unmeasurable required fact = FAIL, never
skipped. Untagged/wrong colour FAILs. File result with run record.
Profiles: `youtube`, `vertical-short`, `podcast-audio`.

## 25. Plan Before Encode, and Source Protection

Converters SHOULD support plan mode (`--plan FILE` / `--dry-run`):
full argv it would run, writes nothing — the review surface for long
or destructive jobs. Saved plans record input SHA-256s; executing
re-hashes and refuses any difference (`plan_inputs_changed`) — a plan
is a decision about those bytes. Destination resolving to a declared
input MUST be refused; replacing existing output needs explicit
`--overwrite`, never default `-y` (§15 enforced at argument time).
Suites hash inputs before/after to prove refusal held. Reference:
`scripts/reframe.sh` (plan, fingerprint refusal, destination
protection, post-probe before commit).

## 26. Capability Census: Three States

Declared capabilities (encoders, filters, bitstream filters, external
binaries) resolve against the running machine's build listings
(`-encoders`/`-decoders`/`-filters`/`-bsfs`) as exactly `available`,
`missing`, or `unknown`. Unknown (listing failed/unparseable) is never
available and never missing. Answer per converter (`usable: yes/no` +
missing list + fix), not globally — no `subtitles` is fine for
extraction, unusable for captions. Exit 0 = all required available;
1 = required proven missing; 2 = none proven missing, some unknown
("install X" vs "go and look"). Census proves the build carries a GPU
encoder, not that the driver accepts a job; that needs a real encode.

## Detail Files

Open with `muse.read`, from this `references/` directory:

- `TESTING_AND_REVIEW.md` — §18 full validation/adversarial cases, §19
  16-item checklist, §20 anti-pattern table. Open when writing a suite
  or reviewing a converter/command.
- `REFERENCE_CONVERTER.md` — §21 worked `frames-grid@1` wrapper. Open
  when writing a new bash converter.
- `SCRIPT_CONVERTERS.md` — §§22–26 in full (SPEC, result fields,
  delivery rows, plan/protection, census). Open when building or
  reviewing a script converter, profile, or census.
- `UPSTREAM.md` — kajisho5/ffmpeg-skill (MIT) attribution and adapted
  list. Open before citing/extending §§22–26.
- `scripts/delivery-check.py` — `delivery-check@1` reference (derived
  contract, profiles, structured result). Run to check a deliverable.
- `scripts/reframe.sh` — `reframe@1` reference (plan, fingerprint,
  destination protection). Run to fit exact size/aspect.
