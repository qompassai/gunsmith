# GLOSSARY.md Format

`GLOSSARY.md` is the canonical language for a topic's learning
workspace, at its root. All lessons, exercises, and learning records
adhere to its terminology once a term lands here. Building it is
itself part of learning: compressing a concept into a tight definition
is evidence the learner understands it.

Adapted from the format in Matt Pocock's `teach` skill (see
`ATTRIBUTION.md` in this directory).

## Structure

```md
# {Topic} Glossary

{One or two sentence description of the topic this glossary covers.}

## Terms

**Borrow**:
A temporary reference to a value, granted under rules the compiler
checks at build time; many shared borrows or one exclusive borrow,
never both at once.
_Avoid_: Pointer, handle, access

**Move semantics**:
Ownership of a value transfers to the new binding; the old binding is
invalid afterward and the compiler enforces that.
_Avoid_: Copying, passing
```

## Rules

- **Add a term only when the Owner understands it.** The glossary is a
  record of compressed knowledge, not a dictionary he reads to learn.
  A concept just introduced waits here until he can use it correctly.
- **Be opinionated.** When several words exist for the same concept,
  pick the best one and list the rest as aliases to avoid. This is how
  language compresses.
- **Keep definitions tight.** One or two sentences. Define what the
  term IS, not what it does or how to do it.
- **Use the glossary's own terms inside definitions.** Once a term is
  in the glossary, prefer it everywhere — including inside other
  definitions. This is what makes complex terms easier to grasp later.
- **Group under subheadings** when natural clusters emerge. A flat
  list is fine when terms cohere.
- **Flag ambiguities explicitly.** If a term is used loosely in the
  wider field, note the resolution: "In this workspace, 'set' always
  means a working set — warm-ups are tracked separately."
- **Revise as understanding deepens.** A definition written in week
  one may be wrong by week six. Update in place; do not leave stale
  entries.
