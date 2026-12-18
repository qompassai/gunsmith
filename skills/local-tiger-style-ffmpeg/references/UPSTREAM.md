# Upstream attribution

Portions of this skill's discipline were adapted from
**kajisho5/ffmpeg-skill** — a local FFmpeg toolset for coding agents
(42 typed tools, a machine-readable contract, and an MCP server),
read at commit `b9c8c94d49862911c46faf907dc772f6d6a08d11`
(2026-11-27):

- Repository: https://github.com/kajisho5/ffmpeg-skill
- License: MIT License (full text in the upstream repository's
  `LICENSE` file)
- Copyright: the ffmpeg-skill authors (kajisho5)

What was adapted (ideas and shapes, re-implemented in the estate's
own form — no upstream code or MCP server is vendored here):

- **SPEC (Self-Producing Execution Contract):** a tool's input
  schema is derived at runtime from the same parser that defines
  its CLI, never hand-maintained beside the implementation
  (guide §22; reference: `scripts/delivery-check.py --contract`).
- **The verify-after-edit result shape:** structured result with
  `output_identity`, named verification steps, stable error kinds
  (guide §23).
- **Delivery checks:** named profiles, PASS/WARN/FAIL rows with
  measured vs expected and a fix per failure, fail-closed on
  unmeasurable facts (guide §24; reference:
  `scripts/delivery-check.py`). The profiles shipped here are the
  estate's own delivery targets, not upstream's platform table.
- **Plan before encode:** dry-run/plan with fingerprinted inputs,
  and destination protection — a destination matching a declared
  input is refused; replacing an output needs explicit consent
  (guide §25; reference: `scripts/reframe.sh`).
- **Capability detection:** declared capabilities resolved against
  the machine build as available / missing / unknown, with unknown
  never reported as available or as missing (guide §26).
- **The reframe/fit converter shape** (aspect fit by pad, crop, or
  blurred fill; exact size; fps conform) as `reframe@1` (§4).

Adaptation record: `~/workspace/ffmpeg-skill-adapt-20261127/RECORD.md`
(delta table, per-delta validation on primo, gates).
