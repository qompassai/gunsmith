---
name: local-edge-llm-benchmark-performance
description: Benchmark LLM serving performance with token counts cross-validated between the load harness and the server, fixed session discipline, and no comparisons across sessions. Use for throughput/latency claims about Clef or any estate-served model, especially when two tools' numbers disagree.
metadata:
  content_label: sfw
---

<!-- Provenance: adapted from NVIDIA skill `edge-llm-benchmark-performance` (github.com/NVIDIA/skills @ 1c25de31e8c7b7beadace9a26f6d733c0cb90b43); per-skill licence not visible in the portion reviewed — repo-level Apache-2.0 (code) / CC-BY-4.0 (docs) applies. AIPerf method re-authored tool-agnostically; the source skill's venv/pip bootstrap is not carried over (package acts go through estate intake). -->

# Performance benchmarking with cross-checked tokens

## The cross-validation rule

Tokens-per-second is only as honest as the token count. For every benchmark cell, reconcile the harness's token count against the server's own accounting (usage fields, server logs). If the two disagree beyond a stated tolerance, the cell is invalid — publish the disagreement, not an average. Most "impossibly fast" results are counting artefacts (streamed tokens double-counted, prompt tokens included/excluded inconsistently, cached prefixes invisible to one side).

## Session discipline

- A benchmark session is one server process, one configuration, one environment state. Numbers from different sessions are never compared as if they were one experiment — restart effects, cache warmth, and co-tenancy differ.
- Within a session: warm-up cells first (discarded by rule), then measured cells in a fixed order; interleave A/B configurations inside the session when comparing, so drift hits both arms.
- Record the environment in the result file: card, driver, device-order rule, co-running workloads (on primo: broker state), server build hash.

## Reporting

Per cell: request count, concurrency, input/output token distributions (from the cross-checked count), TTFT and inter-token latency as percentiles, throughput as a range across repeats. Any cell failing cross-validation is listed as invalid with its discrepancy — an honest invalid cell is worth more than a clean-looking wrong one.
