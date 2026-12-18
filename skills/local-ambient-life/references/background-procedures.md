# Background Procedures — named, callable (added 2026-11-29, BACKGROUNDS lane)

Bloch labels per entry: `content_label` + `origin_lane`. Mechanisms cross
the wall; worked examples never do.

| ID | Procedure (callable) | Params | Label / Origin |
|---|---|---|---|
| BG-UNIFY-1 | Unified atmospheric light: build plate from ONE palette; apply ONE light field (warm multiply, stepped bands, no gradients in pixel grammar) over wall/floor/props/UI together; quantize back to palette. Fail if any element carries a private grade. | palette (≤24 cols), light centre, warm tint | mechanism-extract / sfw — origin: Niflheim art bar D-1676/D-1677 (Owner ruling, SFW transposition) via local-pixel-staging |
| BG-AMBIENT-1 | Ambient-life layer: twinkle `alpha=a0+a1*(0.5+0.5 sin(ωt+φ))^2.5`; dust motes summed-sine wander in beam volume; torch/lamp flicker `1+0.06*noise1d(3t)` (visual flame may exceed, light ≤±10%); beam breathing `0.75+0.25*noise1d(1.5t)`. All phases detuned, rates jittered ±20%. | seed, counts, rate classes | mechanism-extract / sfw — origin: Dream in Code, *Claude Dreaming* (ambient-life skill) |
| BG-RIM-1 | Graphic-light backdrop: near-black silhouette backdrop, continuous rim/graphic light shapes, hard-edged light pools, dark negative space; backdrop supplies separation, subject supplies identity. For still plates and i2v reference plates. | rim colour, pool shapes | mechanism-extract / sfw — origin: skyebrows style grammar (local-img2video-pipeline prompt-style-library) |
| BG-MATTE-1 | Magenta chrominance matting for backdrop elements: author/generate element on pure magenta, key by chrominance distance, despill edge 1px, composite over plate BEFORE BG-UNIFY-1 (so matted element inherits the one light). | key colour, threshold | mechanism-extract / sfw — origin: gykim80 perfectpixel-studio (studied repo, ~/workspace/perfectpixel-studio) |
| BG-HELD-1 | Long-drift held backdrop: one near-still plate held minutes-scale under slow pan/push-in (layer transform, not camera) + BG-AMBIENT-1 at whisper amplitude (accent ≤~4 luma long-span). Dialogue carrier shape. | span, push-in %, ambient scale | mechanism-extract — origin: HV corpus grammar via local-held-composition-2d span extension (2026-11-29) + local-animation-grammar-atlas §14 HV-2. Source works are nsfw-pure; ONLY the mechanism is extracted here — no frames, compositions, or examples cross. |
| BG-TRANS-1 | Backdrop-to-backdrop dream passage: particle-bloom / wash-dissolve / particle-handoff between two plates, 0.5–1.5 s, cut on motion peak, gameplay state frozen mid-passage. | direction, passage type | mechanism-extract / sfw — origin: Dream in Code (local-dream-transitions) |
| BG-SET-1 | 3D set dressing discipline: one dressed set per scene, beats by lighting-state change or reframe (never inter-set cut), emissive elements as separate light component on a near-black field where used. | set, beat device | nsfw-pure in its source skills (local-house-style-3d-ensemble W-4, local-emissive-3d B1-2, local-multi-animator-3d-set W-3) — stays NTRanch-side; the SFW subset (one-set discipline, lighting beats) is PROPOSED as mechanism-extract, not yet reclassified — see lane report proposals. |

## Reference implementation
`~/workspace/backgrounds-20261129/tool/bg_plate.py` implements
BG-UNIFY-1 + BG-AMBIENT-1 (twinkle/dust/flicker/beam) deterministically
(seeded, D-1397 double-render byte-identical). Gate record:
`~/workspace/backgrounds-20261129/REPORT.md`.
