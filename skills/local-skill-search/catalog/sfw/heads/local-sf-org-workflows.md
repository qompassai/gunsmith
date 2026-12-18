---
name: local-sf-org-workflows
description: >-
  Run Salesforce hands-on work from the terminal with the `sf` CLI against the Owner's orgs — inventory and target the right org, deploy/retrieve metadata in an SFDX project, run Apex tests, query with SOQL, and move data — the loop used to complete Trailhead hands-on challenges in a Trailhead Playground up to (never past) the graded Check Challenge click. Use when the user asks to "do the hands-on part", "deploy this to the playground", "run the module challenge in the org", "query the org", or is working a Trailhead module with an org-based unit. Companion to apex-dev (the in-editor Apex loop) and salesforce-trailblazer (the module queue).
content_label: sfw
---

# sf org workflows

The terminal half of the Owner's Salesforce work: everything a Trailhead hands-on
unit asks an org to *do*, done with `sf` instead of clicks — then parked one
step before the graded action, which is always the Owner's click.

## The boundary (never cross)

- **Playgrounds and dev orgs only.** All deploys, data changes, and test
  runs happen in `trailheadPlayground` or another throwaway org.
- **map-dev is sealed.** It is a production org. No deploys, no writes, no
  challenge checks against it. Read-only `sf org list` / describe-level
  recon at most, and only when the Owner asks.
- **Graded actions are the Owner's.** Never click Check Challenge / Verify in
  Trailhead, never submit quiz answers, never complete superbadge units.
  Your deliverable is: org work done and verified org-side, plus a handoff
  note naming the exact remaining click.
- **No account actions.** No signups, attestations, profile or privacy
  changes, no new playground creation unless the Owner has approved that
  specific step (org provisioning decisions are his — see the status file).


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-sf-org-workflows/SKILL.md (~1635 est. tokens)
- skill.yaml — 864 bytes
