---
name: local-tiger-style-mcp
description: "Write or review MCP servers and tools in the Owner's Tiger Style: safety-first MCP standard with bounded tool surfaces, complete schemas, annotations from birth, and explicit error, timeout, and security contracts. Use when writing, regenerating, refactoring, or reviewing MCP servers — tool counts, tool schemas, annotations, error contracts — for any estate MCP (ardor, atelier, bloch, broadside, eigenstyle, fathom, lovense, lumen, lupin, neemu, periscope, phaedrus, phlow, seahawk, slipway, theodolite, torogao, torori). Trigger keywords: MCP, Model Context Protocol, tools/list, inputSchema, outputSchema, tool annotations, readOnlyHint, MCP Inspector, trigger-scoped loading, EFLO. See references/TIGER_STYLE_MCP.md for the full guide."
content_label: sfw
metadata:
  evidence:
    strength: independent
    supporting-families: 2
    maturity: corroborated
---


# Tiger Style MCP

## Purpose

Apply the Owner's Tiger Style standard to Model Context Protocol servers
and tools. Priority order, always: **Safety > Performance > Developer
Experience.** The full guide lives in
[references/TIGER_STYLE_MCP.md](references/TIGER_STYLE_MCP.md); this
file is the operational core. When the two disagree, the full guide
wins.

**Normative language.** **MUST** and **MUST NOT** are release-blocking.
**SHOULD** is the default; a departure needs a written reason in the
server's program document. **MAY** names an allowed option. A feature
optional under MCP can still be mandatory here. These rules apply to
every new estate server and tool, every material change to an existing
tool surface, and the release gate at which a surface is called
conforming; they do not retroactively make an existing server
conforming.

**Companion skill.** This skill states the build rules. The gate
mechanics — live probe, strict schema validation, declared-versus-live
drift diff, declared-versus-detected access comparison — live in
`local-mcp-contract-testing`; run that gate, don't re-derive it here.

**Corpus generation.** Tools and pipes that write asset records
carry a second codified layer — the D-865 metadata stamp, lane
refusals, genesis pinning, the flash gate, keeper chains, OPST
lesson context, and the modern-era probe shape — in
[references/CORPUS-GENERATION.md](references/CORPUS-GENERATION.md).
Read it before building or reviewing anything that produces
assets.

**Normative basis (current).** The estate's standing build standard is
**rmcp** as the fleet implementation for Rust MCPs, serving the
**modern era ONLY (protocol version 2026-07-28)** — dual-era/legacy
support is dropped fleet-wide (Owner ruled 2026-10-27, D-113;
MEMORY.md). New estate MCPs are built on rmcp against the modern era;
the MCP specification 2025-06-18 text cited in the guide's Evidence
section remains as history of where the rules were first read, not as
the standing basis.

**Client-shape rule.** Do not design for a terminal UI as though it
were the protocol. MCP mandates no user interaction model and tools
are model-controlled; build the contract so any conforming client —
desktop, IDE, web, embedded, headless — can present and call it.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-mcp/SKILL.md (~4047 est. tokens)
- references/CORPUS-GENERATION.md — 6833 bytes
- references/TIGER_STYLE_MCP.md — 19245 bytes
- skill.yaml — 959 bytes
