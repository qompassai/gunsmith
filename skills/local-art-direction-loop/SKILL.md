---
name: local-art-direction-loop
description: >-
  Iteratively art-direct AI-generated artwork to a keeper: establish style-authority references, chain focused edits from the last accepted version (primo-local Qwen edit route by default; media.generate_image snapshot resumption when the hosted route is used), keep a recorded keeper chain (path + snapshot ID + SHA-256), and present every version phone-readable. Trigger when the Owner asks to create, refine, or iterate on title art, key art, or any generated image.
metadata:
  content_label: sfw
---

# Art-Direction Loop

Turn a vague "make me title art" into a converged keeper through tight,
recorded iteration. The loop exists because unguided regeneration drifts:
every edit must chain from the last accepted snapshot, change one thing,
and be recorded — otherwise you redo rejected experiments forever.

Plain-English version: you agree on the style first, then make one small
change at a time, keep a written record of every version that worked, show
each one so it reads on a phone, and stop when the user says keeper.

## Route of record for edits (promoted 2026-12-03, G-1 cure)

Still **edit/conditioning** on an existing canvas runs on primo, not on a
hosted API: the local Qwen instruction-edit route
(`~/.local/share/primo-local-edit-route/edit-local.py`,
faithful config; record + D-1461 provenance:
`~/workspace/primo-local-edit-route-20261127/`). This is the self-
sufficiency doctrine applied (the Owner, 2026-12-03): a capability that
exists only behind a paid API does not count as had, and paid routes
are never load-bearing. The hosted `media.generate_image` edit route is
demoted to **optional accelerant / fallback** — usable when primo is
unreachable or for a deliberate comparison strike, never the default;
a lane that uses it says so in its record, with the reason. Origination
(txt2img) is unchanged: wai on primo (D-1525).

Chaining on the local route is by **file path + SHA-256**: the keeper
chain (§3) records the local output's path and hash, and the next edit
takes that file as its canvas. There are no snapshot IDs on this route;
the `snapshot_id` fields below apply only when the hosted route was
actually used. Licence fence: the local stack is Qwen Research License
— internal / non-commercial use only; nothing produced through it is
shipped or monetised.

## 1. Establish style authority first

Before generating anything, collect the reference images that define the
look (user-supplied art, prior keepers, style refs). Record for each:

- File path
- `snapshot_id` (if it came from `media.generate_image`)
- SHA-256 hash (so a later session can verify it is the same bytes)

These references outrank your taste. When an edit drifts from them, the
references win.

**Keeper-portrait governance (2026-12-01).** For character
work, this authority model sits under KEEPER-PORTRAIT
GOVERNANCE (the Owner, 2026-12-01): the keeper portrait is the
governing canon source for characteristics built into
specs of record. Pin measurements remain artefact
evidence; where a reference or pin conflicts with the
keeper portrait, the conflict is reported and the
portrait governs the canon entry. A user-supplied
reference that conflicts with a character's keeper
portrait does not outrank it. (Added 2026-12-01, U-MEDIA,
per A-MEDIA D-B2.)

### Descriptor axes for the authority record

Path + hash says *which* references govern; it doesn't say *what
look* they define. When recording style authority, also record
descriptors on five axes, using the vocabulary mined from the
doujin corpus's per-work STYLE.md records (60 works, census
2026-11-29: `~/workspace/doujin-style-consumer-20261129/REPORT.md`;
works cited by slug under
`~/workspace/hypnosis-doujin-corpus-20261027/corpus/`). A named
descriptor can be targeted or avoided in an edit prompt; an
unnamed one drifts.

- **Line** — *clean line* (the corpus default) / *pencil-soft
  line* (pencil-tool main lines aiming for a soft impression;
  thin evidence, one fully-described work) / *heavy-black pen*
  (finely shadowed pen, heavy black shading; 5/60).
- **Shading** — *screentone-regional* (tone in regions, skin
  flat; 29/60 monochrome works) / *flat colour + soft shading*
  (10/60) / *cel + airbrushed blush* (4/60) / *glossy highlight*
  (glossy skin/fluid highlights; 4/60). Blush/sweat/tear
  detailing is a near-universal accent in the corpus (22/60).
- **Palette** — *monochrome + cover-colour reservation* (colour
  spent only on covers; 11/60) / *full colour* (18/60) /
  *speaker colour channels* (colour assigned per speaker or
  state as an attribution device; 19/60 — full treatment in
  `local-manga-pages`).
- **Composition** — *panelled grid* (31/60) / *splash-dominant*
  (large central splash + small satellites + bottom strip;
  13/60) / *full-bleed single* (28/60) / *composite collage*
  (panel-less sub-scene collage; a CG-set form, and a named
  avoid for composed pages).
- **Atmosphere** — the corpus under-records this axis (1/60
  describe mood directly); attested terms are *sparkle/glow*
  (pink sparkle grounds, glow effects; 3/60) and *constant
  minimal background* (one minimally detailed setting held
  unchanged across a set; 4/60). Treat atmosphere descriptors
  as provisional until a reference set supplies its own.

## 2. Iterate with snapshot chaining

- Every edit chains from the last **accepted** version — never from a
  rejected one. On the local route of record (above) that means passing
  the accepted file as the next canvas; on the hosted route, when it is
  used, it means `resume_from_snapshot_id` pointing at the last accepted
  snapshot.
- **Exception — fresh-generation rounds (Owner-approved,
  Piper, 2026-11-01).** For a fresh round of new-character
  candidates, generate fresh per candidate with **no
  snapshot resumption** from prior-round images; the
  designs are carried by the written SHOULD text spec
  instead. Practice of record: the Piper fresh set,
  2026-11-01 (`~/memory/2026-11-01.md`) — a deliberate,
  Owner-approved refusal of resumption for fresh rounds.
  The chaining rule above governs edits *within* a round
  and keeper iteration; it does not forbid a fresh round.
  (Exception added 2026-12-01, U-MEDIA, per A-MEDIA D-B1;
  supersedes the absolute form of the rule.)
- **One focused change per edit.** "Make the streams terminate at the
  frame corners" is one change; "…and also change the sky" is two — split
  them. Single-change edits are reviewable; multi-change edits are not.
- Name each generation (`name` param) for the change it makes, and save
  under `~/workspace/<topic>/`.

## 3. Keep the keeper chain

Every accepted version gets one line in your notes (and in the final
report):

```
<file path> | snapshot <id> | SHA-256 <hash> | what changed
```

The latest keeper is the only resume point. Rejected versions are kept on
disk but never resumed from.

## 4. Present phone-readable

The Owner reviews on his phone. Every version is shown inline (sandbox link)
with a one-line note of what changed — no walls of text between him and
the image.

## 5. Convergence rules (learned the hard way)

- **Lock typography/logo before composition.** Typeface and logo treatment
  settle first; background and effects iterate around them.
- **Effects terminate at frame boundaries.** Beams, streams, and circuit
  traces plug into the logo's frame and stop there — nothing crosses into
  the title interior. The title area stays clean and dark so the lettering
  reads at a glance.
- **Character consistency is a contract.** Once the user approves a detail
  (a hairstyle, an outfit, a palette), every subsequent edit preserves it —
  restate it in each prompt.
- **Density vs. readability is the eternal tradeoff.** When the user asks
  for more density, add it *around* the focal elements, never *through*
  them.
- **Report misses honestly.** If the edit did not do what was asked (e.g.
  traces still cross the letters), say so, show it, and run a corrective
  pass — never present a miss as a hit.

## 6. Rejected experiments

Note each rejection briefly — what was tried, why it was rejected — so a
later session does not re-propose it. Example: "fiber-orb moon replacement
— rejected, read as a sci-fi planet, not telecom"; "glass-prism moon —
rejected, spectrum beams washed across the title."

## 7. Never touch a repo

Artwork deliverables live in `~/workspace/<topic>/` only. Promoting art
into a game repo (or committing/pushing it) needs its own explicit
authorization — it is never part of this loop.

## 8. When the failure is consistency, not composition

Some title-art failures are not composition problems: the piece
keeps drifting from the established look or subject across
otherwise sound iterations. Work those on the escalation ladder
(full procedure: `local-character-art-production` reference 08):

- **Corrective lines first.** A short list of corrections for
  what this artwork's route repeatedly gets wrong, recorded with
  the style authority (§1) and admitted only when a line has
  fixed an observed, recorded failure — never a style
  re-description; the references carry the style.
- **Closest authority as the edit base.** When several style
  authorities could condition the edit, chain from the one
  closest to the target (subject pose/framing → viewpoint →
  lighting register), not from the most recent file. On
  single-canvas edits the accepted keeper remains the base; the
  closest-authority rule governs which *reference set* rides
  along.
- **Split the stages** when the subject holds alone but the
  composed piece breaks it: subject first on its own canvas,
  then composition — deterministic composite before a generative
  composition pass.
- **Route by capability class**, per
  [references/local-route-rubric.md](references/local-route-rubric.md):
  local routes are the routes of record; a hosted accelerant is
  a recorded exception, never the plan.

Character work proper (a cast, identity governance, face sets)
belongs to `local-character-art-production`; this section is the
ladder's title/key-art application only.

## Activation

A dedicated activation tool wraps this skill at load time. The
`<skill_content>` envelope is applied by the harness — it is never baked
into this file. The envelope's resource manifest is filled by the
harness at load time:

<skill_resources>
</skill_resources>

- **Dedup:** the harness tracks activated skills per session. If this skill
  is already in context, skip re-injection — never load it twice.
- **Subagent delegation:** not recommended. The loop is a tight
  user-feedback cycle; each iteration needs the user's eyes. Keep it in the
  main session.
## Available connectors

Use `muse.connector_search` to find the current connector docs before following
recovered instructions.
