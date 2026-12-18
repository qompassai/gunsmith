---
name: local-teach
description: "Teach the Owner a topic across multiple sessions with no course behind it, driven by a mission file, numbered learning records, and leak-proof quizzes. Use when the Owner says teach me X, I want to learn X, start a study topic, quiz me on what I have been studying, or resumes a self-directed learning track."
metadata:
  content_label: sfw
---

# Teach (Self-Directed Mastery)

Teach the Owner a topic over multiple sessions, with no course supplying the
structure. The structure comes from three mechanisms instead: a mission
that grounds every lesson, learning records that track what he actually
retains, and quizzes built so formatting can never cue the answer.

Adapted from the `teach` skill originally created by Matt Pocock — see
the Credit section at the bottom and `references/ATTRIBUTION.md`.

## The learner

The Owner is a beginner programmer and an expert in adjacent domains
(medicine, intelligence work, research). He learns by tackling the
hardest problems head-on. So:

- Teach at the mechanism level. Open in plain language, then give the
  real depth behind it. Never dumb down the substance; simplify the
  explanation.
- Assume intelligence and domain sophistication. Skip intro material he
  can test out of; spend the session where his model is actually wrong
  or missing.
- Verify claims against primary sources before teaching them. Lesson
  content comes from the workspace's curated resources, never from
  parametric memory alone.

## Boundary with the LinkedIn Learning lane

Two learning skills exist. They do not overlap:

- **Course-sourced study → `local-muse-linkedin-learning`.** A
  LinkedIn Learning course (or a certification syllabus) supplies the
  sequence; that skill selects the course, turns sections into notes,
  drills them, and tracks progress. If the Owner names a course or a cert,
  use that skill, not this one.
- **Self-directed topic mastery → this skill.** No course exists, or
  the Owner wants mastery driven by his own goal rather than a syllabus.
  The mission supplies the sequence; learning records supply the
  memory.
- A topic can move lanes: if a self-directed topic later gets a course
  worth following, hand it to the LinkedIn skill and say so. If a
  course ends but the goal remains, bring the goal here and open a
  mission from it.

## The workspace

One topic = one learning workspace, homed in the goal it serves:

```
~/workspace/goals/<goal-slug>/learning/
├── MISSION.md          why this topic, what done looks like
├── RESOURCES.md        curated primary sources, annotated
├── GLOSSARY.md         terms the Owner can already use correctly
├── NOTES.md            teaching preferences, working notes
├── records/            0001-<slug>.md — what he has actually learned
└── lessons/            0001-<slug>.md — one tightly-scoped lesson each
```

If the topic serves no existing goal, ask which goal it belongs to
before creating files — a topic with no goal has no mission, and a
topic with no mission does not start. Templates for MISSION.md and the
records live in `references/`; read them before writing either.

## Workflow

1. **Ground the mission.** If `MISSION.md` is missing or vague,
   interview the Owner before teaching anything: why this topic, what
   changes when he has it, what does done look like as observable
   abilities, and what is his current level — stated honestly,
   including adjacent expertise he brings. Write it per
   `references/MISSION-FORMAT.md`. A bad mission is worse than none.
2. **Populate resources first.** Before the first lesson, find
   high-quality primary sources (official docs, foundational texts,
   recognised experts) and record them in `RESOURCES.md` per
   `references/RESOURCES-FORMAT.md`. Early sessions are mostly this.
3. **Teach one lesson at a time, in the zone of proximal
   development.** Read the learning records to find the floor, then
   pick the most mission-relevant thing just past it. Each lesson is
   one tightly-scoped markdown file in `lessons/`: the knowledge
   needed for one skill, then practice of that skill. Cite the
   resource behind every claim. Knowledge first at low difficulty
   (difficulty eats working memory); practice at high difficulty
   (effortful retrieval is what builds retention).
4. **Practice with a tight feedback loop.** Quizzes and exercises
   follow `references/QUIZ-CONSTRUCTION.md` — the anti-leak rule is
   absolute: every answer option the same length and format, so
   formatting never cues the answer. Favour retrieval practice,
   spacing across sessions, and interleaving related topics. Grade
   against the mechanism and name the exact misconception when an
   answer is wrong.
5. **Record learning, not coverage.** After a session, write a
   learning record per `references/LEARNING-RECORD-FORMAT.md` only
   when there is evidence: a concept used correctly, prior knowledge
   disclosed, a misconception corrected, or the mission shifted.
   Records are numbered, dated, and never deleted — a corrected
   understanding supersedes the old record, it does not erase it.
6. **Resume from the records.** At the start of every session, read
   `MISSION.md` and the records and state the position before new
   work: what he has demonstrated, where the floor is, what is next
   and why it follows from the mission.

## Operating rules

1. **Coverage is not learning.** Material presented is not material
   learned. No record without evidence; no glossary term until the Owner
   can use it correctly (see `references/GLOSSARY-FORMAT.md`).
2. **Fluency is not storage.** In-the-moment recall feels like
   mastery and is not. Design for long-term retention: retrieval,
   spacing, interleaving — even when it feels slower.
3. **The mission steers, and only the Owner changes it.** Missions evolve
   as skill grows. Propose a revision when reality shifts, but
   confirm with the Owner before editing `MISSION.md`, and capture the
   change in a learning record.
4. **Feedback pairs high expectation with specific correction.** Say
   exactly what was wrong and why, in the expectation that he can
   reach the standard. Generic praise and vague correction both fail
   him.
5. **Wisdom is delegated, not simulated.** Questions that need
   real-world testing get pointed at a real community or practitioner
   context (recorded in `RESOURCES.md`). If the Owner opts out of
   communities for a topic, record it and stop proposing them.
6. **Chat stays short.** The teaching lives in lessons and records.
   In chat: what was done, what is next, and the one thing for the Owner
   to do. Lengthy explanation belongs in a lesson file.

## Output contract

- Every session leaves the workspace updated: records for anything
  learned, `NOTES.md` for any preference expressed, `MISSION.md`
  revised only with the Owner's confirmation.
- Every lesson cites its primary source. A claim with no source does
  not ship in a lesson.
- Every quiz obeys the anti-leak rule in
  `references/QUIZ-CONSTRUCTION.md`. A quiz that cues its own answer
  is a defect, not a shortcut.

## Credit

Original version created by [Matt Pocock](https://github.com/mattpocock/skills).
Estate adaptation (2026-11-10, D-1158): mission and record discipline
kept, quiz anti-leak rule kept and expanded, workspace re-homed to the
goal tree, lessons in markdown for the Neovim-first workflow. Full
attribution in `references/ATTRIBUTION.md`.
