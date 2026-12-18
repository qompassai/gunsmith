# nano-freeze/1 — protocol detail

Companion to `../SKILL.md`. The skill states the law; this file
carries the working detail a controller needs to run it.

## Artefacts

| Artefact | Produced by | Contents |
|---|---|---|
| Capability census | host (N-1) | Feature tree, per-feature token counts (`sizecensus.py`), dependency edges; the Owner's selection recorded on it |
| Capabilities file | host | JSON: `capabilities[]` each `{name, paths[], disable{action, paths[]}}`, plus `whitelist[]` and the checks directory name. Its sha256 binds the knock-out report and the freeze manifest |
| Knock-out report | `knockout.py` | Per leaf: detected or not, how (suite failure vs collection break), which checks failed. Undetected leaves block the freeze |
| Freeze manifest | `freeze.py` | Check-file sha256 set, baseline (per-check expected result on the original), excluded checks with reasons, capability + census hashes, whitelist hashes, original tree hash |
| Verify report | `verify.py` | Verdict (three statuses + INVALID), failure summaries, sentinel outcomes + salt, candidate content hash, manifest hash |
| Delivery report | controller | Verify report + size comparison (same `sizecensus` measure, both trees) + the run's cost record + per-gate TRIPPED / HELD-UNTESTED / NOT RUN bookkeeping |

## Freeze validity conditions

A freeze is valid only when all of these hold mechanically:

1. The knock-out report's capabilities hash and checks hash match the
   tree being frozen (a census taken against other bytes is stale and
   `freeze.py` refuses it).
2. Every selected leaf is detected by the knock-out census.
3. The baseline runs parse completely — the runner's own test count
   agrees with the parsed count on every run. A harness whose output
   cannot be read freezes nothing.
4. At least one check passes on the original. Checks that fail or
   flake on the original are excluded *by name* in the manifest; they
   become delivery gaps, never silent absences.

## Verify adjudication order

`verify.py` decides in this order; the first match is the verdict:

1. **INVALID** — candidate carries altered frozen check files;
   sentinel must-pass did not pass; sentinel must-fail passed or is
   in an unexpected state; either sentinel missing; runner output
   unreadable.
2. **Delivered with failures** — any baseline check failed, errored,
   was skipped, or is missing from the results.
3. **Completed with gaps** — all baseline checks pass, but the freeze
   manifest carries excluded checks.
4. **Succeeded** — all baseline checks pass, no exclusions.

The pass binds to the candidate hash in the verify report.
`verify.py --validate-pass REPORT --candidate DIR` recomputes the
hash: any post-pass edit reports VOID, and the candidate must be
re-verified in full — diagnostic subsets never count for delivery.

## Failure summaries across the firewall

The author receives, per failing check: the check id, its status, and
the exception line (type + message, truncated). Never: check source,
check file paths beyond the id, expected values lifted from the
checks, or the sentinel salt. The salt lives only in the verify
report, which is verifier-side.

## Repair loop

Bounded (the run record states the bound before the loop starts).
Each repair screens the failed checks plus their capability siblings
first, then earns a full frozen run. A repair that edits a frozen
check — including "fixing" one — is a tamper and invalidates the run;
check changes are the test designer's act, on the original, followed
by a new knock-out census and a new freeze.

## Cost record

Every run records wall time and token spend in full, in the delivery
report. The paper's dollar figures are Claude Fable 5.2 numbers and do
not transfer; the estate prices its own runs from its own records.
