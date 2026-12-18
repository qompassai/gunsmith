# Tool selection — let the question choose the tool

Reference for `local-create-formal-verification-skill`. This is a
starting map, not a mandate: pick the cheapest tool that answers
the actual question, prefer one the repo's developers can install
and run (user-level, cargo, or Nix — never a container), pin the
version, and say why you chose it in the handoff.

| Question shape | First candidate | Notes |
|---|---|---|
| Can events happen in a bad order? (races, retries, distributed or multi-worker protocols, state machines) | TLA+ with TLC; Apalache for larger/symbolic models | Language-agnostic: you model the design, so the model must be kept true to the code by hand — that sync burden is the cost. Default choice upstream and here. |
| Does this Rust code hold for every input? (memory safety, no panic, overflow, data-structure invariant) | Kani (CBMC-backed, bounded) | Runs on real Rust (MIR). Bounds are part of the result — state them. Harnesses live beside the code. |
| Does this Rust code hold at every size, unbounded? | Verus; Creusot (Why3) as alternative | Proof effort is real work, not a scan. Choose only when a bound is not enough. |
| Concurrency in real Rust code (deadlock, data race, linearizability) | Loom (exhaustive interleavings, bounded); Shuttle (randomised, larger spaces) | Loom is model-checking of the actual code under its own scheduler — often cheaper than a TLA+ model when the code is already Loom-shaped. |
| C / C++ invariant, memory safety | CBMC; Frama-C (ACSL) | Estate C/C++ is Tiger Style with explicit contracts — state the property in the contract's own terms. |
| Parser / format code must never panic or mis-split | Kani harness, or property-based generation (proptest / bolero) against the real code | If no verifier runs on the language, generated-input testing of the *real* code is the honest fallback — never a hand model of the function presented as verification. |
| Protocol / API contract across implementations | TLA+ for the protocol; contract tests (`local-mcp-contract-testing` for MCP surfaces) for the implementations | A model proves the design; it does not prove an implementation follows it. Say which half you did. |
| General proof at every size, cross-language | Lean / Coq / Dafny / F* | Highest cost. Reserve for the property whose failure is catastrophic and whose bound-free form is the actual requirement. |

## Fallback honesty

Generated-input testing (proptest, fuzzing) is not formal
verification, and the generated skill must not call it that. It is
the right answer when no verifier exists for the language or the
budget does not carry a proof — labelled as testing, with the
generation strategy and run count stated.

## Bounds are part of the verdict

Every bounded result names its bound (loop unwinds, model size,
interleaving count, input length). A pass without a stated bound
is an incomplete report.
