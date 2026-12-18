---
name: local-create-formal-verification-skill
description: "Generate a project-local skill that formally verifies the code where a bug costs the most and tests reach the least, in any language, with whichever verification tool fits. Use when asked to model-check a race, prove an invariant, formally verify a state machine, parser, retry/concurrency logic, or unsafe code, or when tests cannot reach the case that breaks a promise the code makes."
license: Apache-2.0
metadata:
  content_label: sfw
---

# Create a Formal Verification Skill

**Provenance:** Adapted 2026-11-23 from `cursor/plugins` —
`pstack/skills/create-formal-verification-skill/SKILL.md`
(https://github.com/cursor/plugins/blob/main/pstack/skills/create-formal-verification-skill/SKILL.md),
fetched and reviewed by Pax's lane at the Owner's request. Source
licence: MIT License, Copyright (c) 2026 Lauren Tan. The
operational core below is upstream's, kept close to the original
wording where it was already estate-shaped. Estate adaptations are
listed under "What changed in adaptation" at the end — read that
section before assuming upstream behaviour.

A test checks the cases that someone thought to write. Formal
verification checks every case in a stated scope: every order of
steps in a model, every input up to a bound, or every input. This
skill finds the part of the repo where that matters most, verifies
one property of it, and leaves a project-local skill that lets the
next agent check a change against that property. Write that skill
for an agent who reads it cold, mid-change, and has never seen your
work. The user must be able to trust the result and act on it
without learning the verification language.

## Choose the target from the code

Answer from the codebase, and ask the user only what you cannot
observe. If the user named an area or a bug, start there. Use `rg`,
never `grep`, when searching the tree.

A good target is a promise the code makes, where a break harms
users and tests rarely reach the case that breaks it. Choose the
strongest such target in the repo, not the one that is easiest to
verify.

Typical estate targets: a `decide()`-class gate that must never
admit what it should deny, an MCP server's session/revocation
state machine, a parser that must never panic or mis-split on any
input, a retry/admission lock where two workers must not both
proceed, `unsafe` blocks and overflow-prone arithmetic.

## Let the question choose the tool

Pick the tool that answers the question at the lowest cost: a model
checker, a proof assistant, an SMT-backed verifier, or another
tool. Whether events can happen in a bad order usually suits a
model checker over a small model of the design, and TLA+ is the
default for that in any language. Whether the code itself behaves
for every input, as with memory safety, overflow, or a
data-structure invariant, usually suits a verifier that runs on the
code. If no verifier runs on this language, say so, and test the
real code with generated inputs, not a hand model of the function.
A property that must hold at every size, where a bound is not
enough, can need a proof. Prefer a tool that the repo's developers
can install and run, and tell the user why you chose it.

See `references/tool-selection.md` for the estate-oriented tool
table (Rust-first: Kani, Verus, Creusot, TLA+/Apalache, proptest as
the honest fallback, and others).

Estate install fence: tools are installed user-level, via cargo,
or via a Nix flake — never Docker or Podman (estate container
rule). Pin the exact tool version in the generated skill. Never
put a credential, token, or secret value in a model, proof,
script, or the generated skill; verification artifacts are repo
artifacts and follow the no-secrets-in-files rule.

## What makes it good

- **True to the code.** Every part of the model or proof points to
  code that a reviewer can open. What the verification treats as
  one indivisible step is one indivisible step in the code. Names
  come from this repo.
- **Able to fail.** A check that you have never seen fail proves
  nothing. Show each property failing on a broken variant of the
  code it guards, such as a removed check or a reordered step.
  This is the adversarial half of the estate's half-validation /
  half-adversarial test split, applied to verification: the
  passing run is validation, the broken-variant run is adversarial.
- **Findings stay findings.** When the current code breaks the
  property, report it with the counterexample in the code's terms.
  Do not weaken the property or the model until it passes, and do
  not change product code unless the user asks.
- **Honest about scope.** Say what is verified, under which bounds
  and assumptions, and what is left out. A pass covers the model or
  the bound, not the whole system. Numbers in the handoff cite the
  actual run (tool version, bound, exit status) — provenance-first,
  never a remembered or estimated result.
- **Readable without the tool.** State the property and the harm in
  one plain sentence each. Tell a counterexample as a short
  sequence of steps in the code's words.
- **Cheap to rerun.** One command, a reproducible tool version,
  and a run short enough that the next agent will use it on every
  relevant change.
- **Kept in step with the code.** Record which files and functions
  each check covers, and the commit at which you last confirmed
  that the verification describes them. When the covered code
  changes after that commit, the next agent can see that the
  verification needs another look.

## Generate the verify skill

Write a project-local skill with frontmatter that names the area
and says when to use it. Without frontmatter, the skill never
registers. From the skill alone, the next agent must be able to
tell whether a change touches the verified code, run the check,
tell a real bug from a modeling error, and update the verification
when a change is intended. Put the coverage record and the sync
commit in the skill, and tell the next agent to move the sync
commit forward only after it confirms that the verification
describes the code at the new commit. Use this repo's real
commands, paths, and nouns, and leave no placeholders.

Where the generated skill lives, in estate order of preference:

1. Inside the repo being verified, in the skill location that repo
   already uses, if it has one.
2. Otherwise as an estate custom skill in
   `~/workspace/custom-skills/`, named
   `local-<repo>-verify-<area>` (directory and frontmatter `name:`
   identical, lowercase, hyphens), with the target repo's absolute
   primo path recorded in its body.

The generated skill is Tiger Style like any estate skill:
explicit contract up front, bounded work (state the model bound
and the run budget), no hidden behaviour, one rerun command.

If the check is a TLA+ model, state each invariant violation as
its shortest counterexample path in plain words, in the code's
terms, and when the check passes, summarise how the system moves
between states in plain words. (Upstream delegated this reading
to a pstack `/statechart` skill; that skill does not exist in this
estate, so the generated skill must do the plain-words reading
itself — see "What changed in adaptation".)

## Prove it before you hand off

Follow the generated skill once, as the next agent would, on a
scratch change that breaks the property in the real code. It must
catch the break. Then drop the scratch change and confirm that the
check is back where it started: passing, or failing only on the
findings you will report. A verify skill that was never run is a
draft. If the skill misses the break or a step does not run, fix
the skill or the verification, not the scratch change.

Scratch changes follow `local-git-wip-guard` discipline: never
break a property on a dirty tree you cannot restore exactly;
snapshot or work on a clean tree, and verify the restore.

Where the covered code is in a language with a theodolite LSP
route, the generated skill's rerun should leave the covered files
at zero LSP errors, as with any estate code change.

## Hand off

Tell the user what you verified, which tool you used and why, the
bounds, what the check found in plain words, how to run it, and
what it does not cover. Suggest a second target only if you found
a close one. To bring the verification back in line after changes
that did not recheck it, use `local-maintain-formal-verification-skill`.

Record the outcome at gate time per `local-skill-trust`: a gated
first use of a generated verify skill is a reviewer-verified
family for this skill; a lane's own ungated run is `self-reported`
bookkeeping only.

## What changed in adaptation

- **Dropped the pstack `/statechart` dependency.** Upstream tells
  the generated skill to refer TLA+ result-reading to pstack's
  `/statechart` skill by name. No such skill exists in this
  estate, and copying a dangling cross-reference into every
  generated skill would strand the next agent. Replaced with a
  direct requirement: the generated skill states counterexamples
  and state movement in plain words itself.
- **Dropped the `/maintain-formal-verification-skill` pointer.**
  That companion skill was not part of the Owner's request and
  does not exist here. Maintenance is folded into this skill
  (re-run, recheck, advance the sync commit) until separately
  commissioned. (Commissioned 2026-12-17 by Pax's instruction set 3:
  `local-maintain-formal-verification-skill` now exists, and the Hand
  off section points at it.)
- **Dropped `disable-model-invocation: true`.** Upstream ships
  manual-invocation-only. Estate skills are discovered by
  description matching, so the field is omitted and the trigger
  conditions live in the `description:` instead. If the Owner
  wants this skill manual-only, that is a one-line frontmatter
  change.
- **Added estate fences upstream does not carry:** `rg` not
  `grep`; no Docker/Podman tool installs (user-level, cargo, or
  Nix); no secrets in verification artifacts; provenance-first
  numbers; `local-git-wip-guard` discipline for the scratch-break
  proof; theodolite zero-LSP-error expectation for covered files;
  skill-trust outcome recording.
- **Named the generated skill's estate home.** Upstream says
  "project-local" without a path convention. The estate order of
  preference (repo-local first, else
  `~/workspace/custom-skills/local-<repo>-verify-<area>`) is an
  adaptation decision, flagged for the Owner — see the report that
  installed this skill.
- **Added the estate tool table** as
  `references/tool-selection.md` (upstream names tool classes and
  the TLA+ default only).
- **Frontmatter** follows estate neighbours: `name:` is the
  directory name with the `local-` prefix, `description:` carries
  the trigger conditions. (Corrected 2026-12-01, U-INFRA lane:
  this bullet previously claimed a skill-trust `metadata.evidence`
  block "is present at `none / 0 / provisional`" — the frontmatter
  in fact carries no `metadata:` block at all, only
  name/description/license. Per local-skill-trust, a missing block
  means the skill is *unrated*; no block has been fabricated to
  match the old sentence.)
