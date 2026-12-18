# glsl-studies — re-authoring a study on an estate surface

Adaptation guide for `gokayfem/glsl-studies` (MIT, Copyright (c)
2026 Gökay Aydoğan). The corpus speaks GLSL ES 3.00 for WebGL2 hosts.
Estate surfaces speak three other dialects. A study crosses over as a
*mechanism* — field, sampling, bounds, colour path — re-authored
under local-tiger-style-glsl. This file is the per-surface checklist;
Tiger Style GLSL is the gate, this file never overrides it.

## What always changes, on every surface

1. **Host contract.** Studies assume a fullscreen pass with
   resolution/time uniforms (`u*` in numbered studies, Shadertoy-style
   `i*` in showcases) and nothing else. Estate shaders declare their
   real stage interface: vertex inputs, cross-stage varyings with
   explicit locations, uniform/storage blocks with std140/std430 and
   explicit bindings, host struct mirrored field-for-field.
2. **Attribution header.** The re-authored file's contract header
   gains a line naming the source study (collection, number, title),
   the upstream repo, and "MIT License, Copyright (c) 2026 Gökay
   Aydoğan" — plus the third-party helper's own attribution where
   `credit.md` names one for that study.
3. **Bounds become named.** Study loops often run "until hit / until
   converged". Estate form: compile-time constant or uniform clamped
   to a named maximum, stated in the header, with dependent-read
   counts stated.
4. **Precision becomes a story.** The study's blanket
   `precision highp float` is replaced by the target's declared
   precision story (per Tiger Style), especially where the mechanism
   feeds a compared, hashed, or deterministic output.
5. **Derivatives are named.** Studies use implicit LOD and `fwidth`
   freely in fragment flow. Every derivative use in the adaptation is
   listed in the header with its control-flow story; divergent-flow
   sampling is restructured or switched to explicit gradients.

## Lumen WebGL fallback — GLSL ES 3.00

The near-native case: same language version, same precision model.

- Keep `#version 300 es` and the study's procedural self-containment;
  replace the gallery uniform set with lumen's actual host contract.
- ES traps carry over unchanged and are checked, not assumed:
  fragment `highp` support, `pow(x, y)` undefined for negative `x`
  (write `x*x` for squares), no reversed `smoothstep` edges.
- A study that needs a second pass, history, or float targets is no
  longer the standalone case — it becomes a lumen host feature with
  its own contract (formats probed, framebuffer completeness
  checked), and the adaptation record says so.
- Gate: glslangValidator over the ES target, plus the screenshot
  gate in the real WebGL2 host — ANGLE/driver variance is exactly
  what the study's own validation notes warn about.

## Lumen WebGPU — WGSL

No textual transfer exists; treat the study as a specification.

- Re-derive the field and colour path in WGSL idioms: no implicit
  conversions to lean on, explicit `@binding` layout mirroring the
  same block discipline, workgroup/dispatch bounds named for any
  compute form.
- Watch the silent differences: coordinate handedness and clip-space
  depth range, texture sampling defaults, and precision behaviour —
  compare against the study's rendered preview as the visual oracle,
  at matched time and framing.
- The study's preview is the acceptance image for the mechanism, not
  for the product look; art direction is lumen's.

## Torogao Vulkan — GLSL 460 → SPIR-V

The material/VFX case (fur, textiles, skin neighbours, volumes,
optics, VFX palettes).

- Re-author as desktop core GLSL: `#version 460`, blocks in
  std140/std430 with explicit bindings, cross-stage locations
  explicit, host structs matched field-for-field with offsets
  commented.
- Promote study uniforms into the product's parameter blocks — the
  corpus's own `*Spec` struct pattern is the model: one named,
  ranged parameter block per material system.
- ES `mediump`-era shortcuts and fullscreen assumptions do not
  survive: the mechanism is re-placed in the real pass (geometry,
  lighting, post) it serves, with that pass's derivative and
  determinism story.
- Gate: full Tiger Style matrix — glslangValidator + glslc,
  spirv-val on the shipped SPIR-V, tool versions and source hash
  recorded, screenshot on target hardware. Frame-hash-gated
  renderers additionally need the determinism story stated before
  the first comparison, not after a mismatch.

## What does not transfer

- **Performance numbers.** The corpus's timings are per-study, per
  device/backend measurements (its own guides say so). A port is
  measured on its target or not claimed.
- **Host machinery.** The corpus's assembler, gallery and checker
  are upstream tooling for upstream's corpus; estate studies use
  estate build and gate tooling.
- **Previews as assets.** Preview images/WebPs are the author's
  renders for browsing the corpus; they are look references, never
  shipped estate assets.
- **The tone curve by default.** Each study's exposure/transfer is
  part of its look, not its mechanism; the product's named tone path
  governs (see TECHNIQUES.md §9).

## Adaptation record (per shader)

Keep it in the shader's header or its build record: source study
(collection/number/title), upstream commit or access date, helper
attributions found in `credit.md`, target surface and stage, what
changed in translation (host contract, bounds, precision), and the
gate results. One record per adapted shader — future readers must be
able to walk from any estate shader back to the study it came from
without searching.
