---
"gunsmith": minor
---

New `slotsync` tool (lib module `slotsync` + thin bin of the same name): `.agents/skills` is the canonical, hand-edited home for a repo's skills and `.claude/skills` is a generated, hash-gated copy (Owner ruling 2027-01-01). `slotsync sync <repo>` rebuilds the generated slot byte-exact from the canonical one — manual read/write copies, never links; generated-only files are removed; each slot's own README.md is slot-owned and never touched. `slotsync check <repo>` recomputes SHA-256 over both trees (slot README.md files excluded; a README.md inside a skill is gated content) and exits nonzero naming every divergent path — missing, extra, or hash mismatch. Symlinks inside a slot are refused outright: estate copies are regular files only. Landing act 2027-01-01 (Owner commission, `.agents`-canonical fleet conversion).
