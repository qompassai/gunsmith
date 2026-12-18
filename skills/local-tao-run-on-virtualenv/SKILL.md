---
name: local-tao-run-on-virtualenv
description: Run a Python job locally in a plain virtualenv — no Docker — with durable on-disk job state and a cancellation that is guaranteed to kill the right process. Use for estate Python jobs (training scripts, batch transforms, eval runs) that need supervision, status, and a safe stop.
metadata:
  content_label: sfw
---

<!-- Provenance: adapted from NVIDIA skill `tao-run-on-virtualenv` (github.com/NVIDIA/skills @ 1c25de31e8c7b7beadace9a26f6d733c0cb90b43); per-skill licence not visible in the portion reviewed — repo-level Apache-2.0 (code) / CC-BY-4.0 (docs) applies. Method re-authored; the pattern fits primo, where the estate runs jobs directly rather than in containers. -->

# Local venv job runner

Docker is not a prerequisite for a supervised job. The runner contract:

## State on disk

Each job gets a directory: spec (command, env, working dir), `pid` file, log, status file, exit record. Status is read from the files, never from a supervisor's memory — any tool can answer "what is job X doing" by reading the directory, including after the supervisor dies.

## Launch

Start the job in its own process group from the venv's interpreter, with the environment written into the spec first (device pins, scrubbed CUDA flag vars for build steps, `CUDA_DEVICE_ORDER` where assumed). Record the PID and the process-group id. Verify within seconds that the PID is alive and is the intended interpreter running the intended script — a PID that recycled or a wrapper that exec'd elsewhere is caught here, not at cancel time.

## Cancel — pidfd discipline

Cancel signals the recorded process (via pidfd where available, so a recycled PID can never receive a signal meant for the job) and then its process group for children. Pattern-based kills (`pkill -f …`) are forbidden: they match the cancelling command's own text and other tenants' jobs. After signalling, verify death and write the exit record (`cancelled`, signal, timestamp). A job whose children survive it is reported as such — orphaned GPU processes are a primo incident class, not a footnote.

## Primo notes

Long jobs launch detached so session death doesn't take them; GPU jobs state their card and memory claim in the spec (broker headroom rule applies before launch, not after OOM).
