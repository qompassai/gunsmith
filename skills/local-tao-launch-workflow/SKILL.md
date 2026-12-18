---
name: local-tao-launch-workflow
description: Launch a long-running job (training, batch processing, benchmark campaign) only after a written pre-launch gate passes and the launch record exists — record first, launch second, and classify every failure as infrastructure or program before any retry. Use for any estate job expected to run longer than a few minutes or consume scarce GPU.
metadata:
  content_label: sfw
---

<!-- Provenance: adapted from NVIDIA skill `tao-launch-workflow` (github.com/NVIDIA/skills @ 1c25de31e8c7b7beadace9a26f6d733c0cb90b43); per-skill licence not visible in the portion reviewed — repo-level Apache-2.0 (code) / CC-BY-4.0 (docs) applies. Method re-authored for estate lanes and the primo broker. -->

# Launch gate: record, then launch

## Pre-launch gate (all nine, in writing)

1. Command line / config frozen and hashed or copied into the record.
2. Inputs exist, at the recorded paths, with sizes/hashes where they matter.
3. Output location exists, is writable, and has room (check free space on the target filesystem — on primo, root and bulk2 are different answers).
4. Resource claim stated: GPU(s) by name, expected memory, expected duration; broker/headroom rule satisfied for heavy compute.
5. Environment traps checked: device-order rule, env vars scrubbed for detached builds (`NVCC_PREPEND_FLAGS`/`CUDAFLAGS`), working directory explicit.
6. Kill/cancel method known before launch (exact PID or job handle — never a pattern kill).
7. Log location and the first checkpoint/heartbeat to expect, with a deadline for it.
8. Success condition and failure condition, both observable.
9. The record file exists with items 1–8 filled. **The record precedes the launch, always** — a job whose record is written afterwards is an unrecorded job.

## Failure classification before retry

Every failed job is classified before anything re-runs:

- **Infrastructure**: resource contention, filesystem, network, environment trap, co-tenant. Cure the cause; the program is presumed innocent.
- **Program**: the job's own code/config/data. Fix forward in the open; infrastructure is presumed innocent.

Misclassification is how lanes burn hours re-running broken code on a healthy box, or debugging a healthy program on a wedged one. The classification and its evidence go in the record.

## Detached-launch rule (primo)

Jobs that must survive their launching session are launched detached; a broker job spawned as a session child dies with the session. State the launch shape in the record.
