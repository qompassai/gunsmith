# Survey evidence — `instructions` in the wild (2026-12-11)

Source of record: `~/workspace/mcp-instructions-survey-20261211/SURVEY.md`
(GitHub code search + file reads against the official
`modelcontextprotocol/servers` collection and widely used third-party
servers, 2026-12-11). This file is the digest the skill body rests
on; cite the survey, not this digest, in programme records.

## Client-truncation facts (the limits' basis)

- **Codex** shows only the **first line** of a deferred server's
  instructions, truncated at **250 chars**. Recorded in the source
  comments of Context7's `server-instructions.ts`, whose
  `CODEX_FIRST_LINE` constant exists for exactly this reason: the
  first line carries both the call rule and the skip rule.
- **Claude Code** truncates server instructions at **2,048 chars**
  (same source comments).
- **Context7 A/B finding:** a hosted A/B test of the engineered
  first line raised docs-query usage from **17.1% to 33.3%** — the
  measured evidence that the first line is a product surface, not
  documentation. GitHub independently keeps a
  `DISABLE_INSTRUCTIONS=true` env var for A/B baseline testing —
  evidence a second major server measures the field's effect.

## Who sets the field (8 families found)

| Server | Shape | Lesson |
|---|---|---|
| GitHub (Go) | Base block (~950 chars) + per-toolset fragments assembled at startup; ~5,500+ with all toolsets | Platforms compose; products write one static string |
| Context7 (TS) | ~1,550 chars, plain prose + two bullet lists, no headings | The deliberately engineered exemplar: call rule + skip rule, priority clause, failure behaviour |
| Everything (official, TS) | ~2,950 chars, standalone markdown doc loaded at startup | Reference-server thoroughness; documents the test surface rather than steering a workflow |
| Tavily (TS) | ~430 chars, one prose paragraph | Shortest complete example: instructions as a working *method*, not a tool catalogue |
| Cloudflare Radar (TS) | ~4,600 chars, full markdown manual | Teaches non-obvious API semantics (positional array mapping) schemas cannot express |
| Cloudflare Container (TS) | ~2,400 chars, markdown with headings | Environment facts + tool-selection guidance + hard retry/stop rules |
| Cloudflare deprecated apps | 184-char single-sentence redirect | The field as migration signpost; no usage guidance at all |
| Firecrawl (TS) | ~1,900+ chars, one dense prose paragraph | Tool-selection map by question type + read-only disclosure + billing terms for the model |

## Absence evidence

Microsoft Playwright MCP, the official reference servers
(Filesystem, Sequential Thinking, Brave Search, Fetch, SQLite),
and Notion set **no** instructions. Adoption is the exception; the
minority that adopts treats the field as measured, A/B-tested
product surface.

## What the good ones share (survey pattern summary)

1. Written for the model, in the imperative; none reads like
   README marketing copy.
2. They encode what tool schemas can't: cross-tool ordering and
   selection, non-obvious API semantics, environment facts,
   failure behaviour.
3. A call rule **and** a skip rule — over-calling is the failure
   mode designed against.
4. Length follows surface complexity, with the hard practical
   ceiling above: front-load the single most important rule into
   the first line; treat anything past ~2k as client-dependent.
5. Platforms compose from fragments and vary per profile;
   single-product servers ship one static, hand-tuned string.
