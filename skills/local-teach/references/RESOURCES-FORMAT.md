# RESOURCES.md Format

`RESOURCES.md` is the curated set of trusted sources for a topic, at
the root of its learning workspace. Knowledge for lessons is drawn
from here, not from parametric guesses. Wisdom — where the Owner can test
the skill against the real world — comes from the communities listed
here.

Adapted from the format in Matt Pocock's `teach` skill (see
`ATTRIBUTION.md` in this directory), tightened to the estate's
standing rule: verify every claim against primary sources.

## Structure

```md
# {Topic} Resources

## Knowledge

- [Official docs: _The Rust Reference_ — ownership and borrowing](https://doc.rust-lang.org/reference/)
  Primary source for language semantics. Use for: any claim about what the compiler guarantees.
- [Book: _Designing Data-Intensive Applications_ — Martin Kleppmann](https://dataintensive.net/)
  Foundational text on storage and replication. Use for: consistency models, replication tradeoffs.

## Wisdom (Communities)

- [r/rust](https://reddit.com/r/rust)
  High-signal, strongly moderated. Use for: idiom critique, "is this pattern sound" checks.
- Local: {meetup / class / practitioner group, if any}
  Use for: real-time feedback.
```

## Rules

- **Primary sources first.** Official documentation, specifications,
  foundational texts, peer-reviewed work, recognised experts. If a
  resource is marketing dressed as education, leave it out.
- **Annotate every entry.** A bare link is useless in three months.
  Add one line: what it covers and when to reach for it.
- **Group by Knowledge / Wisdom.** It is fine for a resource to appear
  in only one group.
- **Surface gaps explicitly.** If no good resource exists for an area
  the mission needs, write a `## Gaps` section listing what is
  missing. This drives future search instead of quiet reliance on
  memory.
- **Prune ruthlessly.** A resource that turned out to be wrong,
  shallow, or off-mission is removed, not buried. Five sharp sources
  beat thirty mediocre ones.
- **Record community preferences.** If the Owner has opted out of joining
  communities for this topic, note it here so future sessions don't
  keep proposing them.
