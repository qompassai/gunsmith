# Learning Record Format

Learning records live in `./records/` inside the topic's learning
workspace and use sequential numbering: `0001-slug.md`, `0002-slug.md`,
etc. Create the directory lazily — only when the first record is
written.

They are the teaching equivalent of decision records: they capture
non-obvious lessons, key insights, and stated prior knowledge that
steer future sessions. They are how the zone of proximal development
is calculated — a session that cannot point at the records is guessing
at the learner's floor.

Adapted from the format in Matt Pocock's `teach` skill (see
`ATTRIBUTION.md` in this directory).

## Template

```md
# {Short title of what was learned or established}

**Date:** {YYYY-MM-DD}
**Status:** active

{1-3 sentences: what was learned (or what prior knowledge was
established), and why it matters for future sessions.}
```

That is the whole format. A learning record can be a single paragraph.
The value is recording _that_ this is now known and _why_ it changes
what to teach next — not in filling out sections.

## Optional sections

Only include these when they add genuine value. Most records won't
need them.

- **Status** — `active | superseded by 000N`. Use when an earlier
  understanding turns out to be wrong and is replaced.
- **Evidence** — how the Owner demonstrated the understanding (a question
  answered at mechanism level, an exercise completed, prior
  experience cited). Worth including when the claim might be
  revisited — and the estate default is to include it whenever the
  record sets a new floor.
- **Implications** — what this unlocks or rules out for future
  sessions. Worth recording when non-obvious.
- **Replaces** — what this understanding corrected. A misconception
  corrected is recorded as a new record that supersedes the record
  (or mission statement) that carried the wrong model; name both.

## Numbering

Scan `./records/` for the highest existing number and increment by
one. Numbers are never reused, even for superseded records.

## When to write a learning record

Write one when any of these is true:

1. **the Owner demonstrated genuine understanding of something
   non-trivial** — not exposure, but evidence he can use the concept
   correctly, at mechanism level. This sets a new floor.
2. **the Owner disclosed prior knowledge** — "I already know X." Record it
   so future sessions don't re-teach it, at the depth claimed.
3. **A misconception was corrected** — he previously believed
   something wrong and now sees why. These are high-value: they
   predict future stumbling blocks for related topics.
4. **The mission shifted in response to learning** — he discovered he
   cared about something different than he thought. Cross-link to
   `MISSION.md` and update it (with his confirmation).

### What does _not_ qualify

- Material that was merely covered. Coverage is not learning. Wait
  for evidence.
- Anything already captured tersely in `GLOSSARY.md` as a term
  definition. Don't duplicate.
- Session-by-session activity logs. Learning records are not a
  journal — they are decision-grade insights.

## Supersession

When a later record contradicts an earlier one (understanding deepened
or corrected), mark the old record `Status: superseded by 000N` rather
than deleting it, and write the new record with a **Replaces** note.
The history of how understanding evolved is itself useful signal —
this is the same discipline the estate applies to decisions, applied
to knowledge.
