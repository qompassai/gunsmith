---
name: local-art-direction-loop
description: >-
  Iteratively art-direct AI-generated artwork to a keeper: establish style-authority references, chain focused edits from the last accepted version (primo-local Qwen edit route by default; media.generate_image snapshot resumption when the hosted route is used), keep a recorded keeper chain (path + snapshot ID + SHA-256), and present every version phone-readable. Trigger when the Owner asks to create, refine, or iterate on title art, key art, or any generated image.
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


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-art-direction-loop/SKILL.md (~2706 est. tokens)
- references/local-route-rubric.md — 4998 bytes
- skill.yaml — 587 bytes
