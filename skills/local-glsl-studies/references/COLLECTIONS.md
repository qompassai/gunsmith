# glsl-studies — collection index and estate mapping

Source: `gokayfem/glsl-studies` (MIT, Copyright (c) 2026 Gökay Aydoğan),
censused firsthand from the repo README index on 2026-12-16. Counts are
the README's own gallery link counts per collection; the repo's stated
totals — 653 numbered studies in 44 collections + 347 showcases =
1,000 — govern. This file is an index written in estate words; no
upstream shader code is reproduced here.

## Numbered collections (653)

Path pattern: `<collection>/lib/NN_name.glsl` for most collections;
sculpt, materials, volumes and interfaces keep modules in `lib/` and
complete playable editions in `animated/`.

| Collection | n | What it isolates | Estate use |
| --- | ---: | --- | --- |
| mechanical | 11 | SDF-built parts: threads, gears, bearings, springs, cams | hard-surface prop materials, machine dressing in scenes |
| sculpt | 28 | surface relief as height/SDF work: strata, knurling, fracture, engraving, weave, peeling layers | displacement/relief technique for torogao materials; fracture & Voronoi candidate-search bounds |
| materials | 20* | one-off material studies: thin-film soap, opal, ferrofluid, damascus, wax, leather, dew | look-dev references; thin-film and iridescence falloffs |
| fur | 10 | strand/coat rendering per animal: density, clumping, guard/undercoat split | character coat/hair neighbours for torogao; strand specular shape |
| fibres | 11 | single-strand and bundle behaviour: silk, webs, rope ends, carbon tow | hair/fibre shading, rope and web props |
| leaves | 11 | leaf shape + venation + curl per species | foliage cards, environment dressing |
| terrain | 67 | heightfield landscapes end-to-end: erosion shapes, strata colour, vegetation impostors, snow/water lines | environment shaders, impostor and mosaic techniques, largest single reference set |
| volumes | 41 | fog, shafts, smoke, clouds as integrated density fields | atmosphere for lumen/torogao scenes; volume integration bounds and step budgets |
| interfaces | 10 | UI-like surfaces and displays in-shader | diegetic screens, panel materials |
| construction | 15 | joinery, masonry, brick/stone courses | architectural surfaces |
| textiles | 20 | weave structures incl. leno, knits, pile | clothing materials for characters; weave pattern generation |
| wear | 16 | ageing: patina, deposits, erosion of edges, grime | wear masks and edge-ageing functions |
| liquids | 15 | water surfaces and liquid behaviour | water shading; see also showcases/water |
| ice | 16 | snow/ice formation, frost, pressure ridges | cold-environment surfaces, frost growth patterns |
| plants | 22 | plant structures: ferns, seed heads, capsules | foliage generation shapes |
| animal | 18 | animal surface structures: scales, ossicles, shells | creature/character surface neighbours |
| minerals | 19 | crystal habit, banding (agate), cleavage, inclusions | gem/mineral props, banding functions |
| print | 11 | paper, pigment, halftone/print processes | paper materials, print-effect post |
| optics | 16 | lenses, axicons, diffraction/Bragg colour, optical components | lens/flare elements, structural colour |
| deformation | 10 | local deformation fields | warp/transition effects |
| skin | 10 | skin and soft tissue: pores, subsurface look, scales-to-skin | neighbour reference for character skin shading (toon model keeps its own contracts) |
| ceramics | 15 | glazes, glass, folded clay colour | prop materials, glaze colour layering |
| food | 15 | culinary microstructures | prop dressing; romanesco-style recursive branching |
| granular | 15 | powders, soils, segregation, piles | ground materials, angle-of-repose shapes |
| thermal | 10 | flames, plasma, heat shimmer | fire effects; IGN jitter use noted in credits |
| metals | 15 | metallurgy: dendrites, etching, finishes | metal finishes, solidification patterns |
| foams | 10 | foams, emulsions, porous solids | foam/porous material masks |
| electronics | 10 | microfabrication, displays, PCB-like structure | tech prop surfaces |
| fungi_marine | 10 | fungi, mosses, marine life, biofilms | organic growth patterns |
| urban | 10 | paving and architectural finishes | street/building surfaces |
| vfx_palette | 10 | game VFX held to one consistent palette | effect colour discipline — palette-first VFX design |
| vfx_stylized | 10 | stylised multi-colour game VFX | stylised effect shapes for game work |
| vfx_realistic | 11 | physically-based game VFX: fireballs, shockwaves, smoke plumes | realistic effect structure; shape/self-shadow/breakup legible with glow off |
| vfx_animated | 10 | choreographed animated VFX | timed effect choreography, loop discipline |
| microscopic | 11 | microscopic life forms | organic micro-patterns |
| collective | 11 | collective intelligence: swarms/flocks as fields | crowd/swarm motion fields |
| growth | 11 | living growth processes | growth simulation shapes |
| animal_motion | 11 | animal locomotion studies | motion-field references |
| fluids | 11 | fluid dynamics visualisations | flow fields, streamline patterns |
| everyday | 10 | everyday phenomena | misc. physical-effect references |
| astronomical | 10 | astronomical phenomena | sky/space effects |
| sound | 10 | sound and resonance visualised | waveform/resonance patterns for UI/VFX |
| time_memory | 10 | time and memory as visual systems | temporal effects, trails, afterimages |
| coupled | 11 | coupled phenomena (two systems driving each other) | interacting-system effect design |

*Materials gallery skips № 03 in the README index (19 linked); the
repo total of 653 is the author's count and governs.

Collection directory names on disk are the short forms used in the
repo's links (e.g. `vfx_palette/`, `fungi_marine/`); a few README
section titles differ from directory names — follow the link, not the
title.

## Shader Skills showcases (347)

Path pattern: `showcases/<group>/fn-NNN-name.glsl` for function
demonstrations, `showcases/examples/example-*.glsl` for full scenes,
plus multipass and world groups. Host contract is Shadertoy-style
(`iResolution`, `iTime`, `iFrame`, `iChannelN`), 16∶9 — not the
numbered studies' `u*` contract.

Upstream's own split: 30 examples, 302 function demonstrations,
13 multipass adaptations, 2 world adaptations.

Groups: examples · architecture · atmosphere · camera · color ·
common · debug · domain · foliage · hash · intersections · noise ·
operators · pattern · post-processing · ray-marching · relativity ·
sdf2d · sdf3d · shading · splats · temporal · tone-mapping ·
transfer · volume · water · multipass-scenes · worlds.

Estate use: the showcases are the unit-function library — when a
shader needs one mechanism (a hash, a noise, an SDF primitive, a
domain repeat with IDs, a tone curve, a temporal-validity test), a
`fn-*` showcase isolates exactly that function with a visual harness.
They are the first place to look, and the easiest to re-derive
cleanly: one function, one contract, one picture of what it does.

## Provenance files in the corpus

- `credit.md` — per-study provenance: methods, look references,
  adapted helpers, first-commit links. Check it for every study you
  adapt; it is where helper attribution lives.
- `THIRD_PARTY_NOTICES.md` — licence texts for third-party helpers
  (Hoskins, Quilez, Hill/MJP, Narkowicz, Jimenez, Jarzynski & Olano,
  Appleby). See SKILL.md's Source section.
- `AGENTS.md` / `prompt.md` — the corpus's own agent-authoring and
  direction guides; the source of the study idiom and the review
  discipline summarised in SKILL.md. Estate skills govern estate
  work; these are study material, not estate rules.
