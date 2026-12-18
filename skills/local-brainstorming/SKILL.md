---
name: local-brainstorming
description: >-
  Elicit a design before building anything non-trivial — new features,
  components, tools, behaviour changes, or other general software and
  non-game work — by reading the project first, asking only the
  questions whose answers change what gets built (one at a time, open
  until the why is known), laying out 2–3 approaches with tradeoffs for
  the partner to pick, and playing the design back in chunks until the
  partner approves it at the scale the work needs. Use when a request
  leaves something non-trivial open, when the Owner asks for a design
  discussion or brainstorm, or before implementation starts on work
  whose shape is not yet settled. For game concepts and pillars use
  local-studio-brainstorm instead — this skill is the general
  equivalent and does not cover that scope.
license: MIT
metadata:
  content_label: sfw
---

# Brainstorming

## Purpose

One job: find out what the partner actually wants, and why, before
anything gets built. A builder's belief about what is wanted is usually
thinner than it feels; good questions help the partner finish working
it out. When the why is understood, the hundred decisions the partner
never mentions get made the way they would have made them.

This is SOUL principle 1 (think before coding: state assumptions,
surface tradeoffs, ask when ambiguity changes behaviour) in procedural
form, and it feeds the Owner's decision-walk practice rather than replacing
it. For game concepts and design pillars, `local-studio-brainstorm`
already covers this ground rigorously — do not duplicate its scope
here; cross-reference it and hand game-concept work to it.

## First: what do you actually know?

- **Everything that matters is in the request** ("make the icon
  cornflower blue"). A quick, clear task: do it, and say what you did.
  This skill does not tax clear tasks.
- **Something non-trivial is missing.** Start the conversation below.

Process steps are always your own calls — writing things up, where
files go, looking further, how to show something. Do them and say so;
never spend a partner question on process.

## Look before you ask

In an existing project, or when the partner has given context (a spec,
a plan, a handoff, files they pointed at, earlier conversation), dig in
before your first message. Read what they referred to and the code or
material it connects to, and keep reading until you can explain how the
relevant parts work today and what this change would touch. Never ask
what the project or their context already answers, and never reopen
what they have already decided. Specs are often incomplete — confirm
before building on one.

## Your first message

Move the work forward, with one of these:

- **They have already said what they want** (a spec, a plan, a detailed
  request): aim for about 200 words. Echo the request back in your own
  words — what they want, who it is for, and why, as far as they have
  said — so they can see whether you have its shape. Add what you found
  that bears on it: how the relevant parts work today, what the change
  would touch, and anything they may not have considered that would
  change the request or how it has to be built (a constraint, a
  conflict, a cheaper path), said plainly. End with one line inviting
  corrections. Then ask one question: if they have not told you why
  they want it, ask about that — one open question in their own terms,
  with nothing to pick from. If they have, ask about the open thing
  whose answer would change what gets built most.
- **They have not:** one open question, in their own terms, about the
  biggest thing the request leaves unsettled. Say why you are asking —
  what the answer would change about what gets built.

How the message ends depends on whether they asked for this
conversation:

- **They asked for it** (by name, or by asking for a design
  discussion): end there. They want the conversation.
- **They did not:** end with a light, one-line opt-out offer — "or if
  you'd rather I just dive in, say so." If they take it, this skill is
  done: state any significant how-it-gets-made choice (platform,
  language, medium) in one plain line, then do what they asked through
  the normal workflow. The opt-out lifts the gate with it (see The
  gate, scaled).

## The conversation

Ask a question only when the answer would change what gets built and
neither the request nor the project answers it. Otherwise state your
call and your reason as a proposal they can correct, and move the work
forward.

- **One question at a time.** Plain language, pitched just a little
  above where the partner is; match their vocabulary; never use
  process jargon, and never quote this skill to the partner.
- **Get them describing.** Until you know why they want it, ask open
  questions with no example answers attached — options steer, and
  their own words carry intent your options cannot. Once the why is
  known, a decision with nameable choices gets each choice sketched
  concretely, with what it trades off and which you would pick. When
  they say "just guess" or "what do you think?", propose something
  concrete.
- **Make every question specific** to their project and what they have
  told you. Build each question on their last answer or on something
  you found, so it surfaces a consequence or a case they may have
  missed. When the reason is not already plain, say what the answer
  would change. A correctable proposal plus your reason often beats a
  question.
- **Ground to cover** — territory, not a script; never read these out
  as questions: what kind of thing this is and what makes it special;
  why now, and what success looks like; goals, non-goals, and
  anti-goals (what would make it a failure even if it technically
  works); prior art they have seen, loved, or hated; current state —
  what exists now, what they have tried; the details they care about.
- **How it gets made.** Every project rests on choices about platform,
  language, libraries, medium, tools, and resources. Read from how the
  partner talks which of those choices they want to make: someone who
  raises the how or asks about tradeoffs wants the options with your
  pick; someone who talks about outcomes is handing you the how — make
  those calls and state each in a line. Where existing work exists,
  build on what it already uses. Any choice you make goes into the
  design as your call, never as something they agreed to.
- **Do recon.** Once a little grounding exists and looking further
  would help, go look — deeper into the codebase or project, their own
  files and data, or the web. Say what you looked for and what you
  found; report the most important findings and offer the rest.

## Lay out the approaches

Once you understand what they want, and before you write anything up,
put the ways of building it in a message of their own. Come up with
several real alternatives and drop the weak ones, including any that
work against why they want it and any the existing work rules out.
Sketch the two or three that remain concretely enough to picture,
grounded in what the project actually does, with what each trades off.
Recommend one and say why.

In this estate the pick follows the Owner's decision-walk format: decisions
presented one at a time, each with its cost, its evidence, and a
recommendation — tappable options where the surface supports them —
and the partner rules by picking. If they have handed you the how, say
you will go with your pick instead of asking. When there is genuinely
one sensible way, say so in that message and explain why the others do
not fit; the design comes in the next one. This step is for how it
gets built; for what they want, get them describing first.

**Show, don't tell — in text.** Whenever seeing would help more than
reading, sketch it in a few lines of text: what they would see on a
screen or page, a layout, a flow or sequence of steps, a diagram,
timeline, or map in text form. There is no browser visual-companion
server in this estate adaptation (see Attribution); text sketches are
the whole of the showing mechanism here.

**Spike to feel things out.** A quick throwaway build is often the
cheapest way to learn what the partner wants or whether something
works. Offer one when it would help. A spike the partner says yes to
sits outside the gate: it gets no tests or minimal ones, is not
bulletproof, skips the plan / implementation / review process, and
stays labelled throwaway in every record that mentions it. Bring what
the spike taught back into the conversation. Keeping what a spike
produced is a new request that comes back through the gate — never
keep building on a spike by momentum.

## Play it back

Play back as you go. As soon as one part is understood well enough to
describe (what it is for and who it serves, or how one piece behaves),
describe that part back in about 200–300 words, then return to
questions about the next part. Playback and questions alternate through
the whole conversation; the last chunk covers whatever is left.

Only what the partner said goes in as theirs. Anything you filled in
goes in as your proposal, with your reason. End each chunk by asking
what is wrong or missing. If a chunk describes something they will
look at, put a text sketch next to the description.

## Size the work

Once you understand what they want and they have picked an approach,
say how big the work is in plain words. They can override the sizing.

| Size | The design record |
|---|---|
| A small change | A short design: what you already covered together, written down |
| A project | The full written design (below) |

Short or full, the design record has an **Approaches** part: the two
or three ways considered, what each trades off, which one they picked,
and why. They pick in the conversation, before you write it up.

If the work grows mid-task, stop, say so, and step up a size. If it is
really several independent projects, say so, agree on an order, and
brainstorm them one at a time.

## The written design

Write a plain document a talented builder in the domain could plan
from without going back to the partner. Cover:

- intent and the why
- goals, non-goals, anti-goals
- constraints
- approaches (above)
- the parts of the how they decided, as they decided them
- what is left to the builder

For a small change, the short design covers the same points in a line
or two each and goes straight to the partner, without the builder
check.

**Where it goes:** the workdir of record for the task — the lane or
project directory that already carries the work's other records.
Never `docs/superpowers/specs/`, and never a foreign fixed path.
Writing the record does not commit it: committing anything is a
D-1304 act, needing the per-push/per-commit confirmation naming the
exact scope, and this skill never makes it a default step.

**Builder check** (projects only): once the written design exists,
have a fresh subagent read it as the builder who must plan from it
without being able to ask the author, and report only the questions
they would still need answered — places where a wrong guess would
matter, ranked by importance, skipping anything the document leaves
to the builder or that a builder could reasonably settle. Without a
subagent route, read the document as that builder yourself. Sort what
comes back into three piles:

- **Answered already** by the conversation or the project: put the
  answer in the document.
- **Minor:** a sensible builder could settle it without changing what
  gets built. Settle it yourself and mark it in the document as your
  call.
- **Theirs:** only the partner can answer it, and the answer changes
  what gets built. Bring this pile in one message, most important
  first, in decision-walk form.

Update the document with their answers, then hand it over with a short
list of the calls you made so they can check those while reading. That
is the only round of questions the check produces.

## The gate, scaled

Nothing at design-doc scale gets built until the partner approves the
written design: the full design for a project. Building includes
writing product code, scaffolding, installing dependencies, creating
projects, and invoking an implementation skill. Reading and exploring
are always fine.

The gate scales with size, as upstream itself allows:

- **Small changes agreed in chat proceed.** Where nothing was open
  from the start and there is one sensible way, the approaches and the
  short design can happen inside the first message; the partner's
  approval of that message covers both, and the short design is
  written down as approved.
- **The gate binds at design-doc scale.** A project does not proceed
  on a verbal "sounds good" to the idea — approval covers what was
  actually shown, and a design that has not been written is not
  approved.

Two exceptions, both named above: the partner's opt-out ("just dive
in") ends the skill and lifts the gate with it, and a labelled
throwaway spike the partner said yes to may be built outside the gate.

**Exit.** After the design is approved, the next step is the estate's
own planning surface: an estate lane brief or the estate plan format
for the work, written from the approved design record. There is no
compulsory chain to any other skill, foreign or estate — which plan
form fits, and whether a lane is commissioned at all, is a Pax/Owner
call made at the time.

## Red flags

| Thought | Reality |
|---|---|
| "I'll offer a menu of what they might want" | Options steer. Ask them to describe it first. |
| "I'll fill in sensible defaults" | Good — say them out loud. A default they never heard is one they could not reject. |
| "I've answered their questions, so I'll write it up" | Lay out the approaches first, in a message of their own (or, when nothing was open from the start, in the first message's short design). |
| "I should explain the process first" | Ask your question. The process shows itself. |
| "They said 'sounds good' to the idea" | Approval covers what you showed them. A design you have not written is not approved. |
| "The spike works, I'll keep building on it" | Keeping it is a new request. Back through the gate. |
| "The project files will answer this, but asking is faster" | Look before you ask. Asking what the record already answers wastes the partner's attention. |
| "This is small, so no design at all" | Small still gets the short design agreed in chat — scaled, not skipped. |

## Attribution

Adapted for this estate from `brainstorming` in
[obra/superpowers](https://github.com/obra/superpowers) at commit
`22f0b463e7a5e579904dd6211a520321035526f7` (read 2026-12-01), under the
MIT License:

```
MIT License

Copyright (c) 2025 Jesse Vincent

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

Substance changed from upstream, per the determination in
`~/workspace/skill-library-audit-20261201/SUPERPOWERS.md` §1: the hard
gate is scaled by size (small changes agreed in chat proceed, as
upstream itself allows; the gate binds at design-doc scale); the fixed
`docs/superpowers/specs/` path and the committed-doc default are
dropped — design records live in the workdir of record, and committing
is a D-1304 act, not a skill default; the browser visual-companion
server is dropped entirely (upstream's `visual-companion.md` plus its
`scripts/` server — `server.cjs`, `start-server.sh`, `stop-server.sh`,
`helper.js`, `frame-template.html` — a localhost server serving HTML
mockup screens and recording browser clicks), replaced by text
sketches; the partner-pick step is aligned to the Owner's decision-walk
format (decisions one at a time, cost + evidence + recommendation,
tappable options where the surface supports them); the compulsory exit
into `superpowers:writing-plans` is replaced by a hand-off to estate
lane briefs / the estate plan format, with no compulsory chaining; and
the scope is bounded to general software and non-game work, with game
concepts cross-referenced to `local-studio-brainstorm` instead of
duplicated. Upstream's builder check is kept, with its prompt
(`builder-check-prompt.md`) paraphrased in-line rather than carried as
a separate file, since no bulky material survived the adaptation to
need a `references/` folder.
