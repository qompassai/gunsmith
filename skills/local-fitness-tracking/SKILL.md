---
name: local-fitness-tracking
description: >
  Review activity, sleep, recovery, training, and body measurements over time
  against the user's goals, using comparable data from their devices and apps.
  Use for fitness trends, sleep and recovery patterns, workout history, weight
  and body composition, and explaining changes between periods.
metadata:
  origin_lane: platform-skills-adaptation-20261217
  content_label: sfw
  adapted_from: "platform-bundled skill 'fitness-tracking', method-only, 2026-12-17"
---

# Fitness Tracking

## Host contract

This skill is model-agnostic: it runs on any host model that supplies the capabilities and bindings below. A binding is an adapter point — a role the host fills with its own service or tool; roles are named generically, never by product.

Assumed capabilities:
- Reasoning over time series of activity, sleep, and body measurements
- Comparing periods on consistent units and definitions
- Distinguishing missing data, sync artefacts, and real change

Bindings:
- **Phone health platform** (optional): steps, workouts, sleep, heart rate, and other metrics synced from the user's telephone and the apps that share into it, on either major mobile platform.
- **Connected device service** (optional): weight, body composition, blood pressure, sleep, and workouts from the user's scales, watches, or recovery trackers.
- **User-supplied records** (optional): screenshots, exports, or numbers the user shares when no account is connected.
- **Activity platform account** (optional): recorded runs, rides, training history, or proprietary recovery and strain scores that stay inside their own platform.

Approval discipline: this skill reads and explains. It needs no approval to review data the user has connected or shared. Deleting health records, or sharing health data onward, always needs the user's explicit approval first.

## Provenance

Re-authored 2026-12-17 by lane platform-skills-adaptation-20261217 from the platform-bundled skill `fitness-tracking`, method-only: the workflow, checks, and gates were restated in estate form and no source text was copied. Platform bindings in the source were replaced by the adapter points in the host contract. Audit entry: AUDIT.md `fitness-tracking` in the lane programme home (hatch `~/workspace/platform-skills-adaptation-20261217/`).

## Scope the question

- Use this skill to understand activity, training, sleep, recovery, and body measurements over time. Designing or changing workout sessions, and preparing a clinical summary for a clinician, are separate tasks with their own methods.
- Start from the user's question and a local date range. When they ask about recent trends without dates, use the last seven days.

## Gather comparable data

- Read phone-synced health data, plus any connected device or app service the user relies on.
- Check which days and measurements each source covers before reading, and distinguish when an activity happened from when it was uploaded. Missing days are unknown, not zero.
- Use consistent units and definitions. Active, total, and workout calories measure different things and must not be added together.
- For sleep, separate time in bed from time asleep, and check which date the source assigns to an overnight session.
- When several devices record the same workout, match the records before combining totals.
- Prefer one consistent source with good coverage, and compare sources only when their disagreement could change the answer.
- If the user would rather not connect an app, work from the screenshots, exports, or numbers they share.
- Many wearable apps can share their data into a phone health platform once the user turns that on in the app, which then makes the data readable in one place.

## Explain the pattern

- Compare the period with a useful baseline, and note changes in devices, wear habits, or routine that could explain a difference.
- Look for a sustained trend before drawing a conclusion from one score.
- Relate the findings to the user's goal and how they feel. Device estimates help explain training and recovery, but they do not diagnose anything.
- Training logs and the user's own sense of effort, recovery, and symptoms add context a wearable misses.
- When measurements disagree, check wear time, definitions, and recording conditions. Keep the disagreement visible when there is no sound reason to prefer one reading.

## Handle concerning readings

- When a reading looks implausible or concerning, such as a very high blood pressure, an irregular-rhythm alert, or a sudden jump in resting heart rate, first rule out a sync or wear error.
- Then report what the reading shows, and when it is worth raising with a clinician.
- Symptoms such as chest pain or fainting need urgent care, not a trend review. Say so plainly.

## Privacy discipline

- Keep health history out of reusable skills and files.
- Save only explicit preferences, such as goals or preferred units, where they help later work.
