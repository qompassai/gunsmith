---
name: local-game-lessons-harvest
description: "Harvest a game in active production into the estate's existing MCPs: census the game's codified tools and lessons ledger, decompose each item into game-specific config vs universal mechanism, census the MCP fleet's real tool-naming conventions from quoted tool names, then produce a mapping — per item: generalized form, Bloch content label, target existing MCP, proposed tool names in that host's convention, effort, dependencies — with genuine host/label forks walked to the Owner one at a time and a sequenced implementation plan (verification lane first). Use when a game's lanes have accumulated one-off tools and hard-won lessons that should serve future titles, when asked to 'fold this game's lessons into the MCPs', 'make this reusable for other games', or at a production milestone (portrait lock, slice complete, ship) where the harvest is ripe."
metadata:
  content_label: sfw
---

# Game Lessons Harvest — one game's lessons into the fleet's MCPs

## Purpose

One job: stop each game's knowledge from dying as one-off lane scripts
and prose. While a game is being made, its lanes produce codified tools
(CLIs built for one cast, one format, one night) and a lessons ledger
(hard-won mechanism findings, written mid-flight). The harvest converts
that pile into durable fleet capability: mechanisms become tools in the
EXISTING estate MCPs, named in each host's own convention and
generalized game-agnostic; lessons migrate through the estate's gated
memory path. Per-game facts stay game data — they are never generalized
silently.

First run: MoonDeep, 2026-11-27, under the Owner's GAME-LESSONS-TO-MCP
RULE (MEMORY.md). Artefacts of record:
`~/workspace/moondeep-lessons-to-mcp-20261127/MAPPING.md` (the census +
mapping) and its `RECORD.md` (what was read, what stayed UNVERIFIED,
which clauses were carried). Read both before running a new harvest —
they are the worked example this skill abstracts.

## The honesty rules (the skill is these rules)

- **A convention without quoted examples is UNVERIFIED.** Never assert
  an MCP's naming convention from memory or from a partial extraction.
  Quote 3–5 real tool names with the file they came from, or label the
  convention UNVERIFIED and make closing it a lane.
- **Headings are not reading.** Classifying a ledger from entry
  headings alone is a flagged shortcut (MoonDeep: L-37…L-66 were
  heading-classified and the mapping says so). Spot-read before any
  implementation lane trusts the classification.
- **Content label governs placement, not origin** (Bloch lane law).
  NSFW-pure items land only in NTRanch-lane MCPs, never qompassai.
  Unclassified NTRanch-origin material defaults to NSFW. Splitting an
  SFW mechanism out of an NSFW-pure record is a gated Pax/Owner
  reclassification — flag it as a fork, never assume it.
- **Name gaps; never invent a server.** If no existing MCP fits an
  item, the mapping says so and applies the skill-first graduation
  test: an item earns an MCP tool only on demonstrated need for state,
  an enforcement (decide()-class) gate, a daemon, or multi-client
  reach. Stateless measurement stays a skill or a CLI.
- **The mapping is not the build.** A census/mapping lane is read-only:
  it modifies no repo, moves no lesson, pushes nothing. Implementation
  is separate lanes, dispatched after the forks are ruled.

## Phase 0 — Trigger check

Harvest when a game in active production has BOTH: (a) lanes producing
lessons faster than any single record is being re-read, and (b) at
least one codified one-off tool whose mechanism plainly outlives the
game. Natural trigger points are production milestones — a portrait
lock, a vertical slice, a ship — or the Owner's word. See "When NOT to
harvest" below before starting.

## Phase 1 — Source census (what the game produced)

- **Decompose every codified tool** into game-specific config vs
  universal mechanism, in writing. MoonDeep's four: ardor-colour (cast
  enum + portrait region map = config; HSV patch sampling, signed
  drift, the iris-annulus pupil screen = mechanism), ardor-registry
  (schema name + cast table + set vocabulary = config; supersession
  chain + ruling provenance + sha pinning = mechanism), ardor-sheet
  (layout constants = config; Rule-9 class-captioned assembly + the
  ruled delivery format = mechanism), ardor-verify (mechanism only —
  already game-agnostic; only its corpus paths were MoonDeep's).
- **Read the lessons ledger in full** — entry by entry where feasible.
  Classify each entry: transferable mechanism vs per-subject register
  fact. Register facts (MoonDeep's R-entries: one named character's
  parameter values and pose disciplines) are data, excluded from tool
  mapping by construction; if a register entry sits on a mechanism
  (a stage table, a calibration procedure), map the mechanism and
  leave the values behind.
- **Inventory prose-only disciplines separately** — practices with no
  tool yet (MoonDeep: the D-629 verdict-pack format, the media QA
  gate). They map differently: assembly may tool-ify, judgement never
  does. A verdict is the Owner's eye; a tool assembles evidence.
- **Note what does not exist yet.** A spike with artefacts but no
  RECORD/verdict is unmappable — record its absence, don't wait on it
  and don't map around it (MoonDeep: holdout-cascade, held as M-9).

## Phase 2 — Fleet census (where things can land)

- **Enumerate the MCPs from the trees, not from memory**: on primo,
  `rmcp` in a non-target Cargo.toml across `~/.GH/Qompass/*` and
  `~/.GH/NTRanch/*` found 27 servers (20 Qompass-lane, 7 NTRanch-lane)
  on the MoonDeep run. Cross-check by extracting tool lists from
  source; distinguish servers from worktrees and client configs.
- **Extract each candidate host's naming convention from its actual
  tool list**, quoted verbatim with source files. The fleet is NOT
  uniform — MoonDeep found domain-prefix snake_case (bloch:
  `memory_search`, `memory_promote`, `lessons_search`), provider-prefix
  (ache: `ache_devices`, `lovense_stop`), full-name prefix (neemu:
  `neemu_register_work`), and unprefixed snake_case (ardor:
  `list_projects`, `audit_safety`; blender-gate: `blend_open`,
  `lock_acquire`; lumen: `style_list`, `style_apply`). Proposed names
  must follow the TARGET host's convention, not a fleet average.
- **Where extraction fails, dump the live tools/list** — or mark the
  server UNVERIFIED and exclude it as a named target until dumped.
  MoonDeep: torogao's registration style matched no extraction pattern,
  so no torogao convention was asserted and every torogao mapping
  stayed conditional. **That premise is now CLOSED (2026-12-01):**
  torogao's registry is mechanically censused **57/57** — the
  toolbench's `forms()` names equal `registry::list_tools()` names
  exactly, counted mechanically — with per-tool JSON input schemas
  in `registry_data.rs`, and its contracts are single-sourced: the
  bench contains no tool implementations and no parameter copies,
  generating each form from the registered tool's own
  `input_schema_json` and delegating invocation to the one registry
  (`torogao_cli::registry::call_tool`) the CLI, MCP, and A2A faces
  all delegate to. The torogao convention is therefore now
  assertable from that census: kebab-case tool names (of record:
  `project-info`, `glb-info`, `scene-info`) grouped by the
  registry's own 7 namespaces (core, p3, p4, p5, audio, physics,
  templates), each tool's contract carried by its schema in
  `registry_data.rs`
  (`~/workspace/dual-usability-rewrites-20261201/TOROGAO-TOOLBENCH-RECORD.md`).
  Torogao mappings in a new harvest no longer stay conditional on
  this point; the MoonDeep run's conditional status stands as its
  historical record.
- **Rule out-of-domain hosts out explicitly** (RE tools, editor
  sidecars, agent runtimes, games) so nobody double-homes an item
  later. Note conceptual siblings (cartone vs the gen-seat broker) for
  the same reason.

## Phase 3 — The mapping (one block per item)

Each item gets: **(a)** its generalized form — what becomes config
(cast lists, thresholds, region maps, paths, schema names) vs what is
universal mechanism; **(b)** its Bloch content label with a one-line
basis (the label attaches to the mechanism AND its data fields — asset
bookkeeping and colour measurement were SFW even though the portraits
are the game's; reaction-system worked examples were NSFW-pure as
recorded); **(c)** the target existing MCP, or an explicit gap;
**(d)** proposed tool names in the host's convention, with the caveat
that a live tools/list dump governs if it contradicts the extraction;
**(e)** effort in lane-days and dependencies.

MoonDeep outcomes, as the shape to expect: the four tools' mechanisms
→ ardor (M-1…M-4, M-6, M-7: registry, colour/pupil, sheet, clip
verify, rig instruments, verdict-pack assembly — ≈8–11 ld); the
lessons themselves → bloch through its EXISTING `memory_propose` →
`memory_promote` gated path, no new tools (M-5 — check for an existing
gated home before proposing any tool); clip-authoring cures and export
conventions → the engine's own codebase lanes, not MCP tools (M-10);
media QA → stays a skill (M-8). Total ≈10–14.5 ld, zero new servers.

## Phase 4 — Forks to the Owner

Genuine host or label choices are the Owner's, walked **one at a
time**, each with cost, evidence, and a recommendation (decision-walk
discipline). MoonDeep's four, as the type specimens: F-1 clip-verify
host, ardor vs torogao (format owner vs placement ruling; rec: ardor,
format spec cited not forked); F-2 rig-instrument host, ardor vs
blender-gate (lane of the WORK governs, not the tool's content label;
rec: ardor); F-3 skill graduation (stays a skill unless a freeze needs
a decide()-class gate; rec: revisit at freeze planning); F-4 NSFW-pure
lessons (stay in-lane as recorded vs gated SFW re-extraction; rec:
leave as recorded — the ledger itself already serves them estate-wide).

## Phase 5 — Sequenced implementation lanes

- **Lane A first (verification, ~0.5 ld):** dump the live tools/list of
  every host whose convention was UNVERIFIED or partially extracted;
  confirm or correct every naming claim in the mapping BEFORE any name
  is finalized. The dump governs.
- **Lanes B…G:** one mapping cluster per lane, in dependency order
  (registry before the pack builder that composes it; colour before
  nothing depends on it — read the mapping's dependency notes, don't
  re-derive them). Each lane: local commits, the host repo's own
  gates, planted-error positive controls per the verifier clause.
- **Held items stay held, by name:** unmappable spikes (until their
  RECORD lands), graduation questions (until their trigger event),
  engine-codebase items (owned by that programme's lanes).
- **Pushes** follow the standing per-push boundary (D-1304) unless a
  night authorization names this work; a mapping never carries push
  authority of its own.

## When NOT to harvest

- **One-off experiments.** A lane built to answer one question, whose
  mechanism nobody expects a second game to need, is a record, not a
  harvest item. Write its RECORD well and stop.
- **Unverdicted spikes.** No RECORD, no verdict → unmappable (the
  holdout-cascade rule). Harvesting a spike early freezes a guess into
  a tool name.
- **Register facts and art directions.** Per-character values, style
  explorations awaiting the Owner's eye, and picks not yet locked are
  game data. They get a registry entry in the game, not a tool in the
  fleet.
- **Mid-flight production with no ripe pile.** If the ledger is thin
  and the tools are still changing shape weekly, the harvest maps a
  moving target. Wait for the milestone.

## Consumers

- **The next game's first week** — its lanes open the host MCPs and
  find the previous game's mechanisms already there, named as that
  fleet names things.
- **The lessons ledger loop** — lanes read the ledger before building
  and append before closing; the harvest is what periodically promotes
  the ledger's mechanisms into tools and its SFW lessons into bloch.
- **Freeze/ship planning** — the mapping's held items (graduation
  forks, unverdicted spikes) are the checklist of what a freeze must
  rule on.
