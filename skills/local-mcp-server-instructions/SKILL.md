---
name: local-mcp-server-instructions
description: >-
  Author and wire the MCP server `instructions` string on estate MCP
  servers: front-load the single most important rule into a
  self-sufficient first line of at most 250 chars, keep the whole
  string at or under the 2,048-char client truncation ceiling, plain
  prose for purpose and short imperative lines for rules, call rules
  paired with skip rules, embed the text with include_str! from
  src/instructions.md and set it in get_info, and ship the limits
  test (non-empty / total ≤2,048 / first line ≤250 / no nonexistent
  tool names). Use when wiring MCP instructions, drafting or redrafting
  a server's instructions string, fixing an over-limit or single-line
  instructions string, or reviewing a capability doc's §1 draft.
  Trigger keywords: MCP instructions, server instructions, get_info
  instructions, wire MCP instructions, instructions.md, include_str!,
  2048 chars, first line 250, Context7, deferred server.
license: Apache-2.0
metadata:
  evidence:
    strength: independent
    supporting-families: 3
    maturity: corroborated
  content_label: sfw
---

# MCP Server Instructions — the authoring pattern

One job: every estate MCP server carries an `instructions` string
that still steers the model correctly **after the worst client
truncation the fleet knows about** — because the string is written
for that truncation, embedded as a file, set in `get_info`, and held
inside its limits by a shipped test, not by care.

## References index

Load this body first; open references on demand.

- `references/survey-evidence.md` — the 2026-12-11 fleet survey of
  `instructions` in the wild (GitHub, Context7, Everything, Tavily,
  Cloudflare Radar/Container, Firecrawl, and the absence evidence):
  the client-truncation facts, the Context7 A/B finding, and what
  the good examples share. Read it before citing survey numbers or
  re-deriving the limits.
- `references/shipped-limits-test.md` — the template's shipped test
  verbatim in substance (the three Convention 1 tests from
  `src/server.rs` on branch `pax/wannier-mcp-capdoc-20261211`) plus
  the template's skeleton string. Read it when implementing the
  test in a server that does not inherit the template.

Sources of record: the survey
(`~/workspace/mcp-instructions-survey-20261211/SURVEY.md`), the
template's authoring guidance
(`template/docs/INSTRUCTIONS-AUTHORING.md` on primo branch
`pax/wannier-mcp-capdoc-20261211` @ 6d7e07e, wannier
rmcp/mcp-app-repo template), and the capability-doc format spec §1
(`~/workspace/user/files/format-bulleted.md`). Companion skills:
`local-tiger-style-mcp` states the general build rules for estate
MCPs; this skill owns only the `instructions` field.
`local-agent-cards` is about A2A agent cards, not this wire feature.

## The limits (client behaviour, not style preference)

- **Total ≤ 2,048 chars.** Claude Code truncates server
  instructions at 2,048 characters (recorded in Context7's source
  comments; survey §2). Anything past the ceiling is
  client-dependent — treat it as unsaid.
- **First line ≤ 250 chars, and self-sufficient.** Codex shows
  only the first line — 250 chars of it — for a deferred server's
  instructions (survey §2). A model that sees nothing else must
  still behave correctly: the first line carries the single most
  important rule, its tool, and its skip rule.
- Count in **chars**, not bytes (the shipped test uses
  `chars().count()`); an em dash or accented letter is one char.

## The authoring pattern

1. **Audience: the model, not the human reader.** Write in the
   imperative ("Call X before …", "Skip it when …"). No marketing
   copy, no README prose, no human-facing description of the
   project.
2. **Line 1 is the contract.** Front-load the single most
   important rule into the first line, with its skip rule attached
   ("Call dashboard_data before answering anything about this
   server's current data — skip it when the question does not need
   the server's current data."). If the server has a safety rule,
   the safety rule is line 1.
3. **Shape: plain prose for purpose, short imperative lines for
   rules, no heavy markup.** One short prose paragraph may state
   what the server is and what its tools return; the rules are one
   imperative per line. No markdown headings, no tables, no nested
   lists — they spend the 2,048 budget on structure the model does
   not need and break under first-line truncation. (The survey's
   manual-length counterexamples — GitHub's per-toolset assembly,
   Radar's ~4,600 chars — are platform surfaces far past the
   estate's per-server budget; they are evidence for what the
   field can carry, not the estate pattern.)
4. **Encode what schemas cannot.** Cross-tool ordering and
   selection rules (which tool first, which tool instead),
   non-obvious semantics a tool's parameters do not express,
   environment facts the model cannot discover from the tool list,
   and failure behaviour: when to stop, when not to retry, what to
   disclose.
5. **Every call rule pairs with a skip rule.** Over-calling is the
   failure mode the field exists to prevent. State when to call
   and when not to call in the same breath. Context7's hosted A/B
   test is the measured stake: a first line carrying both rules
   raised docs-query usage from 17.1% to 33.3% (survey §2).
6. **Failure behaviour is stated.** What an error result means,
   whether to retry (and what must change before a retry), and
   what to tell the user about what was not checked. A refusal is
   named as a gate working, not an error to route around, where
   the server has named refusals.
7. **Name only tools that exist.** Every tool name in the string
   must appear in the server's own live tool list. The fleet's
   capability-doc drafting caught a draft naming a tool that does
   not exist (bloch's draft `memory_file_inbox`; filing is
   `memory_propose`) — the shipped test below makes that class
   impossible.
8. **Describe the installed server, not the roadmap.** Tool
   names, file trees, and surfaces are stated as the live build
   serves them. When a landed change alters what the string
   describes, the string is re-drafted in the same act (the bloch
   `.ai/` → `.agents/` dual-read maintenance note is the pattern).

## The wiring (estate convention — template Convention 1)

1. Author the string as its own file: `src/instructions.md` in the
   server crate (rendered servers: from
   `template/src/instructions.md.jinja`).
2. Embed it at compile time and set it in `get_info`:

   ```rust
   pub const INSTRUCTIONS: &str = include_str!("instructions.md");
   // in get_info:
   info.instructions = Some(INSTRUCTIONS.to_string());
   ```

   No inline string literal buried in the handler, no runtime file
   read: the file is the authored artefact, the binary carries it
   verbatim, and a diff of the file is a diff of what every client
   session reads.
3. Ship the limits test in the same commit (next section). A
   server whose instructions are wired without the test is not
   done — the fleet's pre-test strings drifted to 2,282 chars
   (gunsmith) and to single lines of 1,435–2,017 chars whose first
   250 chars cut mid-description (seahawk, netorare, wannier,
   boudoir, qonfig, twilight, ache, lumen, eigenstyle in the
   2026-12-11 capability-doc rollout).

## The shipped limits test (non-negotiable)

Three tests, at the bottom of `src/server.rs` in the template;
full text in `references/shipped-limits-test.md`:

1. `instructions_are_present_and_within_limits` — non-empty after
   trim; `chars().count() ≤ 2,048`; first line
   `chars().count() ≤ 250`.
2. `instructions_first_line_is_self_sufficient` — the first line
   contains the server's key tool name (the template asserts the
   skeleton's `dashboard_data`; each server asserts its own key
   tool/rule token).
3. `instructions_name_only_real_tools` — tokenise the string on
   non-identifier characters; every token containing `_` (the
   tool-name shape) must equal a name in `tool_definitions()`.

Adapt test 2's token and test 3's tool-list source to the server;
never weaken tests 1's numbers. 2,048 and 250 are client facts,
not estate taste.

## Drafting procedure

1. Read the server's capability doc §1 if one exists — the wave's
   drafts live there, with their two counts recorded. Verify the
   draft against the **live** tool list before wiring; drafts have
   named nonexistent tools before.
2. Write line 1 first. Test it alone: shown nothing else, would a
   model call the right tool, skip it correctly, and respect the
   server's hardest rule?
3. Add the purpose prose (one short paragraph at most), then one
   imperative line per remaining rule: ordering, semantics,
   environment facts, failure behaviour.
4. Count: total chars and first-line chars, mechanically. Both
   counts are recorded in the capability doc §1 ("Counts: N chars
   total; first line M chars").
5. Wire via `include_str!`, add the three tests, run them.
6. Probe the live server (`server/discover` / initialize result)
   and confirm the served string is byte-identical to the file.

## Anti-patterns (all observed in the fleet, 2026-12-11)

- **The one-line string.** A single line of 615–2,017 chars: the
  first-250 window cuts mid-sentence and the safety rule that sat
  past it (ache's "Output is off by default", twilight's ungated
  gate rule, qonfig's safety rules) is exactly what a truncating
  client loses.
- **Over the ceiling.** 2,282 chars (gunsmith) — everything past
  2,048 is a coin flip per client.
- **Description instead of rules.** A string that only says what
  the server is (qudit's 226-char description-only string; ghost's
  119-char single-rule string) spends the field without steering
  behaviour: no call rule, no skip rule, no failure behaviour.
- **Stale surface.** Instructions describing tools, profiles, or
  surfaces the served build does not offer (seahawk's string
  walking GUI/vision rules for tools its core profile never
  lists). The string describes the launch the client actually
  makes.
- **README voice.** Purpose prose written for a human browsing a
  repo. The model is the only reader; write for it.
