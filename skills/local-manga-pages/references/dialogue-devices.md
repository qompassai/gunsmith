# Dialogue devices — corpus-censused vocabulary for page scripting

Source: the DIALOGUE.md records of the two estate corpora — doujin
(`~/workspace/hypnosis-doujin-corpus-20261027/corpus/<slug>/DIALOGUE.md`,
60 works) and video
(`~/workspace/hypnosis-video-corpus-20261128/corpus/<slug>/DIALOGUE.md`,
37 works) — censused mechanically 2026-11-29 (census + mapping:
`~/workspace/dialogue-consumer-20261129/REPORT.md`). Devices are
described generically; corpus text is never reproduced here, and the
corpus files themselves stay in the corpus trees. Provenance slugs
below are attestation examples from the census, not an exhaustive
list.

## How to use this file

At the script step (SKILL.md Workflow 1) and the spec step
(Workflow 2), when a page's genre matches a censused work, read that
work's DIALOGUE.md for its device mix and script the page against
the vocabulary below. The pipeline already renders every channel
named here (lettering v2 balloon types: `speech`, `thought`,
`narration`, `internal`, `shout`, `sfx`); this file is the
authoring-side vocabulary the census adds.

## Lane-neutral devices

- **Named attribution (D1).** Every spoken line belongs to a named
  speaker; in the spec, every balloon's `tail_to` is that speaker.
  An unattributed line is an authoring error. Census: 59/60 doujin
  works transcribe with per-line name labels (1,379 label lines).
  Provenance: `my-personal-big-breasted-masturbation-maid`,
  `shimada-style-vs-nishizumi-style`.
- **Attribution honesty (D8).** Where a work's speaker is genuinely
  ambiguous, the census marks it (`[speaker uncertain]`,
  `[inferred]`) instead of guessing. Page-side analogue: if a
  script line's speaker is undecided, that is a script defect to
  resolve before spec, never a coin-flip at lettering time.
- **Interiority channel (D2).** Thought/internal lines are a
  distinct channel from speech — `thought` (scalloped, dotted
  trail) or `internal` balloons, never plain speech ellipses.
  Census: 49/60 doujin works mark interiority lines (`[thought]`
  396, `[internal]` 219 markers). Provenance: `bride-manya-fps`,
  `golden-wolf-luna-humiliating-pro-wresting-1`.
- **Narration channel (D3).** Narration/caption text rides
  `narration` boxes, visually and structurally separate from any
  character's speech. Census: narration attested 47/60 doujin,
  15/37 video works. Provenance:
  `a-story-about-turning-my-big-titted-boss-into-a-female-onahole`;
  video: `ano-danchi-no-tsuma-tachi-wa-1`.
- **SFX layer (D4).** Sound effects are lettering, planned in the
  script alongside dialogue, not discovered at composition.
  Census: 54/60 doujin works. Provenance:
  `a-wife-having-hypno-sex-in-front-of-her-husband`.
- **Silent-page economy (D5).** Whole pages with no or almost no
  dialogue are a pacing device, planned per sequence (the census
  records them per work as a standing section). Script them
  deliberately — a silent page after dense pages lands differently
  than an accidentally empty one. Census: 56/60 doujin works carry
  the no-dialogue census. Provenance: standing §6 of the doujin
  extraction format.
- **Repetition structure (D6/V3).** A line or phrase repeated
  verbatim across a scene is a structure, not a redundancy: script
  the repeats explicitly, at planned intervals. Census: "repeated"
  attested 40/60 doujin, 18/37 video works. Provenance:
  `demon-swordswoman-celestia`; video: `ano-danchi-no-tsuma-tachi-wa-1`.
- **Escalation structure (D7).** Across a scene, delivery register
  builds — fragmentation increases, volume/register shifts
  (`shout` balloons), lines shorten. Script the build as a gradient
  with a named peak panel. Census: escalation attested 8/60 doujin
  works (prose-level attestation; the weakest count in the census —
  treat as a real but less-uniform device). Provenance:
  `married-woman-brainwashing-incense`,
  `naive-delinquent-succubus-marsha-chan`.
- **Delivery-mode register (D10).** Fragmented, whispered, shouted,
  or stuttered delivery is register signal, carried by balloon type
  and lettering, not by rewriting the line. Census: fragment 12/60,
  shout 14/60 doujin works. Provenance: `kafka` (fragmentation),
  `heavenly-bride` (shout).
- **Colour-coded speaker attribution (D9).** Balloon/text colour
  keyed per speaker so attribution survives crowded pages.
  **Status: crossed to SFW by Owner ruling 2026-11-28 and treated
  as landed estate practice — not a new device from this census.**
  Census: colour in attribution context attested 15/60 doujin
  works. Note the pipeline's B&W tone doctrine still binds: in B&W
  mode the colour key is a spec-level annotation, not a render
  change, unless the page is a colour page.

## NSFW-lane devices — scope wall

**Scope wall: the devices in this section are NTRanch / adult-lane
only** (the face-states scope-wall precedent). They are vocabulary
for in-lane page work; they never appear in SFW page specs, and no
worked example from the corpora is reproduced here or anywhere
outside the corpus trees.

- **Trigger phrasing (D11a).** A short fixed phrase, established
  early, whose later repetition marks a state change; the craft is
  in the establishment/repetition placement, not the wording.
  Census: trigger attested 5/60 doujin works. Provenance:
  `hitozuma-hypnotherapy`,
  `golden-wolf-luna-humiliating-pro-wresting-1`.
- **Echo-back (D11b).** One speaker repeats another's words back,
  verbatim or near-verbatim, as the scene's turn. Census: echo
  attested 3/60. Provenance: `married-demon-sealer-leilan`,
  `i-command-my-sons-rebellious-wife`.
- **Countdown/ritual counting (D11c).** Counting aloud as a scene's
  metronome. Census: 1/60 — a rare device; recorded for
  completeness, not recommended as a default.
