# Skill labelling — the vocabulary of record

- **Status:** of record. Ruled by the Owner, 2027-01-01. A value enters or
  changes only by a new Owner ruling recorded against this document (§7).
- **Home:** gunsmith is the registry server of record; this document is the
  vocabulary its registry — and every repo skill slot — labels against.
- **What this is:** the controlled vocabulary for the estate keys carried in
  a skill's `metadata` map. The Agent Skills specification standardises the
  frontmatter fields and defines `metadata` as a free-form string-to-string
  map; it names no keys inside that map. These keys are the estate's own,
  and no outside tool knows what they mean — the vocabulary is ours to
  define, and this document is the definition.

## 1. The fields

| Key | Presence | Values | Answers |
|---|---|---|---|
| `domain` | required, exactly one (gap rule §7) | one domain value (§2) | What is this work for? |
| `aspect` | optional, at most one | one aspect of the skill's domain (§3) | Which part of that domain? |
| `language` | optional | one or more language names, comma-separated | Which language is the point? |
| `content_label` | optional | one or more sensitivity tags, comma-separated (§4) | What can this touch? |

Rules that bind every field:

- **Present only where it applies.** A field that does not apply is absent,
  never set to a placeholder. There is no "none" value.
- **Every value names an activity or a concrete thing.** A value that names
  the absence of a property — a catch-all, a safety claim — is not a value.
  Two words were rejected on exactly this ground: `general` and `dual-use`.
- **Multi-valued fields are comma-separated lists** inside the one string
  the spec's map allows.
- **`domain` is exactly one.** A skill has one home, and being forced to
  choose is what keeps the choice honest. The single exception is a
  tool-named domain (§2.9), whose value lists every tool the skill
  applies to.
- **The narrower domain wins.** Where two domains could claim a skill, the
  one with the more specific inclusion test takes it.
- **A gap is reported, never forced.** If no value honestly fits, the field
  stays absent and the gap is reported as an amendment candidate (§7).

## 2. Domains

MCP skills are classified by the purpose of the server — what the server's
work is for — never by the mechanism. There is no domain for the protocol,
the transport, or the tooling shape: nearly every estate skill is
MCP-related, so a mechanism domain would classify nothing.

**The product test.** Choose by the deliverable — what the skill
hands over when it finishes — not by the motions it performs on the
way. A deliverable that is a verdict on an external fact — a
finding, a measurement, a judgement that something outside the
skill's own work is so — belongs to `research-and-evaluation`
(§2.7). A deliverable that is a change to an artefact or to machine
state belongs to the domain of the artefact changed: the
engineering domain whose work that artefact is (§2.1–§2.6, §2.8).
A deliverable that is a handled task — the operation itself, done
on a principal's behalf — belongs to `business-ops` (§2.12). Where
a skill both performs another domain's motion and produces a
verdict, the verdict governs: the test is applied to what is handed
over, never to the route taken to reach it.

### 2.1 `software-development`

- **Definition:** writing, building, testing, and maintaining code, where
  no narrower domain claims the work.
- **Inclusion test:** is the work product code, and does no narrower domain
  in this section take it?

### 2.2 `systems-programming`

- **Definition:** code that forms the platform other software runs on —
  operating systems, runtimes, compilers, allocators, drivers, protocol
  stacks.
- **Inclusion test:** does the artefact produced run beneath, or as the
  runtime for, other software?
- Carries the systems aspect set (§3.1).

### 2.3 `reverse-engineering`

- **Definition:** recovering the structure, behaviour, or content of an
  existing artefact whose internals are not given.
- **Inclusion test:** is the object of the work an artefact the user did
  not author, whose internals must be recovered rather than read from
  its source?
- Carries the reverse-engineering aspect set (§3.2).

### 2.4 `game-development`

- **Definition:** making games and game-making tools — engines, scenes,
  gameplay systems, game production pipelines.
- **Inclusion test:** is the work product a game, or a tool whose purpose
  is making games? (A game-maker server's skills land here by the server's
  purpose, whatever mechanism they use.)

### 2.5 `art-and-media`

- **Definition:** producing or transforming images, animation, audio,
  video, and other media assets, and the pipelines that produce them.
- **Inclusion test:** is the work product a media asset, or a pipeline
  whose output is media assets?

### 2.6 `publishing`

- **Definition:** packaging, releasing, and distributing finished work —
  stores, registries, release mechanics, submission routes.
- **Inclusion test:** is the work product a release — the finished
  artefact placed where its audience gets it?

### 2.7 `research-and-evaluation`

- **Definition:** finding out and judging — literature work, audits,
  grills, benchmarks, gates, measurement.
- **Inclusion test:** is the work product a finding, a measurement, or a
  verdict?
- Release verification belongs here: a skill that checks a release,
  publication, or submission landed as intended across its surfaces,
  and hands over the agreement verdict, is `research-and-evaluation`
  however much of the publish motion it performs on the way.
  `publishing` (§2.6) takes the skill whose deliverable is the
  release itself.

### 2.8 `infrastructure`

- **Definition:** machines, deployment, system administration, and fleet
  operations — keeping the estate running.
- **Inclusion test:** is the work product the state of a machine, a
  deployment, or an operational capability?

### 2.9 Tool-named domains

- **Definition:** where a skill's subject is one named tool, the domain is
  the tool's plain name — `neovim`, never a category built around it
  (`neovim-tooling` does not exist).
- **Inclusion test:** would the skill be meaningless without this specific
  tool?
- A skill applicable to several editors lists them all by name
  (`neovim, helix`). There is no generic editor value; a cross-editor
  skill earns its list by actually applying to each editor named.

### 2.10 `governance`

- **Definition:** a skill whose primary content is the standing rules of
  a named system: who may do what, what may move where, what is refused,
  and how the rules are applied in code and records.
- **Inclusion test:** is the skill's primary content a rule set for a
  named system, rather than a technique for producing work?
- Members of record: `meister-lane-law` (meister's lane law) and bloch's
  fleet lane law. Adopted by Owner ruling 2027-01-01 (§7).

### 2.11 `teaching-and-learning`

- **Definition:** teaching and guided learning — instruction, tutoring,
  curriculum, and study method whose work product is a person's
  understanding.
- **Inclusion test:** is the work product someone's learning — the
  understanding gained by the person the skill teaches or guides?
- Members of record: `learning-owner-teach` and `learning-course-teach`.
  Adopted by Owner ruling 2027-01-01 (§7).

### 2.12 `business-ops`

- **Definition:** operations performed on behalf of a person or a
  business, where the work product is the handled task itself — a
  managed mailbox, a followed-up meeting, images sourced for use, a
  booked trip.
- **Inclusion test:** is the work product the completed operation —
  the task done on the principal's behalf — rather than a finding
  about it or the state of a machine?
- Distinguished from `research-and-evaluation` (§2.7), whose work
  product is a finding, a measurement, or a verdict, and from
  `infrastructure` (§2.8), whose work product is the state of a
  machine, a deployment, or an operational capability.
- Members of record: `comms-email-manage`,
  `knowledge-meetings-follow-up`, `media-images-search`, and
  `travel-hotels-book`. Adopted by Owner ruling 2027-01-01 (§7).

### 2.13 `writing`

- **Definition:** authorship — drafting and substantially revising
  authored documents that will be read as the author's own work:
  prose (letters, manuscripts, reviews, reports, posts, and
  documentation in the author's name, including voice work that
  shapes prose against a measured style), spreadsheets, and
  presentations, where the deliverable is the document itself.
- **Inclusion test:** is the work product the document itself — an
  authored document handed over to be read as the author's own —
  rather than a finding about a subject, a task handled for a
  principal, or a change to an artefact or a machine?
- Distinguished from `publishing` (§2.6), which releases finished
  work to a venue — writing ends at the finished document, before
  any release; from `research-and-evaluation` (§2.7), whose work
  product is a finding, a measurement, or a verdict; from
  `business-ops` (§2.12), whose work product is a task handled on a
  principal's behalf; and from `art-and-media` (§2.5), whose media
  are image, video, audio, animation, and 3D — not documents: a
  skill whose deliverable is audio stays `art-and-media` even when
  it authors the words that audio performs.
- Members of record: `writing-owner-voice-draft`,
  `knowledge-documents-manage`. Adopted by Owner ruling 2027-01-01
  (§7); widened from prose to authored documents by Owner ruling
  2027-01-01 15:46:42 PT (§7).

### 2.14 `security-operations`

- **Definition:** operating security agents and tooling — running a
  security operation against an authorised target set under its
  rules of engagement: reconnaissance, exploitation, privilege
  escalation, lateral movement, and command-and-control carried out
  by the agent or tool the skill drives. The work product is the
  executed operation, with the evidence it produces.
- **Inclusion test:** is the work product the operation itself —
  the engagement run under its authorisation — rather than a
  judgement about a target's posture?
- Distinguished from `research-and-evaluation` (§2.7): assessing,
  auditing, or studying a target's posture hands over a finding or
  a verdict and stays in §2.7 under the product test, however
  offensive the material studied. This domain takes the skill that
  runs the operation; an engagement's report is the operation's
  evidence, not a separate verdict deliverable.
- Distinguished from `business-ops` (§2.12): both hand over a
  performed operation, but a security operation is conducted
  against a target under written authorisation and rules of
  engagement; the narrower domain claims the work.
- Distinguished from the `offensive-security` tag (§4): the tag is
  a sensitivity claim on a different axis — it states what a skill
  can touch, and a skill in any domain carries it when it teaches
  or performs attacking a system. The domain states what the work
  is for. A skill in this domain will ordinarily carry the tag;
  the tag alone never makes the domain.
- Members of record:
  `ai-mcp-mcp-skill-over-mcp-async-operate-decepticon`. Adopted by
  Owner ruling 2027-01-01 (§7).

## 3. Aspects

An aspect subdivides a domain that has a recognised internal taxonomy.
Aspects exist only where a domain defines a set; a skill in any other
domain carries no aspect. Choose the aspect that covers the majority of
the skill's procedures; if no single aspect covers the majority, omit the
aspect rather than force one.

### 3.1 Systems-programming aspects

The standard systems curriculum: virtualisation, concurrency, persistence,
and the toolchain layer.

- `kernels-and-os` — kernel internals, scheduling, system calls, OS
  services. **Test:** is the subject the kernel or the OS's own services?
- `memory-and-allocators` — virtual memory, allocator design, ownership
  and reclamation. **Test:** is the subject how memory is laid out,
  allocated, or reclaimed?
- `concurrency` — threading, synchronisation, async runtimes, lock-free
  structures. **Test:** is the subject how parallel work is coordinated?
- `networking` — sockets, transport protocols, protocol stacks, messaging
  systems. **Test:** is the subject moving data between processes or
  machines?
- `compilers-and-runtimes` — compilers, linkers, language runtimes,
  virtual machines. **Test:** is the subject the machinery that turns
  source into running programs, or keeps them running?
- `drivers-and-hardware` — device drivers, hardware interfaces, embedded
  targets. **Test:** is the subject software's boundary with a specific
  device?
- `performance-engineering` — profiling, measurement, and optimisation of
  systems software. **Test:** is the work product a measured speed or
  resource improvement?

### 3.2 Reverse-engineering aspects

The field's static/dynamic split, extended by target class.

- `static-analysis` — disassembly, decompilation, and structure recovery
  without executing the target. **Test:** does the method avoid running
  the target?
- `dynamic-analysis` — debugging, tracing, and instrumentation of a
  running target. **Test:** does the method require the target to execute
  under observation?
- `firmware-and-embedded` — firmware images, bootloaders, and bytecode
  targets. **Test:** is the target a firmware image or an embedded
  artefact rather than a hosted program?
- `protocol-and-format-recovery` — wire protocols, file formats,
  containers, asset formats. **Test:** is the recovered thing a format or
  a protocol?
- `protection-analysis` — packers, obfuscation, DRM, and the cryptographic
  constructions protecting an artefact. **Test:** is the artefact
  deliberately protected against analysis, and is defeating that
  protection the work?
- `memory-analysis` — live-process memory, pointer chains, runtime
  structure recovery. **Test:** does the method read or write a running
  process's memory?

## 4. Sensitivity tags (`content_label`)

Tags state what a skill can touch. They are positive claims only: a tag is
present because it applies, and absence asserts nothing beyond "no tag
applies". Any number of tags may apply. Lane law reads this axis: the
`adult` tag governs the public org separation, and a skill carrying any
hazard tag (`offensive-security`, `cryptography`, `sensitive-data`,
`privileged-ops`) is held to the guardrails-and-adversarial-evaluation
standard at enrolment. Material with no tag on the NTRanch side is treated
as `adult` by default until labelled — the fail-closed default is
unchanged by this vocabulary.

- `adult` — **Definition:** the skill produces, handles, or is bound to
  adult material. **Test:** does this skill's worked material belong on
  the adult-content side of the org separation?
- `offensive-security` — **Definition:** red teaming, penetration testing,
  and exploitation of vulnerabilities. **Test:** does the skill teach or
  perform attacking a system?
- `cryptography` — **Definition:** designing, implementing, operating, or
  evaluating cryptographic constructions and key material. **Test:** does
  the skill create, handle, or evaluate keys, signatures, or cipher
  constructions?
- `sensitive-data` — **Definition:** credentials, personal data, and
  private records. **Test:** does the skill read, move, or transform data
  whose disclosure would harm someone?
- `privileged-ops` — **Definition:** operating live systems, processes,
  devices, or accounts, and destructive or hard-to-reverse actions.
  **Test:** does following the skill change state on a live system or
  account, or perform an action that cannot simply be undone?

## 5. Worked examples

```yaml
# A Diver Lua skill — its subject is Neovim itself
metadata:
  domain: neovim
  language: lua

# phlow runtime work
metadata:
  domain: systems-programming
  language: rust

# torori's on-device voice driver — Rust orchestrating a Python model
# driver; the work product is voice audio, so the domain is the media
# purpose
metadata:
  domain: art-and-media
  language: rust, python
  content_label: sensitive-data

# A fathom key-recovery skill — the subject is not a language, so none
# is named
metadata:
  domain: reverse-engineering
  aspect: protection-analysis
  content_label: cryptography

# A Ferrugo kernel skill
metadata:
  domain: systems-programming
  aspect: kernels-and-os
  language: rust
```

## 6. What this vocabulary does not govern

A skill's metadata labels the skill. Values a skill's *subject system*
uses at runtime are that system's own vocabulary and are untouched by
this document: meister's record envelopes, for example, carry their own
`content_label: sfw` stamp as a wire value of meister's lane law, whatever
the meister-lane-law skill's own metadata says. The two uses share a key
name by history; they are not the same labelling, and neither is evidence
for the other.

## 7. Amendments

New values enter this vocabulary only by an Owner ruling recorded against
this document. A labeller who finds no honest value reports the gap — the
skill, the field, and why each near value fails — as an amendment
candidate. Gaps are data for the next ruling, never a licence to force
a fit.

**Adoptions of record (2027-01-01):** the first two amendment candidates
were adopted by Owner ruling 2027-01-01 12:26:24 PT ("Adopt both
amendments (governance + teaching)") and now stand in the vocabulary
proper: `governance` (§2.10), proposed for `meister-lane-law` — a rule
set for one named server, fitting no earlier domain — with bloch's fleet
lane law as its second member; and `teaching-and-learning` (§2.11),
proposed for `learning-owner-teach`, whose sibling
`learning-course-teach` joins it. `meister-lane-law`'s own relabel under
§2.10 is a repo-slot act in the meister repo, not part of this document.

A third adoption followed the same day: `business-ops` (§2.12), by
Owner ruling 2027-01-01 14:09:54 PT ("add the domain of
business-ops"). The candidate arose from the registry labelling pilot:
seven sampled skills performed operations on a principal's behalf and
fit no domain honestly. Under the Owner's ruling of 2027-01-01
14:02:37 PT, two of the seven (grocery shopping and workout planning)
stand as named exceptions outside the class, and one (live page
checks) took `research-and-evaluation` on its own inclusion test; the
remaining four, expanded under the same ruling to serve small and
medium businesses beside the person, are the domain's members of
record.

A fourth ruling the same day drew a boundary the labelling pilot's
blind re-check had exposed: `research-and-evaluation` (§2.7) and
`publishing` (§2.6) both claimed release-verification skills, each
passing its own inclusion test, and the vocabulary did not say which
centre governed. By Owner ruling 2027-01-01 14:52:06 PT ("Amend the
vocabulary with the product test; release verification lands in
research-and-evaluation"), §2 now states the product test — a skill
is classified by its deliverable: a verdict on an external fact to
`research-and-evaluation`, a change to an artefact or machine state
to that artefact's engineering domain, a handled task to
`business-ops` (§2.12) — and §2.7 names release verification as its
own. No new value enters; the boundary between two standing values
is drawn.

A fourth adoption followed the same day: `writing` (§2.13), by
Owner ruling 2027-01-01 14:52:51 PT ("Add a writing domain — the
product is prose"). The candidate was the labelling pilot's gap
class B, a single sampled skill: `writing-owner-voice-draft`, which
drafts prose to be read as the Owner's. Publishing (§2.6) releases
finished work to a venue, and art-and-media (§2.5) names no prose
medium, so the vocabulary had no writing home; the domain is
defined by the product test — the deliverable is the prose itself.

A further adoption followed the same day: `security-operations`
(§2.14), by Owner ruling 2027-01-01 14:53:19 PT ("Add a
security-operations domain for operating security agents and
tooling"). The candidate was the labelling pilot's
labelled-with-reservation finding:
`ai-mcp-mcp-skill-over-mcp-async-operate-decepticon`, which operates
an autonomous red-team agent, had been placed in
`research-and-evaluation` for want of an honest home — its product
is the executed engagement, not a finding. The section draws the
line the reservation named: operating security agents and tooling
is this domain; assessing and reporting on a target's posture
remains `research-and-evaluation` under the product test; and the
`offensive-security` tag (§4) stays a sensitivity claim on its own
axis, never a domain.

A widening followed the same day: `writing` (§2.13), adopted for
prose, now covers authored documents generally — prose,
spreadsheets, and presentations whose product is a document read
as the author's own work — by Owner ruling 2027-01-01 15:46:42 PT
("Extend §2.13: writing covers authored documents — prose,
spreadsheets, presentations"). The candidate was the full labelling
pass's single amendment candidate: `knowledge-documents-manage`,
which manages documents of every authored form, had been labelled
`writing` as closest fit against a prose-only text; under the
widened text the label is true by the text, and no relabel is
needed. The widening only admits: every standing `writing` label
was re-checked against the widened text and none changes fit, and
the borderline named at the adoption —
`game-nsfw-voice-author-hypno-technique`, whose deliverable is
audio — stays `art-and-media`, because §2.13 requires the product
to be a document and audio is not one.
