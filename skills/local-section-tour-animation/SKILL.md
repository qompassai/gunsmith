---
name: local-section-tour-animation
description: >-
  Build chaptered WebGL section-tour animations in the estate
  grammar reverse-engineered from a reference tour (study:
  ~/workspace/mobbin-anim-templates-20261210/RECORD.md): clay
  diorama kit with one saturated accent and one warning accent
  used exactly once, fixed type column and bottom chrome over
  a full-bleed scene, chaptered vignettes on one eased camera
  path with scene state a pure function of progress, a
  forward-projected intent ribbon, a mid-tour scan-mode
  material inversion reusing the same geometry, hotspot
  glyphs and callout cards, and fade-through-background
  transitions closing in a loop. Ships as the wannier threejs
  cell fleet-section-tour (Qompass AI) and the boudoir
  catalogue template ranch-section-tour (NTRanch). Use when
  authoring, extending, or reviewing a section-tour
  animation, a chaptered story page, or a scan-mode scene.
  Trigger keywords: section tour, chaptered animation, intent
  ribbon, scan mode, clay diorama, fleet-section-tour,
  ranch-section-tour, scroll-scrubbed tour.
metadata:
  origin_lane: qompassai
  category: animation-motion
  content_label: sfw
---

# Section-tour animation — the estate grammar

One job: every chaptered section tour in this estate is built
from the same seven-point grammar, with an original scene per
brand. The grammar was reverse-engineered from a reference
recording (the Owner's upload; the source page is walled) and banked
in `~/workspace/mobbin-anim-templates-20261210/RECORD.md` —
that record is the study of record; this skill is the working
discipline.

## 1. The grammar (what transfers)

1. **Clay diorama kit + one accent + one reserved warning
   accent.** Untextured matte solids on a ground plane, soft
   environment geometry kept generic. ONE saturated accent is
   reserved for the hero's featured component, the ribbon,
   hotspot glyphs, active chrome states, and CTAs. A second
   warning accent appears **exactly once** in the whole piece.
2. **Fixed type column and bottom chrome** over a full-bleed
   canvas: left column (bold headline, short body, one text
   CTA) whose content swaps per chapter; bottom bar with
   prev/next at the edges, chapter pills centred, primary CTA
   at right. The overlay never moves with the scene.
3. **Chaptered vignettes, one camera path.** Self-contained
   dioramas sharing the world kit and lighting, visited on a
   continuous-feeling eased camera spline — slow push-ins,
   lateral tracks, rises; no cuts inside a chapter. Scene
   state is a **pure function of progress** `p ∈ [0,1]`, so
   the tour is scroll-scrubbed and auto-played from the same
   state function.
4. **The intent ribbon.** A forward-projected accent ribbon
   (blue→cyan gradient in the reference register) grows and
   shortens with travel along the hero's path. It is the
   piece's signature animated element; every variant has one.
5. **Mid-tour material inversion.** One chapter re-renders an
   earlier chapter's geometry in scan mode (dark void, point
   clouds, translucent ghost hero, glowing pale ribbon). A
   lighting/material inversion, never a new scene.
6. **Annotation layer.** Hotspot glyphs (ring/diamond) pulse
   gently on featured parts; the active hotspot opens a
   callout card (small-caps accent label, 3–4 lines, ×).
   Chapter pills cross-highlight with the featured part/mode.
7. **Fade-through-background transitions** between chapters
   (~0.8–1.2 s feel); long cubic-class ease-in-out everywhere;
   nothing bounces or snaps. The sequence closes with a fade
   to its first frame so it can run as an ambient loop.

**Negative test (what never transfers):** no composition,
geometry, copy, colour values, or asset from any reference.
Each variant's scene, story, and palette register are its
own; only the seven points above carry over.

## 2. The two templates of record

| Variant | Home | Address | Register |
|---|---|---|---|
| fleet-section-tour (Qompass AI) | wannier cell | `cells/typescript/templates/threejs/fleet-section-tour` in qompassai/wannier | pale clay, estate blue `#2b50e0`, ink navy |
| ranch-section-tour (Nice Thoughts Ranch) | boudoir catalogue template | payload `templates/typescript/threejs/ranch-section-tour` in NTRanch/boudoir + a `link-record/1` enrolment (catalogue of record) | warm clay, ranch red `#c03a2b`, dusk-plum scan |

Both pin three 0.187.0 (the wannier threejs cell pin) and
carry the template standard: full-text LICENSE with the
account-correct appendix holder (Qompass AI / Nice Thoughts
Ranch), README header kit Variant B in payloads, cell/entry
flake with the 11-field alphabetical metadata set.

Fleet story (4 chapters): the medallion (hero orbit, hotspots)
→ the harbour (fleet blocks joined by the A2A route ribbon)
→ the census (scan inversion) → the gate (seal-stamp finale,
ribbon bends around the single warning-orange crate).
Ranch story (4 chapters): the homestead (house + windmill
hero) → the network (road-ribbon joining barn/silo/tower)
→ the provenance (dusk scan inversion) → the barn gate
(brand-stamp finale, ribbon bends around the single
warning-orange crate).

## 3. Build discipline

- Payloads follow the wannier threejs cell shape
  (CELL-SHAPE.md of record): wannier.yml, README with decision
  tree, `template/` payload, docs pack (architecture, gated
  snippets, dated links), flake. The boudoir payload mirrors
  the same shape jinja-free — it builds as authored.
- Progress determinism: one `setProgress(p)` entry point
  drives camera, ribbon reveal, hotspot activation, type
  swaps, and scan crossfade. Autoplay and scroll-scrub are
  two drivers of the same function, never two animations.
- Render hook for previews: `?render` mode exposes
  `window.__setProgress(p)` and suppresses autoplay, so a
  headless Chromium harness can step frames deterministically.
- Gates before landing: wannier renders (defaults + named)
  build green, `wannier verify` rc=0, snippets typecheck
  against the pin, LICENSE checksum vs canonical modulo the
  appendix line; boudoir side: `template_validate` +
  whole-catalogue census/`validate_all` after enrolment.
- **Validation order (Owner addendum, 2026-12-10 06:48 PT):**
  the template skills are validated by gunsmith (Qompass
  side) and mirrored by bespoke (NTRanch side) BEFORE the
  templates land in wannier/boudoir. A template whose skill
  validation fails does not land.
- Previews: phone-playable MP4 (H.264 High, yuv420p, AAC-LC,
  +faststart) rendered from the built project, plus captioned
  stills labelled with their class (finished) per the
  hero-review caption rule.

## 4. Extending a variant

- New chapter: add a vignette to the shared kit, extend the
  camera spline by one segment, add its pill + type content;
  the ribbon and the one-warning-accent budget are global —
  a new chapter does not get a second warning accent.
- New variant: new scene + story + register in the same
  grammar; SFW content enrols in boudoir only as a
  link-record with the payload in its own home, per Bloch
  law — content never crosses homes.
