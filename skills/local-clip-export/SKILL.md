---
name: local-clip-export
description: >-
  Export a torogao-motion-clip/2 clip with a loss report that reconciles: the
  gated clip-export tool (torogao-format, branch pax/h4-exporters-g8-20261211)
  writes a glTF GLB or Unity Humanoid muscle-curve JSON
  (torogao-unity-humanoid/1), and every channel carries a
  predicted-vs-measured loss ledger — the gate refuses to write an artefact
  whose round-trip does not reconcile. Use when a clip must leave the estate
  format for an engine (glTF is the Bevy route), reviewing an export's
  fidelity, or interpreting a loss report. Trigger keywords: clip export,
  clip-export, loss report, H4, glTF export, unity humanoid, muscle curve,
  TG-EXPORT, reconciliation. Also carries video segment-list discipline: an
  edit over a media file is a list of (in, out, label, tags) segments, every
  export a pure function of that list, and stream-copy cuts declare their
  keyframe snap in the export record instead of hiding it. Trigger keywords:
  segment list, stream-copy, lossless cut, EDL, chapters, keyframe snap.
metadata:
  evidence:
    strength: self-reported
    supporting-families: 0
    maturity: unrated
  origin_lane: animation-gap-g8-20261211
  category: animation-motion
  content_label: sfw
---

# Clip Export — the H4 exporter discipline

Built 2026-12-11 (gap G-8 / H4). Record of record:
`~/workspace/animation-gap-g8-20261211/RECORD.md` (sealed
`4ddca9a1…`). Tooling: `crates/torogao-format/src/clip_export.rs` +
the `clip-export` gate bin, on torogao branch
`pax/h4-exporters-g8-20261211` (tip `ecc83b34`, base `ccfdbaa4`;
merge-ready, **not on main** at distillation time — check the
branch state before relying on it).

References index (load on demand, not by default):
- `references/loss-report-contract.md` — per-target channel
  dispositions, probe set, reconciliation tolerances, and the
  worked-export numbers of record.

Plain-English version: nothing leaves the estate format silently.
The exporter simulates its own output before writing it, predicts
the worst error per channel, and then an independent reader
measures the actual artefact. If measured loss exceeds the
prediction — or the prediction was understated — the export does
not happen. Dropped channels are named with magnitudes, never
just omitted.

## The two targets

- **glTF (GLB)** — the general engine route. **glTF is also the
  Bevy route**: Bevy imports glTF natively, so there is no separate
  Bevy exporter and none is needed. Skeleton comes from a skeleton
  definition or is read back from an existing GLB
  (`skeleton_from_glb` — the `inject_glb.py` input shape, promoted
  to a gated tool).
- **Unity Humanoid** — emits `torogao-unity-humanoid/1` JSON: a
  muscle-curve document for a Unity Editor importer. **Honest
  limit: no Unity Editor exists in-estate**, so this is a contract
  document, not a native `.anim`, and the document itself says so.
  Humanoid muscle table covers the full 55-bone standard set.

Pick glTF unless the consumer is specifically a Unity Humanoid
rig. If the consumer is Bevy, the answer is still glTF.

## The loss-ledger contract (the discipline)

- The exporter is **gated**: `validate_clip` runs first; any
  refusal aborts the export by name — no partial artefact, no
  report for a refused clip.
- **Every channel gets a named ledger entry.** Exported channels
  carry `predicted_max_delta`: the exporter simulates its own
  export representation in f64 (from the f32-rounded values) at
  the probe set — every key frame + every segment midpoint —
  against the source evaluator. A report that understates
  measured loss therefore cannot be produced by this exporter.
- **Dropped channels are named with magnitudes** (see the
  reference for per-target dispositions): parameter channels in
  both targets; in Unity additionally non-Hips translation/scale
  and all aux (non-Humanoid) bone channels. Muscle clamps are
  named in degrees.
- **Round-trip gate**: `clip-export verify-gltf` /
  `verify-unity` re-read the artefact through an independent
  reader and require, per channel: measured ≤ predicted + 1e-6,
  and |measured − predicted| ≤ max(1e-6, 5% of predicted) when
  predicted > 0 (exact-zero stays exact-zero). Dropped channels
  must be named dropped in the report and absent from the
  artefact. Verification runs **before the write** — the gate
  refuses to write an artefact whose round-trip does not
  reconcile.

## Named refusals

- `TG-EXPORT-UNKNOWN-NODE` — a joint channel names a node absent
  from the skeleton (the gated form of `inject_glb.py`'s KeyError
  crash).
- `TG-EXPORT-RECONCILE-UNDERSTATED` — a report whose prediction
  understates the measured loss (e.g. a tampered report) fails
  verification by name; a report with a channel entry removed
  also fails by name.
- `TG-CLIP-FLOAT-FRAME` — float-frame clip refused by both
  exporters (integer frames only).
- `TG-CLIP-FREEZE-MISMATCH` — the clip's freeze hash does not
  match what the export was asked to consume.

## Video segment export — the segment-list discipline

The same honesty contract, applied to cutting media files
(video/audio) rather than animation clips. Folded in 2026-12-16
from the lossless-cut mechanism review (link-review §3,
`~/workspace/link-review-20261216/RECORD.md`); mechanisms and
formats only, restated in estate terms — the source tool is
GPL-2.0 and no code or text derives from it.

**The segment list is the single source of truth.** An edit over
one source file is a list of segments, each exactly
`(in, out, label, tags)` with times in seconds against the
source. Nothing else is an edit: no tool state, no GUI timeline,
no command line is the record. Every export — one file per
segment, a merged file, a proxy — is a pure function of the list
plus the source, so the same list over the same source always
names the same export. This is D-1397 (frozen spec → deterministic
artefact) restated for media cutting: freeze the list, hash it,
and the export is reproducible; change the list and you have a
new edit, not a modified one.

**Stream-copy cuts declare their snap.** Under `-c copy` nothing
is re-encoded, so a cut can only begin at a keyframe: the copied
stream starts at the last keyframe at or before the requested
in-point (written as pre-roll with shifted timestamps, which
players discard up to the requested frame), and it ends at a
packet boundary past the requested out-point. The export is
therefore *lossless but not frame-accurate at the file level*,
and the gap between requested and applied is a measured fact,
not a defect to smooth over. Every stream-copy export writes an
export record stating, per segment: requested in/out, the
keyframe the in-point actually snapped to (with the signed snap
delta), the applied packet count and duration, and the declared
mode — `lossless (stream-copy, keyframe-snapped)` or
`frame-accurate (re-encoded)`. If frame accuracy is what the
consumer needs, re-encode and say so in the record; never let a
stream-copy export masquerade as frame-accurate.

Worked numbers of record (proof of use,
`~/workspace/losslesscut-fold-20261216/proof/export-record.json`):
over a 5.000 s, single-keyframe (0.000 s) H.264 source, the
keyframe-aligned segment (0.000–1.000) exported exact at the
in-point with a +0.083 s out-overrun (26 packets vs 24
requested); the off-keyframe segment (2.000–4.000) snapped its
in-point back the full −2.000 s to the only keyframe, shipping
98 packets instead of 48, with display still beginning at the
requested frame via the negative-timestamp pre-roll. Both facts
are in the export record, which is the point of the discipline.

**Interchange floor: EDL / CSV / chapters.** A segment list is
only a source of truth if it survives leaving the tool that made
it. The floor formats are: CSV (`in,out,label,tags` — the
canonical estate form), EDL (for NLE interchange), and chapter
metadata (ffmetadata `[CHAPTER]` blocks, for players). Any tool
that produces or consumes segment lists in-estate must read and
write at least the CSV form and one of EDL/chapters; a segment
list that exists only inside one program's project file is not
frozen and does not satisfy this discipline. Detector output
(scene cuts, black frames, silence) joins the same list as
segments — see the Superpose design note in
`~/workspace/losslesscut-fold-20261216/SUPERPOSE-DESIGN-NOTE.md`.

## The known wart (state it, never hide it)

**A step-interp morph sharing a per-node weights channel with
linear siblings gets LINEARised.** glTF weights channels carry
one interpolation per node, so a mixed-mode morph group pays it:
in the worked export of record, `Fac_EyeBlink_L` round-trips at
**5.0e-1** while every other channel sits at ~1e-8. The loss
report names it at exactly the measured magnitude and
reconciliation still passes — the wart is *reported*, not cured.
When a clip's blink/step morphs matter, read that channel's
ledger entry before accepting the export; a cure (splitting the
weights channel) is future work, not something this skill
claims.

## Other honest limits

- Mixed-interp joint channels are LINEARised the same way (loss
  entry names the magnitude, measured at segment midpoints).
- Morph channels on mismatched key frames are resampled onto the
  union of key frames — named, magnitude measured.
- Cubic Hermite is lossless up to f32 quantisation (tangents
  convert d/dframe → d/dsecond by ×fps; the Hermite product is
  invariant).
- Battery of record: clip-export tests **15/0** (8 validation /
  7 adversarial); full torogao-format suite **406/0**. The
  170°-arm-vs-90°-muscle-limit adversarial case clamps exactly
  80.0°, named in degrees, and reconciles.
- No engine-playback verdict exists for these exporters: the
  worked exports are a synthetic clip, and no named character's
  clip has yet been played in a target engine under this
  discipline. The loss ledger is the proof that exists; do not
  present it as an in-engine verdict.
