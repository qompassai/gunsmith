---
name: local-companion-idle-animation
description: >-
  Generate and gate 12-frame idle animation strips for game companions:
  discipline-specific story arcs (fiber meter, tone test, Wi-Fi signal
  story, RJ45 crimp), the two-halves generation method, prop-persistence
  wording, strip splitting, GIF assembly, and README deployment. A strip
  passes only if posture AND expression visibly change (the Séraphine
  standard). Trigger when the Owner wants companion idle animations, new idle
  strips, or new GIFs for the README. For the full character-art pipeline
  (governance, portraits, face sets, expression portraits), see the
  character-art-production skill.
metadata:
  category: animation-motion
  content_label: sfw
---


# Companion Idle Animation

Generate smooth 12-frame idle loops for the light-show companions, each
doing something unique to their discipline. This skill owns the strip
mechanics; the wider character-art process (canonical governance,
anchors, face sets, expression portraits, repair toolkit) lives in the
**`character-art-production`** skill — read it before running a strip
program, not just a strip.

Plain-English version: each girl performs her job as a tiny looping
story — hands working, posture and face changing as the job progresses —
for 12 frames that loop seamlessly.

**Standard revision (2026-10-06, the Owner — supersedes the 2026-10-02
"one pose" premise below):** the acceptance bar is now the
**Séraphine standard**: clean, crisp design (no residue, clutter, or
muddy outlines) + genuinely fluid animation, with **posture AND
expression visibly changing** across the frames. The 2026-10-02 insight
(an idle is not a storyboard of unrelated actions) still holds — but
the correction cuts the other way too: a looped still with
breathing micro-shimmer, however clean, **fails**. The idle is ONE
discipline action performed continuously: a small sequenced job with
beats (see §2b), not a frozen pose and not a tutorial.

## 1. The discipline poses (locked 2026-10-02)

- **Séraphine (Fiber)**: holding a handheld optical power meter up to a fiber
  connector, measuring light levels.
- **Ondine (Coax)**: tone generator clipped to a coaxial cable, listening
  through her headset. NORMAL ROUND PUPILS — never heart-shaped.
- **Linka (Wireless)**: portable wifi hotspot in one hand, smartphone in the
  other. MATURE adult, SHORT purple bob, NORMAL ROUND HUMAN EARS (no elf ears).
- **Lattice (Wired)**: holding the stripped END of a blue Cat6 cable in one
  hand, crimp tool in the other. Strip the END, not the middle.

## 2. Generate the 12-frame strip

**Background standard (2026-10-03):** generate on a SOLID FLAT MAGENTA
background (`#FF00FF`, no gradient, no shading) — never white. White lives
inside the characters (visors, eye glints, highlights) and causes fringe;
magenta doesn't. Key it out with the chrominance matting pipeline
(`~/workspace/light-show/magenta-matte/magenta_matte.py`, ported from
gykim80/perfectpixel-studio's `chroma.go`, MIT): YCbCr chrominance-only
distance, corner-histogram key detection, Hermite smoothstep soft alpha,
chroma-space despill, border flood-fill. Validated 2026-10-03 on a Linka
trial: 0.0000 magenta residue, no halo on dark composite. We skip their
pixel-art quantization — our output stays smooth high-res, never 8-bit.

Prompt pattern (via `media.generate_image`):

```
<Character>: <age/appearance lock>. <ear/eye locks if applicable>.
12-frame idle animation sequence in a horizontal strip: the SAME character
in ONE consistent pose — <discipline pose>.
Across the 12 frames she breathes smoothly: chest rises and falls gradually,
shoulders shift subtly, weight rocks gently between feet, <hair/accessory>
sways, hands make tiny adjustments to <tool>.
This is a breathing idle loop, NOT different actions — same pose, same tools,
same <prop>, only the subtle motion of a living person standing and breathing.
< pupil lock >. Consistent character design across all 12 frames, full-body,
detailed anime style, SOLID FLAT MAGENTA (#FF00FF) background, no gradient, no shading in the background.
```

Reference images:
- Séraphine: `workspace/user/files/2393_0_pjx1.webp`
- Ondine: `workspace/user/files/2388_0_tljz.webp`
- Linka: `workspace/user/files/2404_12_neyd.webp`
- Lattice: use her latest keeper from `~/workspace/wave2-drafts/`

Output to `~/workspace/wave2-drafts/` with name `<char>_idle_12frame`.

The prompt pattern above is the breathing baseline. Production strips
under the 2026-10-06 standard use the method in §2b instead — the
staging record for the program is
`~/workspace/light-show-readme-idles/README.md` (per-character
sections, gate numbers, and every failure's cause).

## 2b. Production strips — story arcs, two halves, gates (2026-10-06)

**Script a story arc, beat by beat.** Each strip is the character's
job in miniature, readable from the frozen row alone:

- Ondine: test the tone with headphones/mic → validate it (two beats).
- Linka: phone shows poor Wi-Fi → booster raised into the air → screen
  bars filling progressively → final pose happy, signal validated.
- Lattice: seat the RJ45 plug → crimper squeeze → lift and inspect the
  finished end at chest height → settle.

Close the loop: the first and last frames are the SAME held pose and
prop state — name that explicitly in the prompt ("frame 1 and frame 12
are the same … pose"). "Amplitude" (head travel, arm arcs) lives
INSIDE the pose family: feet planted, figure standing; overshoot
wording ("generous arc", "travels up beside her head") produces
crouches, jumps, and dance steps — the generator leaves the idle.

**Expression journey.** Faces need distinct states across the frames
(rest → attentive → concentration → release → satisfied), varied by
*expression*, inside the character's directed register (Lattice:
soft and warm, NOT beaming). Range comes from variety, not amplitude.
Watch for eyes-closed drift in downcast/inspection frames (reject or
disclose) and keep register locks verbatim in every call.

**Two-halves method (count control).** Full-strip generations have
unstable figure counts (10, 13, ~18 observed against a 12 spec;
wording does not converge it). Generate **6 + 6** and concatenate:
verify each half's count by connected components (exactly 6 figures,
1 component each), height-normalize the halves to each other (figure
pixels byte-identical through normalization), then assemble. Keep a
passing half byte-verbatim when the other half fails.

**Snapshot lessons (learned the expensive way):**

- **Never use another character's strip as a layout template.** The
  generator steals the DESIGN, not the layout — one attempt shipped
  the template character's hair in a panel.
- **A resumed snapshot bundles content + layout.** Edit wording
  cannot renegotiate a bad composition inside a resume chain
  (merged figure groups, seams, clipped boots all survive). When
  layout is the defect: regenerate fresh.
- **Resume-chain gesture bleed:** half B chained from half A
  re-imports half A's signature gesture (a listening pose inside the
  validation beat). Generate each half **fresh from the anchor**,
  script-locked to its own beat (hands pinned in wording).
- **Anchors resolve reference conflicts.** When portrait and sheet
  disagree on a trait (Ondine's braids: two front falls vs one rear
  fall), generation follows the sheet — pre-compose ONE full-body
  anchor embodying the governing ruling and generate from it alone.

**Prop persistence wording.** Held props vanish at rest/closure
frames. Counters, in order: (1) name the prop positively in every
frame's terms, including frame 1 and the closure frames; (2) the
loop-closure sentence — *"frame 1 and frame 12 are the same pose:
neither arm ever hangs relaxed or empty in any frame"*; (3) fold the
fix INTO the proven prompt paragraph as a sentence — appending a new
paragraph, or restructuring a working prompt, regresses whatever the
old paragraph had solved (the wording-seesaw failure). Solved
sentences are preserved verbatim in the work dir
(e.g. `work/linka_round5_prompts.txt`). Linka's phone sentence, which
finally held the phone in all 12 figures:
*"smartphone held slightly forward at waist height in her left hand,
clearly visible against her black pants."*

**Wording traps:** never name "breathing" in a strip prompt — the
generator draws visible puff clouds at the face. Never attach a
reference containing a trait you plan to ban (a boom mic sat unnoticed
in sheet frame 0 for two rounds) — zoom-audit anchors first, and if
the trait is later ruled canonical kit, strike the invented rule
instead of fighting the model.

**Gates (in order; a fail stops the round):**

1. **Strip-read** of the frozen row + **loop-read** of the assembled
   GIF at deployment size (144×288) — PRIMARY. Pose variety, story
   beats, expression journey, loop closure, one facing direction.
   Diff metrics (% px changing, in the reference band) are a sanity
   floor only: diffuse micro-drift scores in-band while nothing
   travels — metrics measure shimmer, not motion.
2. **Component audit:** exactly 12 figures ×1 component; per-figure
   2× crops for eyes/props/braids; seam diff between halves in family
   with the row's other steps.
3. **Cleanliness:** no residue/speckle (deterministic repair beats
   regeneration — see character-art-production
   `references/06-deterministic-repairs.md`).

**Refusals:** the media service sometimes refuses a generation call
outright. Report it plainly; do not retry in-session in any reworded
form; archive the exact prompt and retry verbatim in a later round.

## 3. Split and assemble

> **Split caveat (2026-10-06):** the equal-window split below is valid
> ONLY for grid-exact strips (figures placed on an exact 12-part grid,
> e.g. programmatic/Phase-2 assembly). Generated strips place figures
> irregularly — equal windows slice through figures and the assembled
> GIF "side-scrolls" (the 2026-10-04 wrong-strip incident's root
> cause). For generated strips, split on **content-group midpoints**:
> find figure components, cut in the empty channels between groups,
> then trim/scale/baseline-align each figure (scale to 270 px tall,
> feet baseline y=283 at 144×288) before assembling at 200 ms.

```python
from PIL import Image
strip = Image.open("<strip>.webp").convert("RGBA")
sw, sh = strip.size
fw = sw // 12  # frame width
frames = []
for i in range(12):
    f = strip.crop((i*fw, 0, (i+1)*fw, sh))
    # Clean transparency (kills edge traces)
    d = list(f.getdata())
    f.putdata([(0,0,0,0) if px[3] < 16 else (*px[:3], 255) for px in d])
    # Trim to content, scale to fit 144x288, center on canvas
    bbox = f.getbbox()
    t = f.crop(bbox)
    tw, th = t.size
    s = min(144/tw, 288/th)
    nw, nh = int(tw*s), int(th*s)
    r = t.resize((nw, nh), Image.LANCZOS)
    c = Image.new("RGBA", (144, 288), (0,0,0,0))
    c.paste(r, ((144-nw)//2, (288-nh)//2), r)
    frames.append(c)
frames[0].save("<char>_idle_12f.gif", save_all=True,
               append_images=frames[1:], duration=200, loop=0, disposal=2)
```

- **200ms per frame** = ~2.4s loop, natural breathing pace.
- **144×288 output** matches the README table. All four must be identical size.
- The trim-and-center step is what fixes size inconsistencies — characters
  occupy different amounts of their raw frames.

## 4. Deploy

```bash
# Copy to primo
scp <char>_idle_12f.gif primo:.../assets/art/companions/<char>_animated_mature.gif
# On primo: update legacy name too
cp <char>_animated_mature.gif <char>_animated.gif
```

## 5. Present for review

Show strips phone-readable (one image per line, `sandbox://` URLs) as
they're generated — AND the assembled GIF: since 2026-10-06 the final
judgment happens on the assembled GIFs at table size (the loop-read
gate, §2b). A strip that reads well frozen can still fail as a loop.

## Lessons (2026-10-02)

- 4 frames = choppy, 8 = smooth, 12 = buttery. 12 is the standard now.
- "Different actions per frame" is a tutorial, not an idle. One pose.
- Linka drifts young/elven without explicit locks every generation.
- Ondine drifts to heart pupils without an explicit normal-pupil lock.
- Lattice's crimper must visibly clamp the connector; strip the cable END.

## Lessons (2026-10-06, strip program — full record in the staging README)

- The bar moved: posture AND expression must visibly change; looped
  stills with micro-shimmer fail even when perfectly clean.
- Story arcs beat breathing as the strip script; amplitude stays
  inside the pose family (feet planted, standing).
- Two halves (6+6) is the only reliable route to exactly 12 figures.
- Resume chains carry layout and gestures with the content — fresh
  halves from the anchor for composition or beat defects.
- Never another character's strip as a reference (design theft).
- Prop loss happens at rest/closure frames; loop-closure wording and
  verbatim solved sentences are the fix — never restructure a prompt
  that has solved its half of the seesaw.
- The reviewer verifies passes personally (loop-read at 144×288)
  before relaying them; an agent's PASS is a claim, not a result.
- Service refusals: report plainly, never prompt-game, retry verbatim
  in a later round.
## Available connectors

Use `muse.connector_search` to find the current connector docs before following
recovered instructions.
