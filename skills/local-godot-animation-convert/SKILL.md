---
name: local-godot-animation-convert
description: >-
  Convert a Godot title's animation data into frozen
  torogao-motion-clip/2 documents: two-route animation census
  (structural parser vs text counts, reconciled to zero),
  conversion under law v2.2 (three
  rate tiers, channel law, rig law, freeze through
  torogao-format's own motion-clip-check), an independent
  key-level verifier that shares no code with the converter,
  and a per-class measured loss report. Carries the
  fleet-shared Godot Math::ease reference (the true piecewise
  curve; the naive u^p law is struck). Proven on Modification
  App 0.12.3 (443 clips frozen, verifier PASS, governed runs
  byte-identical).
  Use when a Godot title's animation layer must be extracted
  and adapted into the estate, when a conversion must be
  re-run or audited, or when an eased segment, a bezier track,
  or a negative key time needs its conversion rule. Trigger
  keywords: godot animation convert, motion-clip, AnimationPlayer,
  SpriteFrames, bezier track, Math::ease, transition exponent,
  frame_zero_source_time, TG-CLIP, loss report.
metadata:
  origin_lane: modapp-codify-anim-20261217
  content_label: sfw
---

# Godot animation conversion — census, convert, verify, report the loss

## Tools (in `tools/`, runnable as landed)

Copied byte-identical from the proving lane's seat; SHA-256
of record per file (verify before trusting a copy):

| tool | sha256 (first 8) | role |
|---|---|---|
| `godot_text.py` | `0fd4a515` | Godot text-format parser library (stdlib only) |
| `anim_census.py` | `7ee3e87d` | route-A census: `anim_census.py <pck_root> <out.json>` |
| `script_census.py` | `6ff21326` | script leg: `script_census.py <scripts_root> <out.json>` |
| `convert.py` | `363af7f1` | the converter: `convert.py <pck_root> <out_root> <motion-clip-check> [work_root]`; sentinel mode `convert.py --sentinel <a> <b>` |
| `verify_conversion.py` | `ca9522ee` | the independent verifier: `verify_conversion.py <pck_root> <out_root>` |

The converter shells out to torogao-format's
`motion-clip-check` for validation and freezing — build that
binary from the torogao mirror (a seat copy, never in the
mirror) before converting. Python is stdlib-only throughout.

## The gates (stated, in order)

1. **Two-route census, reconciled.** Route A is the
   structural parser (`anim_census.py` over every
   `.tscn`/`.tres`/`.res`); route B is independent text
   counts (rg over the same tree) plus any banked scene
   census. Every class — Animation resources, libraries,
   SpriteFrames, AnimationNode structures, players, trees,
   skeletons/bones, track classes — must reconcile to zero
   unexplained difference before any number is quoted. A
   parse failure is named per file with its error, never
   skipped (a binary resource with no animation content by
   class is named as such, not silently dropped). The script
   leg (`script_census.py` over the decompiled scripts)
   counts tween/play call sites, labelled heuristic where it
   is heuristic.
2. **Sentinel pair before the full run.** A synthetic scene
   engineered to convert (including a float32-noise key case
   and a negative-time case) and a twin engineered to refuse
   (an off-grid clip length no rate tier represents). The
   run is invalid if the bad case converts or the good cases
   refuse. Under law v2.2 the proving sentinel is 25/25.
3. **Freeze through the format's own pipeline.** Working
   documents are frozen by `motion-clip-check --freeze`
   (compiler stamp = the converting lane; band `tier2-1e-6`)
   and validated by the same tool. No hand-rolled freeze.
4. **Independent verifier.** `verify_conversion.py`
   re-parses the sources and re-derives every converted
   channel's identity, key frames, values, and tangents with
   none of the converter's channel code. PASS requires 0
   problems, and the verifier's totals must reconcile with
   the converter's (sprite channels/keys account for the
   difference exactly).
5. **Determinism.** The full conversion runs twice from
   clean roots; the two output trees (clips, rigs, sidecars,
   index, reports) must be byte-identical under a recursive
   diff. Error strings recorded into reports are normalised
   first — a run-root path leaking into a refusal reason is
   a determinism defect, not a cosmetic one.

## Conversion law v2.2 (torogao-motion-clip/2)

Output root: `clips/`, `rigs/`, `sidecars/`, `census.json`,
`index.json`, `conversion-report.json`, `LOSS-REPORT.md`.

**Rate law (three tiers, tried in order per clip).** Tier 1:
the closed set {60, 120, 240, 1000, 3600, 10000, 60000} fps,
key times snapped to integer frames with snap error ≤ 1e-4
frames on the printed literals. Tier 2: decimal grids
{10^6, 10^7} at the same tolerance (baked exporter grids).
Tier 3: rate 2^40 with key times taken as their stored
float32 values (exact on that grid for every float32 time
down to 2^-17 s; the float64 clip length keeps the 1e-4-frame
tolerance). The tier is recorded per clip. A clip failing all
three tiers is refused by name (time-grid refusal). No tier
rounds beyond its stated bound — silent rounding is
prohibited. SpriteFrames clips use exact rational cell
boundaries at the smallest closed-set rate making every
boundary integral, else the exact lcm rate if ≤ 60000, else
refusal.

**Channel law (value tracks).** position (Vector2) → joint
translation [x, y, 0]; rotation (scalar radians) → joint
rotation as the exact Z quaternion, cubic tangents via the
quaternion derivative; scale (Vector2) → joint scale
[sx, sy, 1]. Any other scalar track → a parameter channel
named by the full property string (component forms included:
`position:y`, `modulate:a`, `material:shader_parameter/*`);
bools ride as 0.0/1.0 (type loss, named). Color → four
parameter channels (:r/:g/:b/:a). Vector2 on other properties
→ two channels (:x/:y); Rect2 → four. String/StringName and
texture ext-references → part_set channels (step only;
texture values are the resolved res:// paths).
PackedVector2Array / PackedColorArray / dict values →
sidecar (composite class), never decomposed silently.
Disabled tracks are not converted; they are preserved in the
clip's sidecar as disabled-track data. Method tracks and
animation tracks → per-clip sidecar event lists at the clip's
rate (frame, kind, target, payload); if the parent clip is
refused, its events ride at rate 1000, labelled as
preservation.

**Interpolation law.** update=discrete → step regardless of
the interp field; nearest → step; linear → linear; cubic →
cubic with finite-difference (Catmull-Rom) tangents per
component, converted to per-frame derivatives, edge keys
one-sided. Bezier tracks → cubic with tangents from the
stored handles (a vertical handle, dx = 0, falls back to the
secant slope and the key is named in the loss report). Loop:
linear → full range; none → null; ping-pong → null + named
loss (unrepresentable). Range: start 0; end = round(length ×
rate), extended to the last key frame if a key lies beyond
the length (counted and named).

**Eased segments (start-key transition != 1).** The curve is
Godot's `Math::ease` — see
[`references/EASE.md`](references/EASE.md) and
`references/godot_ease.py`; the u^p statement is struck for
p < 1, p = 0, and p < 0. Modes: p = 0 → step; p = −1 →
linear; otherwise cubic with endpoint tangents from the true
endpoint derivatives (for −1 < p < 0, the infinite
derivatives are approximated by the midpoint slope −p at
both ends, named per segment). Every eased segment's max
interior deviation from the true ease curve is measured (33
samples; value space, theta space on rotation channels) and
recorded. On cubic-interpolated tracks the transition is a
named UNMEASURED loss class (Catmull-Rom tangents kept).

**Zero rotation tangents (format-forced loss).** A cubic
rotation segment whose required endpoint tangent is exactly
the zero vector is downgraded to linear, with the interior
deviation vs the segment's true source curve measured per
segment (sidecar `downgraded_segments`, keyed by
segment_start_frame; aggregated in the loss report with
median / p95 / max). Key values are never touched.
Subdivision does NOT cure this — Hermite subdivision
preserves endpoint tangents, so the zero field survives the
split (proven, RECORD-C addendum 4). The format-level
question is DECIDED: the evaluator treats tangents as
derivatives (a missing tangent reads as zeros; only values
are renormalised), so the validator's zero-quaternion
refusal now binds key values only — amendment of record in
torogao-format's FORMATS.md (2026-12-17), landed on branch
`pax/modapp-codify-anim-20261217` with planted controls.
Until that branch merges and this converter is re-proven
against it, the downgrade above remains the governed
conversion behaviour under law v2.2; the amendment changes
what the format accepts, not what any landed clip contains.

**Negative key times (pre-roll).** The whole clip is
re-based by shift = −min(key time) over its convertible
tracks, computed in the tier's own time basis (tier 3:
float32 basis throughout, length included). Every frame,
the range end, the loop range, and the sidecar event frames
move by the same shift; values, relative timing, and
tangents are unchanged. The offset is recorded as
`frame_zero_source_time` (the source time of clip frame 0,
negative) in the clip's sidecar and in `index.json`, so a
consumer can re-align clips on a shared timeline — the
consumption duty is pinned in torogao-format's
consumption contract note. Godot itself clips pre-roll keys
at playback; the shifted clip preserves the full curve
shape.

**Rig law.** Per source file, a canonical JSON hierarchy
definition (animated node paths + channel targets + skeleton
bones with rest transforms + player node paths); its
SHA-256 is the `rig` field of every clip derived from that
file; definitions land at `rigs/<sha256>.json`.

**Clip identity.** Clip names are the library name as
written; `index.json` maps (source file, library, name) →
clip path + rig hash + freeze hash; on-disk clip filenames
carry a short source-identity hash suffix for uniqueness.

## Refusal classes (each named, counted, and preserved)

- **time-grid refusal** — no rate tier represents the clip's
  times within bound; source data preserved in its sidecar.
- **event-only** — every track is a method/animation event;
  no keyframed channels exist; events preserved in the
  sidecar. A representation class, not a failure.
- **composite-only** — every convertible track is a
  composite value (packed arrays, dicts); payload preserved
  in the sidecar.
- **zero-track** — the source animation has no tracks; the
  format requires ≥ 1 channel. Named individually.
- **format refusal** — the validator refuses a converted
  clip (TG-CLIP code quoted). Under law v2.2 the governed
  run had zero.

## Measured-loss reporting discipline

- Every loss is **measured or named UNMEASURED** — never
  adjectival. Deviations carry the sample count, the space
  they were measured in, and the distribution (median / p95
  / max, plus the count over any stated threshold).
- The loss report names every refusal individually, every
  re-based clip with its `frame_zero_source_time`, every
  downgrade class with its distribution, and every
  snap statistic (exact keys, snapped keys, max snap error).
- Coverage accounting reconciles exactly: animations total =
  clips + sprite clips + refusals by class; channel and key
  totals reconcile converter vs verifier to the key.
- Anything the run did not measure (engine-side interior
  deviation of Catmull-Rom Hermite vs Godot's own cubic
  evaluator; playback/visual parity) is stated as
  UNMEASURED in the close, never implied by the data-level
  gates.

## Failure classes (named in advance)

- FC-1 census disagreement: the two routes differ → stop
  and find the wrong walk; never average.
- FC-2 parse failure: named per file with its error; a
  whole format class failing is a capability gap, cured
  fleet-general or reported as the exact blocker.
- FC-3 unrepresentable class: carried in census + sidecar +
  loss report by class and count, never folded silently.
- FC-4 format refusal: cured, or the clip is refused by
  name with its TG-CLIP code.
- FC-5 determinism break: the two runs differ → the rung
  does not close until the cause is found and both agree.
- FC-6 stray write: any write outside the lane seat and
  the title's animations root → stop immediately.
