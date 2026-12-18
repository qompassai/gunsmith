# Prompt style library — the skyebrows grammar

Distilled from the firsthand study of Sky's "Zucker Wars" breakdown
(2026-10-12): his still prompts — one is visible on screen in the
video — specify **continuous rim light, near-black silhouettes with
skin tones just readable, graphic light shapes, and clean graphic
rendering over soft realism**, and his motion comes from image-to-video
models animating those stills. The grammar below encodes that as
reusable blocks. Compose: SUBJECT + LIGHT + COMPOSITION + one MOTION +
FINISH. One motion per clip — that restraint is most of the craft.

<details>
<summary>Building blocks</summary>

**Subject / identity anchor** (keep verbatim per character across shots)
> young woman with very long navy-blue twin braids woven with violet and
> crimson strands and small gold star hairpins, white zip-up jacket over
> a black tee, holding a coiled blue ethernet cable, gentle confident
> smile

**Light — rim (the signature block)**
> strong continuous rim light tracing her silhouette, bright cyan edge
> glow separating her from the background

**Light — silhouette**
> deep shadow side, near-black silhouette, skin tones and the white
> jacket just readable, illuminated edges only

**Light — graphic shapes**
> graphic light shapes, hard-edged pools of light, bold chiaroscuro,
> clean shapes over soft realistic rendering

**Composition**
> anime keyframe composition, low-angle hero framing, subject large in
> frame, dark negative space behind her, drifting dust particles
> catching the light

**Motion (pick exactly one)**
> slow cinematic push-in, subtle breathing, one soft blink, braids
> swaying gently
> whip-fast crimp: she squeezes the crimper in one sharp motion —
> impact frame, speed lines, brief chromatic aberration on the hit
> she lifts the finished cable end and inspects it, small satisfied nod
> wind rises: braids and jacket hem stream sideways, particles streak
> past, hair ornaments glinting

**Finish (stills)**
> high-detail anime illustration, clean line work, cel shading with
> soft gradient accents, painterly finish like a character portrait,
> no text, no watermark, no logo

**Negative (local diffusers runs)**
> blurry, distorted, morphing, warping face, extra fingers, deformed
> hands, text, watermark

</details>

<details>
<summary>Ready shot prompts — Lattice set</summary>

1. **Portrait push-in** (the proven local smoke shot): Subject + rim
   light + graphic shapes + "slow cinematic push-in, subtle breathing,
   one soft blink, braids swaying gently" + finish.
2. **Crimp burst**: Subject at a workbench, patch panel behind her in
   shadow + silhouette light + "whip-fast crimp … impact frame, speed
   lines, brief chromatic aberration on the hit, then she holds the
   pose" — the sakuga beat.
3. **Patch-bay wide**: Subject small in frame, kneeling at a towering
   patch bay, dozens of tiny link lights — graphic light shapes carry
   the frame; motion: "one cable run lights up in sequence toward her".
4. **Fiber run**: Macro shot, glowing fiber strands sweeping past the
   lens, her blurred silhouette beyond them; motion: "light pulses
   race along the fibers toward camera".
5. **Wind shot**: Rooftop at dusk, Subject + rim light at maximum;
   motion: the wind block above. The hair-motion stress test — reject
   takes where braids detach or merge.
6. **Hero hold**: Low-angle, Subject standing, cable coil raised like a
   trophy, light burst behind her; motion: "near-still hold, only
   braids and particles move, slow push-in" — the trailer-poster shot.

</details>

<details>
<summary>Per-provider prompting notes</summary>

- **xAI Grok Imagine**: plain natural language wins. One scene, one
  motion, one camera instruction ("slow push-in", "locked-off medium
  shot"). For video, state the audio too — 1.5 generates native sound.
  Reference-to-video: name each reference's role ("the woman from
  IMAGE_1, the location from IMAGE_2").
- **MiniMax Hailuo**: lead with the medium ("anime illustration,
  cinematic") — anime/ink-wash/game-CG are its documented strengths —
  then concrete physics verbs (sway, streak, splash). It follows
  motion instructions literally; keep one action per clip.
- **Runway**: concise `promptText`; the still carries the style, the
  text carries only motion + camera. Long style stacks fight the image.
- **fal (any model)**: prompt for the underlying model, not for fal —
  the notes above transfer by model name.
- **Local LTX**: one detailed paragraph (subject, light, motion,
  camera) + the real negative block. Seed is fixed per shot; change
  the seed, not the prompt, when re-rolling.
- **Pollinations stills**: the full still prompt including Finish;
  pin `--seed` so a winning still is reproducible, and expect the
  model behind the endpoint to rotate over time.

</details>

<details>
<summary>Structured reference-to-video grammar (MiniMax Ref2VA format)</summary>

For multi-reference routes, MiniMax's Ref2VA prompt format is the
estate's structured grammar (adopted 2026-10-26 from the H3 bundle
review; the field discipline transfers to other multi-reference
routes even where the literal fields do not exist — name each
reference's role, per the Grok note above):

- `subject_definitions` — one entry per subject, each bound to its
  reference (`<Picture N>`) with an explicit preservation instruction
  ("preserving her exact identity, hair, and outfit from the
  reference").
- `summary` — the whole piece in one or two sentences.
- `retention_analysis` — per subject, grade what must survive
  generation (`fully_preserved` for identity anchors; name anything
  allowed to change).
- `detailed_description` — `[Shot N]` blocks, one action and one
  camera move per shot, matching the shot-list discipline of step 1.
- `overall_soundscape` / `non_diegetic_music` — the audio bed, stated
  separately from the picture description (routes with native audio
  use it; silent routes ignore it).

Pair with the reference pack (SKILL.md step 3): the pack supplies
the pictures this grammar binds. Multi-shot practice from the same
source: generate each shot separately against the shared pack, then
trim bad stretches in the edit instead of regenerating whole shots.

</details>
