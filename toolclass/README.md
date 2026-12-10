# toolclass — the registry per-tool risk classifier

The estate instrument of record for RATINGS.md §4.8
(`qompass-registry-design-20261209`): it populates the registry's
reserved `verification.tool_classes` key (ADDENDUM A2) from a
gunsmith census export.

**Posture (DECISION-RULED `registry-ratings-evidence-rule`):**
check-by-check evidence, never a composite grade. A classification
states what a tool *can reach* — the OWASP MCP Top 10 (2025) IDs its
capability implicates, each with a one-line `basis` naming the
capability and the exact census evidence (field pointer + matched
signal) that grounds it. It is never a judgement of how dangerous
the estate considers the tool.

## What it consumes and emits

- In: a `gunsmith-census-export/1` document (gunsmith's T0 census
  export). Per-tool evidence is what that export carries: the tool's
  name and its purpose text from the member's live surface index.
  Purposes are census summaries (truncated at ~160 chars by the
  census counter); a capability stated only beyond the truncation
  point is invisible to the classifier. The failure direction is
  under-classification, never invention.
- Out: a `tool-classes/1` document — the ruleset (self-describing,
  with every signal listed), per-member per-tool classifications
  with full evidence, per-skill AST check states, the registry
  projection (`verification_tool_classes`, see CONSUMPTION.md), and
  a counts summary.

## Honest partial states

- Member `unprobed`: the census could not probe the member's live
  surface (spawn failed, no card, no invocation). The census's own
  reason is carried verbatim; no tool classes are asserted.
- Member `no-tool-surface`: a CLI member (census code `GUN-CLI`) —
  it serves no MCP tool surface; that is a census fact, not a gap.
- Tool `no-signal`: probed, and no ruleset signal fired on its
  name + purpose. The registry projection posts it with an empty
  class list — a dated negative, not an absence.
- Skill checks `evidence-incomplete`: §4.8 names three AST facts as
  census-derivable (AST03 allowed-tools breadth, AST05 external
  instruction references, AST07 content-hash pinning). The current
  export carries none of those fields, so every skill check reports
  the exact missing field. When a future export carries them, the
  same checks classify from them; the ruleset does not change.

## The ruleset

Versioned (`ruleset_version`, currently `"1"`); the version rides
in every output document. Six capability rules (R-CRED → MCP01,
R-PRIV → MCP02, R-INSTALL → MCP04, R-EXEC → MCP05, R-INGEST →
MCP06, R-SHARE → MCP10). Four MCP classes are deliberately never
assigned per tool (MCP03/07/08/09 — server- or fleet-level
properties, or circular from a tool's own description); the output
document names them with reasons so the absence is a decision.

Signal discipline, learned from the fleet corpus: bare words are
not signals. "token" fires only in credential phrases ("access
token", "token validation") — token budgets are not credentials.
"shell" fires only as "shell command" or a name token — an "engine
shell" is not host execution. A purpose that states its own bound
("never arbitrary argv") is followed as written.

## Commands

```
toolclass classify --export EXPORT.json [--out OUT.json]
toolclass merge    --snapshot SNAPSHOT.json --classes CLASSES.json [--out OUT.json]
toolclass ruleset
```

The classifier is a pure function of its input (no clock, network,
or filesystem): two runs over the same export are byte-identical,
and `checked_at` in the output is the census snapshot's own
timestamp.

## Home

A standalone crate in the gunsmith repository (branch
`pax/toolclass-20261209` off gunsmith main `c25a53a`), deliberately
not a gunsmith tool: gunsmith's surface is the census; the
classifier is a separate instrument of record whose output the
census's consumers carry (§4.8). It shares no code with gunsmith
and perturbs none of its branches in flight.
