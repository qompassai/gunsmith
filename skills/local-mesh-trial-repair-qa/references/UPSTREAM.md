# Upstream attribution — MeshMend

The trial-repair verdict discipline in this skill is adapted from
**MeshMend**:

- Project: MeshMend (MCP server `meshmend-mcp`)
- Author: Keith-CY
- Registry id of record: `io.github.Keith-CY/meshmend-mcp`, v0.1.0
  (the `io.github.*` convention expands this to the repository
  github.com/Keith-CY/meshmend-mcp; the review read the README via its
  Glama mirror and records the registry id, not a fetched repo URL)
- License: **MIT**
- Source of record for this adaptation: the estate's MCP Registry mesh
  review, `~/workspace/mcp-registry-mesh-review-20261127/REVIEW.md`
  §3.1 (repository read via its Glama mirror, 2026-11-28), which records
  the four-way repairability verdict (ok / repairable /
  partly_repairable / needs_manual_review), the conservative repair
  operation set, the stated non-goals, and the 30 MiB / 250k-triangle
  limits — all carried over as recorded there.

What was taken: the *discipline* — census with every defect counted, a
repairability verdict derived from an in-memory trial repair, the
original never overwritten, fail-closed behaviour, and the conservative
operation set with its honest non-goals. What was NOT taken: the MCP
server itself (not adopted, not installed, not a runtime dependency).
The estate implementation (`scripts/meshcheck.py`) is an independent
stdlib-only Python implementation written for this skill.

Estate additions beyond upstream, stated as such: the fail-closed
`unreadable` verdict with typed reasons; the `mesh-trial-repair/1`
report format in the checker-report/1 spirit (byte-stable, hash-bound);
the ≥4-face shell condition on hole capping; the self-intersection
census with its `not_measured` honesty state; and the repair-write
gating (verdict-gated, input-overwrite refused, capping opt-in on
writes).
