# The shipped limits test — template Convention 1

Source of record: primo branch `pax/wannier-mcp-capdoc-20261211`
@ 6d7e07e, wannier cell `cells/rust/templates/rmcp/mcp-app-repo`,
`template/src/server.rs.jinja` (tests at the bottom of the file)
and `template/src/instructions.md.jinja` (the skeleton string).
Fetched firsthand 2026-12-11. The test text below is the template's,
in substance verbatim; adapt only the two named server-specific
points when porting it into a real server.

## The embedding

```rust
/// The server instructions (Convention 1): authored in
/// `src/instructions.md`, embedded at compile time, and set in
/// `get_info` below. The tests at the bottom of this file enforce
/// the surveyed pattern — non-empty, at most 2,048 chars total,
/// first line at most 250 chars and self-sufficient, and no tool
/// names that do not exist in this server's tool list.
pub const INSTRUCTIONS: &str = include_str!("instructions.md");

// in get_info:
info.instructions = Some(INSTRUCTIONS.to_string());
```

## The three tests

```rust
#[test]
fn instructions_are_present_and_within_limits() {
    assert!(
        !INSTRUCTIONS.trim().is_empty(),
        "instructions must be non-empty"
    );
    assert!(
        INSTRUCTIONS.chars().count() <= 2_048,
        "instructions exceed the 2,048-char client truncation ceiling: {} chars",
        INSTRUCTIONS.chars().count()
    );
    let first_line = INSTRUCTIONS.lines().next().unwrap_or_default();
    assert!(
        first_line.chars().count() <= 250,
        "first line exceeds 250 chars: {}",
        first_line.chars().count()
    );
    // …
}

#[test]
fn instructions_first_line_is_self_sufficient() {
    // The first line alone must carry the key rule: the call, the
    // tool it names, and the skip rule — a client may show
    // nothing else of a deferred server.
    let first_line = INSTRUCTIONS.lines().next().unwrap_or_default();
    assert!(
        first_line.contains("dashboard_data"), // ← server-specific: the key tool
        // …
    );
    // …
}

#[test]
fn instructions_name_only_real_tools() {
    let real: Vec<String> = tool_definitions()
        .iter()
        .map(|t| t.name.to_string())
        .collect();
    for token in INSTRUCTIONS.split(|c: char| !c.is_ascii_alphanumeric() && c != '_') {
        if token.contains('_') {
            // … token has the tool-name shape …
            assert!(
                real.iter().any(|name| name == token),
                "instructions name a tool that does not exist: {token}"
            );
        }
    }
}
```

Server-specific adaptation points, and only these:

1. Test 2's asserted token(s): the server's key tool name (and, by
   reading, the skip rule's presence — the template asserts the
   tool token mechanically; self-sufficiency of the rule as a
   whole is an authoring judgement the drafter records).
2. Test 3's tool-list source: whatever function/accessor the
   server builds its `tools/list` from (`tool_definitions()` in
   the template).

The numbers in test 1 — 2,048 total, 250 first line — are client
facts and are never adapted.

## The template skeleton string (shape exemplar)

First line 194 chars in the rendered template; call rule + skip
rule in line 1, then purpose prose, then currency and failure
lines, one rule per line:

```
Call dashboard_data before answering anything about this server's current data: it returns the complete data document as text — skip it when the question does not need the server's current data.
{{ project_name }} serves one data document (a title plus items, each with a name, a state, and an optional detail) in two forms: …
The document is re-read from its source on every call, so a result always reflects the current data. Do not cache an earlier result and present it as current; call dashboard_data again instead.
If dashboard_data returns an error result, read the message and stop: the document was refused whole (missing, oversize, or the wrong shape). Do not invent its contents, and do not retry the same call unchanged.
```

## Template gates the pattern passed (Stream A, 2026-12-11)

Both template variants rendered from 6d7e07e: `cargo test` 31
passed / 0 failed per variant (was 25/0; +6 new shipped tests
including the three above), clippy/fmt rc=0, nix flake check +
build rc=0 per variant. Record:
`~/workspace/mcp-capability-docs-rollout-20261211/RECORD.md`,
Stream A acceptance.
