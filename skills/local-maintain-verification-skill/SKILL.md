---
name: local-maintain-verification-skill
description: "Upkeep pass for an app verification skill and its feature map: read every mapped feature from source, drive every feature live at least once, then fix only proven drift in the skill, the map, or its harness. Use when asked to audit a verify skill, when an app changed after its feature map was written, or when a verify skill's steps stopped working."
license: MIT
metadata:
  content_label: sfw
---

# Maintain a Verification Skill

A feature map goes stale the moment the app changes. This is the upkeep
loop for a skill made with `local-create-verification-skill`, or any
skill with launch and drive sections and a feature map. The unit of
rigour is the feature: cover each one from source and live, without
proving every sentence.

## Outcomes

Report exactly one:

- **clean**: every feature got source and live coverage, and nothing
  needs to change.
- **changed**: proven corrections to the skill, the map, or the harness.
- **blocked**: coverage could not finish, or a proven fix could not be
  made safely. Say exactly what blocked it.

## Edit scope

Edit only the verification skill's own directory. When the map describes
behaviour the app no longer has, decide which it is: the map is stale
(fix the map) or the app regressed (report it, and leave the map alone).

## Pass

1. **Locate the target.** Several candidates: ask. None: stop and point
   at `local-create-verification-skill`.
2. **Check the index.** Compare the feature index with its sibling
   files. Fix missing, extra, duplicate, and dead entries.
3. **Read from source.** For each feature: how it works, where it
   starts in the code, likely drift with a `file:line`, and one live
   recipe. Scan recent commits for user-facing surfaces the map lacks;
   name a source path before calling one missing. Reading in parallel
   needs the user's go-ahead for subagents; otherwise read in sequence.
4. **Drive it live**, even when the source looks clean. Merge recipes
   into few app states and exercise every feature once. Hold three
   rules throughout:
   - Run the doctor before the first drive, on each fresh session, and
     after any failed drive. Where the doctor cannot see the fault,
     reset to a known state or relaunch.
   - Evidence survives every cleanup. Check it at its named location.
   - Nothing a drive started outlives its use. On a shared instance,
     clean up the residue, not the instance.
5. **Sort what you found.**
   - Wrong or missing description: fix the map.
   - The app works and the harness cannot drive it: fix the harness,
     then drive it live again before keeping the fix.
   - The app is broken: a product finding. Report it and keep it out of
     this change.
   - Not reachable: record `verified-unreachable` only with the concrete
     prerequisite and the route you tried. A prerequisite the map omits
     is itself drift.
6. **Finish.** Re-read each changed file. Tear down after the last
   drive, including the re-proofs. Leave the corrections as one reviewed
   change; committing and pushing follow the repo's and the Owner's rules.

A doctor failure caused by a stale skill is drift: fix it and retry once
before calling the pass blocked.

## Report

The outcome, features covered from source and live as two counts, each
unreachable feature with its prerequisite, each correction with its
evidence, and each product finding. Never fold a feature that was read
but not driven into the live count.

## Validation

- `bespoke skill-verify` and `bespoke adapt-verify` results are in the
  lane record named below.
- Not done: no agent has been observed with and without this skill, and
  no estate feature map exists yet to run it on. It is unrated under
  `local-skill-trust`.

## Provenance

Rewritten 2026-12-17 for the estate from `cursor/plugins`
(https://github.com/cursor/plugins),
`pstack/skills/maintain-verification-skill`, read at commit
21fd23b108e61ccfbc99f48a07a3168dbec8e052. MIT License, Copyright (c)
2026 Lauren Tan.
Lane record: `~/.local/share/claude/skills-deep-pass-20261217/RECORD.md`,
for the hatch record pstack-review-20261217.

Estate changes: parallel readers are opt-in, the automatic pull request
is replaced by a change left for review, and coverage is reported as two
counts.
