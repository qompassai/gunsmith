# VENDOR — API and Interface Design

Status: **LIVE** — installed and searchable as a general skill in
`~/workspace/custom-skills/api-and-interface-design/` (verified by
skill search, 2026-12-01, U-INFRA lane). This corrects the earlier
line here, which read "STAGED FOR PAX'S GATE — not installed, not
landed anywhere": that was true at staging time (2026-10-21) and
false by the 2026-12-01 skill-library audit (A-INFRA, drift D1),
which found the skill present and searchable in the live tree. The
estate-adaptation notes below are retained as the staging record;
adaptation #1's "lands as a reference … not as a general triggerable
estate skill" describes the staging intent, not the installed state —
the skill in fact sits live in its upstream form, and any re-home or
retirement decision on that basis is the Owner's, not this file's.

Amendment 2026-12-01 (U-INFRA lane): SKILL.md §Hyrum's Law pointed at
a `deprecation-and-migration` companion for "how to safely remove
things users depend on". No such file or skill exists in this
directory or anywhere in the estate skill tree (searched
2026-12-01), so the dangling reference was removed and the bullet
made self-contained; the removal is recorded here per estate
practice.

## Identity

- Skill: API and Interface Design (frontmatter `name: api-and-interface-design`)
- Author / publisher: Addy Osmani (`addyosmani` on GitHub and mcprush)
- mcprush listing: "API and Interface Design", 3.7k context cost, Free, licence
  shown as MIT on the detail page (verified against the source repo below,
  not taken from the listing).

## Source

- Repository: https://github.com/addyosmani/agent-skills
- Skill path in repo: `skills/api-and-interface-design/SKILL.md`
  (the folder contains SKILL.md only — no scripts, no supporting files)
- Pinned commit: `aeac41d4d005999432bb7312f7ff06383a91d59d` (repo HEAD at
  retrieval; the clone's HEAD matched the commit shown on the repo page)
- Retrieval date: 2026-10-21
- Retrieval method: `git clone --depth 1` of the repository; SKILL.md copied
  byte-unmodified into this staging folder (14,886 bytes). The repo LICENSE
  file is staged alongside it.

## License — verified from the source repo

- MIT License. The repository carries a root `LICENSE` file whose first lines
  read "MIT License / Copyright (c) 2025 Addy Osmani", and the repo page's
  license block states MIT. Attribution is preserved by staging the LICENSE
  file next to the skill, unmodified.

## Doctrine check (estate stop rule)

Full text read before staging. Content is API/interface design guidance only:
contract-first design, consistent error semantics, boundary validation,
additive evolution, idempotency-key discipline, naming, red flags,
verification checklist. Nothing instructs skipping confirmations, exfiltrating
data, force-pushing, or bypassing any gate. No conflict found — staged in
full.

## Estate adaptation required before landing (Pax applies at gate time)

1. Lands as a **reference for MCP tool-surface design work** — slipway,
   tackle, broadside, atelier — not as a general triggerable estate skill in
   its upstream form. The transferable core for the estate: tool input/output
   schemas are contracts; one consistent error shape across tools; validate
   at boundaries (caller input and third-party responses are untrusted data);
   additive-only schema evolution; state-changing tools honour an
   idempotency key or are documented unsafe to retry.
2. The upstream pack's per-skill bundle does not include the repo-level
   `references/` checklists (upstream tracks this gap as its issue #361). If
   Pax wants the checklists, vendor them separately from the same pinned
   commit; do not pull them from a moving HEAD later.
3. Web/REST examples (HTTP status tables, TypeScript interface patterns) stay
   as reference colour; the estate binding is the MCP tool surface, where
   "endpoint" reads as "tool" and "response shape" reads as the tool's result
   schema.
