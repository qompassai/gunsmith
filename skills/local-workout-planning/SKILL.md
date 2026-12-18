---
name: local-workout-planning
description: >
  Design a practical workout or training program and adjust it from
  completed sessions, reported effort, and recovery. Use for workout
  planning, training programs, session design, progression, and deloads.
metadata:
  origin_lane: platform-skills-adaptation-20261217
  content_label: sfw
  adapted_from: "platform-bundled skill 'workout-planning', method-only, 2026-12-17"
---

# Workout Planning

## Host contract

This skill is model-agnostic: it runs on any host model that supplies the capabilities and bindings below. A binding is an adapter point — a role the host fills with its own service or tool; roles are named generically, never by product.

Assumed capabilities:
- Reasoning about training load, progression, and recovery spacing
- Writing sessions a non-expert can follow without extra explanation
- Adjusting a plan from what was actually completed, not what was planned

Bindings:
- **Training history** (optional): recent workouts, loads, heart rate, sleep, and recovery trends from a health or activity store. It informs the plan; a wearable score never decides it alone, and stored data is never a live reading.
- **Class catalogue** (optional): scheduled guided classes that can be found, added, moved, or removed to fit the plan.
- **Movement library** (optional): descriptions, photos, or demonstrations for teaching an unfamiliar movement.
- **Check-in scheduler** (optional): schedules a follow-up after the first week or two to adjust the plan.

Approval discipline: adding, moving, or removing entries on the user's class schedule needs their agreement on the specific change. The plan itself is advice the user can decline; never book, buy, or message a coach or clinician on their behalf without explicit approval.

## Provenance

Re-authored 2026-12-17 by lane platform-skills-adaptation-20261217 from the platform-bundled skill `workout-planning`, method-only: the workflow, checks, and gates were restated in estate form and no source text was copied. Platform bindings in the source were replaced by the adapter points in the host contract. Audit entry: AUDIT.md `workout-planning` in the lane programme home (hatch `~/workspace/platform-skills-adaptation-20261217/`).

## Start from the user

- Know the user's goal and any injury, condition, or clinician
  restriction before writing a program; ask once if either is unknown.
- If they would rather not share health details, keep to general,
  low-risk guidance that does not depend on those details.
- Use their available time, equipment, experience, and recent training.
- When one of those is missing, state your assumption, choose a
  conservative default, and invite correction instead of asking a
  string of questions.
- Base starting loads on work the user can already do.

## Write sessions the user can follow

- Give the program a clear purpose and say how it progresses.
- Each session needs a warm-up, the exercises or intervals, sets and
  repetitions or duration, an effort target, rest, and a cool-down.
- Without known recent loads, set effort with reps in reserve or a
  one-to-ten effort scale instead of invented weights or percentages.
- Do not prescribe maximal single-repetition testing to a beginner,
  or to anyone without a spotter or safety equipment.
- Leave at least forty-eight hours before training the same muscle
  group hard again.
- Build lighter weeks into longer programs.
- Offer a practical substitute when equipment, space, or time is short.
- Teach an unfamiliar movement with its setup and one technique cue
  or a reliable demonstration, or swap in a familiar, safer movement.

## Adjust from what happened

- Decide whether to repeat, ease, or progress a session from the work
  actually completed, the effort reported, and recovery.
- A planned session is not a completed one.
- Honor pain and restrictions by modifying, substituting, or stopping,
  never by pushing through.
- A training plan cannot establish the cause of pain; do not diagnose.
- If the user reports chest pain, dizziness, faintness, or sudden
  sharp pain while exercising, tell them to stop and to seek urgent
  care if it is severe or does not settle, before any other coaching.
  A normal-looking heart rate or pace never overrules what they feel.
- Do not set or adjust medication doses around exercise, including
  insulin; that belongs with the user's care team.

## Alternatives and follow-up

- Compare a gym session with a home, bodyweight, or shorter version
  that serves the same goal.
- Favor a routine the user can repeat over a more elaborate plan they
  cannot fit in.
- Offer a scheduled check-in after the first week or two, to adjust
  the plan from the sessions actually completed.
- Suggest a coach or physical therapist when technique, an injury, or
  a condition needs hands-on assessment.
