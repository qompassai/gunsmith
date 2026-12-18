---
name: local-environments
description: >-
  Build game backgrounds/environments through Route E (env-plate/1): lock a
  palette + light + framing record first (env-lock/1), build the place as five
  scroll-factored depth bands, gate it hard on BG-UNIFY-1 (one palette and one
  light field over room, characters, and UI together, so the scene reads as one
  volume), add a deterministic ambient layer, freeze it as an
  environment-package/1 with a sha256 manifest, and hand it to a game shell
  under a fail-closed playback contract. Plate/band route only — no
  3D set profile exists yet. Use when authoring, reviewing, or
  integrating a background, room, vista, world plate, or living backdrop for any
  estate game (MoonDeep, Niflheim, torogao, lumen). Trigger keywords:
  environment route, Route E, background plate, env-lock, environment package,
  unified light, BG-UNIFY-1, parallax bands, living backdrop.
metadata:
  origin_lane: estate
  content_label: sfw
---

# Environments — Route E (env-plate/1)

The estate's backgrounds route, built 2026-11-29 to close the cross-medium
pipeline census's largest structural gap ("Backgrounds / environments: NO
ROUTE EXISTS"). Full design of record:
`~/workspace/environments-route-20261129/ROUTE-DESIGN.md`. Toolchain:
`~/workspace/environments-route-20261129/tool/` (on top of
`~/workspace/backgrounds-20261129/tool/bg_plate.py`, the base of record —
do not edit bg_plate.py in place).

Plain-English version: a room is not a picture, it is a *volume with one
light*. Lock the palette and the light before drawing anything, build the
place in depth bands, relight everything that enters it — characters
included — with the room's own light in a single pass, and freeze the
result as a hashed package a game shell can verify before it shows a
single frame.

## Lane and provenance

- `origin_lane = estate` · `content_label = sfw` for the route's
  mechanisms (BG-UNIFY-1, BG-AMBIENT-1 are mechanism-extract/sfw).
  Every environment *package* carries its own `origin_lane` +
  `content_label`; an unlabelled NTRanch-origin package defaults
  nsfw-pure under Bloch lane law. A mechanism is SFW-transferable only
  when its worked example is SFW.
- BG-SET-1 stays nsfw-pure, NTRanch-side. Route E v1 takes no dependency
  on it; reclassifying it is an Owner-gated act, never a lane's.
- The art bar where one is ruled: Niflheim D-1676/D-1677 (SiNiSistar-2
  level — painterly environments under one unified atmospheric light and
  palette, the room reading as one volume; fantasy adventure, strictly
  SFW) and Niflheim canon N2 (Stratum I vista, D-841).

## Plate sources (intake discipline)

- **P1 — pixel-staged procedural** (the `bg_plate.py` shape): the v1
  default. Deterministic, seeded, palette-native.
- **P2 — generated painterly**: intake only. A generated plate cannot
  lock until it survives palette quantisation + the unify pass; its raw
  form is a source, never the artefact.
- **P3 — photographed / RE reference**: measurement only. Reference
  pixels are never shipped (invariant: no shipped reference pixels).

## Extraction-to-level hand-off (what a studied level must yield)

A level, like a character, is **assembled from pieces** — but
Route E's pieces are depth bands, and a playable level needs more
than its picture. When an extraction (game intake / fathom census)
is commissioned to inform level creation, its report names, each
labelled measured / derived / not present: the layout structure
(rooms, tiles, or bands), playable bounds, collision and blocking,
entrances and spawns, camera bounds, interactive props and their
triggers, and scale references (door heights, character height
against the room). Route E consumes the *visual* half of that
packet — palette, light, framing, band structure — directly. The
*traversal* half (bounds, collision, spawns, camera, interactivity)
belongs to the game shell and its level format; where a creation
lane needs it and the packet marks it *not present*, that is a
named gap, not a detail to invent from the plate. Scope, stated
plainly: Route E builds plate/band environments. **Modular-kit,
tile-room, and 3D-set level construction are not covered by any
estate skill yet** — they are a scoped commission (see the
adaptation report that added this section), not a silent
extension of this route.

## Workflow

1. **Lock first — `env-lock/1`.** Write the palette record (≤16 colours
   for the room's own palette; portraits may carry a skin sub-palette
   under the same light record — see Known limits), the light record
   (one light field: source position, warm/cool split, stepped bands),
   and the framing record, as a written SHOULD-BE-SEEN statement before
   rendering. Hash-pin the lock; it is the package's canon pin.
2. **Build in five bands.** B0 sky (scroll 0.00), B1 far (0.25), B2 mid
   (0.50), B3 stage (1.00 — the band characters stand in), B4 near
   (1.50). Matting (BG-MATTE-1) happens *before* unify. Declared bands
   must form a total partition of the frame.
3. **Unify — BG-UNIFY-1 is the hard gate.** One palette census + one
   light field over wall, floor, props, composited characters, and UI
   together. A character is relit by the room in the same pass that
   grades the room; a pasted-on element is a gate failure, not a style.
   Characters with baked-in specular beyond the room's range fail here
   honestly — the cure is a source relight, not a stronger grade
   (MoonDeep exemplar, VERDICT item 2).
4. **Ambient layer.** v1 carries the four proven BG-AMBIENT-1
   techniques (twinkle, dust motes, light flicker, light beams) plus
   parallax drift across the bands. Ambient is a *spec* (emitters,
   rate classes, phases, one seed), never baked frames. Flicker obeys
   OE-1b: value-noise ±~6%, never a square wave, never a hard cut.
   `ambient_scale = 0` must reproduce the still composite pixel-for-pixel.
5. **Freeze — `environment-package/1`.** Band files, lock, ambient
   spec, verdict composite, per-file sha256 manifest, single seed.
   D-1397 standard: the recorded seed rebuilds byte-identical; seed+1
   must differ (the determinism positive control).
6. **Shell handoff.** The shell verifies hashes, band completeness, and
   the lock before the first frame; drives ambient from spec against
   its own clock; honours reduced motion exactly. Any mismatch is a
   named refusal — no substitution, no silent fallback.

## Toolchain (all deterministic, stdlib + Pillow)

| Tool | Does | Refuses |
|---|---|---|
| `tool/env_intake.py` | Validate a package (bands + spec): fields, band presence, sizes, alpha where declared, palette census vs cap, per-file sha256; emit intake manifest | missing band, size mismatch, palette cap exceeded — named reason, exit 1 |
| `tool/env_layers.py` | `split` a flat plate into bands (y-ranges, polygons, or depth-mask), `compose` bands back, `verify` the round trip | a band spec that is not a partition; a round trip that is not pixel-identical |
| `tool/env_composite.py` | Insert a character at its band, ground its floor contact, apply ONE unify grade over character + room; `ambient` mode renders parallax drift + stepped flicker | — (its output is judged by the gates) |
| `tool/env_freeze.py` | `freeze` a package manifest; `verify` re-checks every hash and re-renders the ambient GIF byte-identical | any sha256 mismatch, any unfrozen extra file |

Gates of record for the toolchain: `tool/tests/GATES.md` (10/10 PASS,
2026-11-29, every control tripped).

## Route gates (summary — full text in ROUTE-DESIGN.md §8)

E-G1 lock integrity · E-G2 unified light (BG-UNIFY-1; control: an
un-unified character composite must be caught by census + probe) ·
E-G3 band separation · E-G4 pixel grammar (steps, not slopes) ·
E-G5 ambient presence + loop (seam MAE ≤ 1.0) · E-G6 flicker safety
(OE-1b; `ambient_scale = 0` frame ≡ still) · E-G7 freeze determinism
(D-1397) · E-G8 shell refusal (one corrupted byte / one deleted band →
named refusal) · E-G9 eye verdict (the verdict pack must contain the
E-G2 un-unified composite as its FAIL exemplar; a pack whose exemplar
does not visibly fail is itself rejected).

Visual verdicts follow the visual-evaluation doctrine: expected-vs-seen
written before finals, final-artefact frames at viewing size, per-item
PASS/FAIL, honest FAIL exemplars kept. Numeric proxies support only.
Caption every frame's class (fixture / construction / finished);
quality language only on finished-class frames, and finished is the
Owner's eye, never a lane's.

## Factory class

`environment/1` is specified (ROUTE-DESIGN.md §7) beside `character` in
the lumen parametric factory and as a peer asset class in the 2D
character-art production pipeline: lock (palette/light/framing +
`lock_sha256`), five band artefacts with per-band source class, one
authoring seed, ambient spec, freeze manifest, Bloch provenance. Eight
invariants: lock before layers; one palette; one light (private grades
unrepresentable); declared bands total; nondeterministic sources frozen
at intake; ambient-as-spec; no shipped reference pixels; text-free
plates. Spec only — no factory code exists yet; landing the class in a
factory tree is a follow-on commission.

## Exemplars of record (2026-11-29, both CONSTRUCTION class)

- **MoonDeep candlelit chamber** —
  `~/workspace/environments-route-20261129/exemplars/moondeep/`.
  Layered chamber + plated Vesper composite under one candlelight
  field; lane verdict 6/7 PASS, item 2 partial FAIL (baked armour
  specular), FAIL exemplars kept. Ambient seam MAE 0.089.
- **Niflheim waystation** —
  `~/workspace/environments-route-20261129/exemplars/niflheim/`.
  Painterly plate + portrait + bracketed menu over a living world,
  judged against D-1676/D-1677: **does not yet meet the bar** —
  painterly finish (focal light sources posterize under quantize) and
  portrait skin within one palette. Named cures: protect the
  flame/lantern ramp and a rain-glass ramp in the palette record
  before quantize; give portraits a skin sub-palette under the same
  light record ("one palette" = one light + one grade).

## Known limits / v2 follow-ons

- Ambient techniques 5–9 of BG-AMBIENT-1 (floating debris, rune rings,
  glow pulse, day/night grade, and held-composition staging) are v2.
- No 3D set profile yet (house-style ensemble / emissive grammars are
  PAPER, nsfw-pure, NTRanch-side).
- The factory class is a spec, not code; no game shell consumes
  `environment-package/1` yet (MoonDeep's shell takes one static
  `bg.jpg` per scene — the delta is ROUTE-DESIGN.md §6).
- Painterly finish at the SiNiSistar-2 bar is unproven; the Niflheim
  exemplar's gaps are the route's finish backlog.
