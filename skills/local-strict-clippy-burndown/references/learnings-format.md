# The LEARNINGS format (estate capture standard)

A project's hard-won lessons, kept where the next session actually reads
them: one file, `LEARNINGS.md`, at the repo root (or the repo's docs root).
Adapted from the rust-ui/ui pattern; fits alongside the estate's existing
memory layers — AGENTS.md holds cross-project conventions, bloch
`.agents/memory/` holds repo memory, LEARNINGS.md holds the project's
operational scar tissue.

## The format

One line per learning. Exactly:

```
YYYY-MM-DD [domain] avoid X, do Y, because Z
```

- **Dated** — so a reader can judge freshness against the toolchain.
- **Domain-tagged** — `[rust]`, `[leptos]`, `[nix]`, `[workflow]`, … so the
  file can be skimmed by area.
- **Imperative pair** — the thing that hurt (avoid X) and the thing that
  works (do Y). A learning without both halves is a diary entry.
- **Because Z** — the mechanism, briefly. The reason is what lets a future
  agent decide the rule no longer applies (a version bump fixed it, the
  platform changed) instead of obeying it forever or discarding it blindly.
- A precedent pointer (file/commit) may follow when it earns its length.

## The workflow: Inbox → Confirmed

```md
## Confirmed

- 2026-10-12 [leptos] avoid inlining boot JS in a component, do load it from
  public/ as a real file, because the SSR shell emits asset scripts reliably
  while inline forms have framework-specific gaps.

## Inbox

- (new captures land here, unvetted)
```

- New captures land in **Inbox** during the session that earned them —
  capture is cheap and immediate, judgment is deferred.
- A line moves to **Confirmed** only once validated as worth keeping
  (reproduced, or proven by a second occurrence, or verified against a
  primary source). Delete from Inbox what does not survive review; do not
  let the Inbox become a second junk drawer.
- Review the Inbox at natural seams: end of a campaign, before a release,
  when the file is opened for a new capture anyway.

## What belongs here (and what does not)

- **Here:** tool behavior that surprised you (a formatter that corrupts a
  file, a cache that hides diagnostics), platform traps with their exact
  trigger conditions, verification methods that caught what cheaper checks
  missed, version pins and the reason they must not move.
- **Not here:** task progress (that's the tracker/progress file), decisions
  (those go to memory/decision records), style rules (those live in the
  tiger-style skills and the repo's AGENTS.md), anything with a secret.
- One line, one lesson. If it needs a paragraph, it is an SOP or a skill —
  write that instead, and leave a one-line pointer here.

## Relationship to skills

Confirmed learnings are the *source material* for skills: when a domain's
Confirmed section grows a coherent procedure, promote it into a skill
(SKILL.md + references) and leave the one-liners as its evidence trail. The
clippy burn-down skill in this directory is itself the worked example — an
SOP of this shape, estate-adapted.
