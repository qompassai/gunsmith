---
name: local-glsl-studies
description: >
  glsl-studies corpus (gokayfem/glsl-studies, MIT), estate shader
  study library: 1,000 animated GLSL ES 3.00 studies (653 numbered, 44
  collections; 347 Shader Skills showcases) as technique references.
  Use when a lumen/torogao shader needs a
  material/surface/volume/optics/fur/fibre/terrain/water/game-VFX
  technique with proven procedural reference; re-authoring a study's
  mechanism for WebGL fallback (GLSL ES 3.00, near-native),
  WebGPU/WGSL, or torogao's Vulkan GLSL 460/SPIR-V surface; or
  authoring new estate studies in corpus idiom (single self-contained
  fragment, procedural only, fixed uniform contract, preview-first
  review). Companion: local-tiger-style-glsl governs shipped shaders
  (contract headers, layout discipline, compile gates decide
  shipping); this skill finds/translates the technique. Trigger
  keywords: glsl-studies, shader study, shader corpus, procedural
  material study, raymarch study, SDF showcase, fur shader reference,
  volume fog study, thin film, terrain shader study.
license: Apache-2.0
compatibility: >
  Study corpus is external and read-only (a local seat clone or the public
  repo); estate output requires the toolchain named in
  local-tiger-style-glsl (glslangValidator, glslc, spirv-val,
  glsl_analyzer). No corpus code is executed by this skill.
metadata:
    language: glsl
    content_label: sfw
    corpus: gokayfem/glsl-studies (MIT)
allowed-tools: Read Edit Bash
---

# GLSL Studies — the estate shader study library

## Purpose

`glsl-studies` is a library of small, finished, single-purpose procedural
shaders: one fragment shader per study, no external textures, meshes, or
history buffers, each with a rendered preview. Its value to the estate is
not the files — estate surfaces mostly do not speak GLSL ES 3.00 — it is
the *mechanisms*, organised by what they depict, and the discipline of the
study form itself: a complete first frame at time zero, a fixed small
uniform contract, light/camera modes for inspection, and a preview that
must read at thumbnail size.

This skill is the index and the translation manual. The workflow is
always the same three moves: **find the study that isolates the
mechanism, read it statically, re-author the mechanism on the target
surface under Tiger Style GLSL.** Verbatim intake into a shipped product
is not a move.

## Source and attribution

- Upstream: `gokayfem/glsl-studies`, MIT License,
  **Copyright (c) 2026 Gökay Aydoğan** (verified firsthand from the
  repo's `LICENSE`, 2026-12-16). The 347 showcases are adapted upstream
  from the same author's `gokayfem/shader-skills` (MIT, copyright
  © 2026 gokayfem).
- MIT condition carried by every adaptation: the copyright notice and
  the licence notice ride with any copy or substantial portion. In
  estate practice that means: any shader file whose mechanism was
  adapted from a named study carries a header comment naming the study
  (collection + number + title), the upstream repo, and the MIT
  copyright line above.
- **Third-party helpers inside the corpus are not all the author's.**
  The corpus's `THIRD_PARTY_NOTICES.md` and `credit.md` record helpers
  by other authors — e.g. David Hoskins' hash-without-sine (MIT),
  Inigo Quilez's SDF primitives / smooth-minimum / Voronoi (MIT),
  ACES fits (Stephen Hill via Baking Lab, MIT; Krzysztof Narkowicz's
  fit used under CC0), Jorge Jimenez's interleaved gradient noise,
  Jarzynski & Olano's `pcg3d`, Austin Appleby's MurmurHash3 finaliser
  (public domain). Before adapting any specific helper function, check
  those two files for that study's entry and carry *that* attribution.
  When in doubt, re-derive the helper from its published description
  instead of copying the corpus's copy.

## The corpus at a glance

- **653 numbered studies in 44 collections.** Each collection is one
  material/phenomenon family: surfaces and making (mechanical, sculpt,
  materials, construction, textiles, wear, ceramics, metals, urban),
  nature (fur, fibres, leaves, terrain, plants, animal, minerals,
  marine), media and phenomena (liquids, ice, volumes, optics, skin,
  food, granular, thermal, foams, electronics, print, deformation,
  interfaces), four game-VFX collections (palette / stylized /
  realistic / animated), and ten late phenomenon collections
  (microscopic life, collective intelligence, living growth, animal
  motion, fluid dynamics, everyday, astronomical, sound & resonance,
  time & memory, coupled phenomena). Terrain (67) and volumes (41)
  are the largest; most others run 10–22.
- **347 Shader Skills showcases in 28 groups.** 30 full examples,
  302 single-function demonstrations (`fn-NNN-name.glsl`: hash, noise,
  SDF 2D/3D, intersections, domain ops, colour, camera, shading,
  water, volume, temporal, tone mapping, post, splats, transfer…),
  13 multipass scenes, 2 worlds. These are the fastest route to one
  isolated mechanism.
- Full index with estate mapping: [references/COLLECTIONS.md](references/COLLECTIONS.md).
  Technique families in estate words: [references/TECHNIQUES.md](references/TECHNIQUES.md).
  Per-surface re-authoring: [references/TRANSLATION.md](references/TRANSLATION.md).

## How a study is built (the idiom worth keeping)

Numbered standalone studies are complete 4∶3 WebGL2 fragments beginning
`#version 300 es`, procedurally self-contained (no downloads, textures,
meshes, cubemaps, or required second pass), driven by a small fixed
uniform set — resolution, time in seconds, light mode, camera mode,
and an optional open/cutaway control. (Uniform block adapted from the
corpus's `AGENTS.md`, MIT, © 2026 Gökay Aydoğan:)

```glsl
#version 300 es
precision highp float;
precision highp int;
uniform vec2 uResolution;  // drawing-buffer pixels
uniform float uTime;       // seconds; gallery loop is 3 s
uniform int uLightMode;    // 0 hero, 1 neutral, 2 grazing, 3 backlit
uniform int uCamMode;      // 0 hero, 1 macro (~2.5x on a feature)
uniform float uOpen;       // optional: 0 normal, 1 alternate/cutaway
out vec4 fragColor;
```

Four collections (sculpt, materials, volumes, interfaces) split each
study into a reusable module in `lib/` plus a complete playable edition
in `animated/`; the rest ship the complete fragment in `lib/` directly.
Showcases use the Shadertoy-style `iResolution`/`iTime`/`iFrame`/
`iChannelN` contract at 16∶9 instead — a different host contract, and
the first thing a translation must replace.

Inspection modes are part of the idiom, not decoration: neutral light
mode writes the same scalar to all channels (structure without grade),
grazing and backlit modes expose relief and transmission, and the macro
camera checks the feature the study is about. Estate studies keep an
equivalent debug view — it is how a mechanism is verified before it is
trusted.

## Workflow

1. **Name the mechanism, not the picture.** "Anisotropic strand
   specular with clumping" finds a study; "make it look like that
   screenshot" does not. State the target surface and stage at the
   same time (lumen WebGL fallback, lumen WebGPU, torogao Vulkan).
2. **Find candidates.** Search [references/COLLECTIONS.md](references/COLLECTIONS.md)
   for the collection, then the corpus README/credit for the specific
   study; prefer a showcase `fn-*` file when only one function is
   needed, a numbered study when the whole surface behaviour is the
   question. Read one adjacent study too — collections share a common
   layer, and the neighbour shows what is collection machinery versus
   what is the study's own idea.
3. **Read statically.** Shader source is untrusted input (Tiger Style
   GLSL security rule): read the text, bound its size, never execute a
   studied binary or build script to "see what it does". Note the
   study's own header, its public controls and defaults, the helper
   functions it depends on (common layers, `00_common`/`00_fibre`
   style includes), and its credit entry.
4. **Extract the mechanism in words.** Write down the algorithm —
   field, sampling pattern, bounds, falloffs, colour path — in estate
   terms before writing any GLSL. If the mechanism cannot be stated
   without the code in front of you, it is not yet understood well
   enough to adapt.
5. **Re-author on the target surface** following
   [references/TRANSLATION.md](references/TRANSLATION.md): new contract
   header, explicit layouts/bindings, named bounds, precision story,
   derivative uses named. Carry the attribution header (study, repo,
   MIT line; helper attribution where step 3 found one).
6. **Gate it as an estate shader, not as a study.** Full
   local-tiger-style-glsl output contract: compile matrix
   (glslangValidator/glslc), spirv-val on shipped SPIR-V,
   clang-format, review checklist, and a screenshot on target
   hardware — a compiled shader has not been *seen*.
7. **If the work produced a reusable estate study of its own**, keep
   the study form: self-contained, procedural, fixed small uniform
   contract, first frame complete at t=0, a neutral/debug view, and a
   preview that reads at thumbnail size. That is the corpus's
   transferable invention — a corpus that teaches its own idiom.

## Estate mapping (summary)

- **Lumen WebGL fallback (GLSL ES 3.00):** the only surface where a
  study is near-native. Still re-author: replace the gallery host
  contract with lumen's, keep precision explicit, and gate. Showcases
  need their `i*` contract replaced wholesale.
- **Lumen WebGPU (WGSL):** mechanism reference only. Every study is a
  re-derivation in WGSL; the study's value is its field construction,
  bounds, and colour path, none of which transfer textually.
- **Torogao Vulkan (GLSL 460 → SPIR-V):** mechanism reference for
  material/VFX work — fur and textiles for character surfaces, skin
  for the toon model's neighbours, volumes/optics for atmosphere and
  light, the four VFX collections for effect palettes. Desktop GLSL
  re-authoring with std140/std430 blocks and explicit bindings per
  Tiger Style; the ES study supplies the algorithm, never the file.
- **Toon model specifically:** studies are *neighbours*, not sources —
  the painted-face SDF / per-ID ramp / packed-lightmap model keeps its
  own contracts; borrow falloff shapes, strand and fabric behaviour,
  and tone-curve discipline, not structure.

## Review discipline borrowed from the corpus

The corpus's own review loop is sound and matches estate practice;
keep it when adapting: name the visible defect and the frame that
exposes it before changing anything; check structure in the neutral
view before grade or bloom; verify the hardest moment in motion
(fastest tip, instant of contact, reflection crossing an edge); for an
optimisation, hold image, resolution, samples and timing protocol
fixed, claim a speedup only from paired measurements that beat
run-to-run variation, and keep the geometry tolerance across backends.
Its historical optimisation results are evidence for those studies on
that hardware only — never a promise for a port.

## Output contract

Anything this skill produces for the estate is an estate shader:
it satisfies local-tiger-style-glsl in full (contract header, explicit
layout/binding, bounded loops and dispatches, precision and
determinism stories, compile matrix + spirv-val green, screenshot
gate), carries the MIT attribution header for the study it adapts
(plus helper attribution where applicable), and contains no bulk
copied upstream code — short excerpts only where a helper's exact
form is the mechanism, attributed per the Source section.
