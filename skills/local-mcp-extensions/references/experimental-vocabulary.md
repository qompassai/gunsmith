# Experimental vocabulary notes — annotations, interceptors, variants

Sources: the primary-source reviews of
`modelcontextprotocol/experimental-ext-tool-annotations`,
`modelcontextprotocol/experimental-ext-interceptors`, and
`modelcontextprotocol/experimental-ext-variants` recorded in
the Apps skill's `references/primary-sources.md` §§5, 8, 12.
All three repos: Apache-2.0. Nothing in this reference is
adopted; it exists so the vocabulary is named once, correctly,
and lanes do not invent parallel terms.

## Tool annotations — the vocabulary that converges with `verification.tool_classes`

Status as found: experimental incubation for the Tool
Annotations Interest Group; explicitly NOT official spec.
SEP-1913 was split into two draft-skeleton extensions:

- `io.modelcontextprotocol/trust-annotations` — a small wire
  vocabulary (`sensitive` / `untrusted`) on result `_meta`, plus
  the `evidenceRef` pointer.
- `io.modelcontextprotocol/action-metadata` — `inputMetadata` /
  `returnMetadata` / outcome classifiers including
  `requires_review` (ex-SEP-2061).

Concrete labelling models live as interchangeable **schemes**
behind `evidenceRef` (FIDES `ifc.fides.v1` is the worked
example; `data-class.v1` from the SEP-1913 taxonomy is a
candidate) — rich labelling stays out-of-band, never baked into
the wire.

**The estate convergence:** this split is the point the
registry RATINGS ruling's reserved `verification.tool_classes`
converges with. The naming alignment is recorded before either
side hardens. No estate tool carries any annotation today;
adopting any of it is a registry-lane act, and a §4 conversion
where it changes an existing tool's shape. Explicitly out of
scope upstream, recorded so no estate lane reinvents them:
`maliciousActivityHint` and annotation propagation rules.

## Interceptors (SEP-2624, experimental)

"Interceptors" is the upstream name for protocol middleware —
interception of MCP traffic between client and server. The
estate's neighbouring mechanism is **phlowgard**, a separate
lane with its own discipline; this note fixes only the
vocabulary mapping so documents do not conflate the two.
Status as found: C# implementation in progress, Go / Python /
TypeScript planned — reference implementations pre-1.0 in every
language. No estate adoption.

## Variants (SEP-2053, experimental) — track-only, confirmed

Per-model / per-context tool-surface variants. Track-only,
confirmed at the 2026-12-09 review: every SDK implementation
in the repo is listed "Planned" (Go, Python, TypeScript), with
only Go example servers present — there is no implementation to
adopt. Independently, per-variant tool descriptions would
collide with the Apps pattern's no-capability-branching rule
(one tool, byte-identical text) until a §4 trial-and-compare
said otherwise. **Re-check trigger:** any implementation
leaving "Planned" at the next family review reopens this note;
nothing else does.

## Conformance

Draft-skeleton and experimental material carries no scored
conformance scenarios (SEP-1730), and the estate claims no
proof for any of it: nothing is adopted, so there is nothing to
prove. If a scheme behind `evidenceRef` is ever adopted by the
registry lane, that lane names its substitute proof in its
record at adoption time.
