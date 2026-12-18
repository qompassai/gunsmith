# Category facet for the estate skill index

`skill-categories.json` in this directory is the live category manifest:
every custom skill carries one primary category (plus optional secondary
cross-references) from the estate taxonomy of 22 categories.

- Assignments of record: `~/workspace/skill-taxonomy-20261206/scripts/taxonomy.py`
  (estate-authored data; the manifest is generated, never hand-edited).
- Rebuild: `python3 ~/workspace/skill-taxonomy-20261206/scripts/build_manifest.py`
  (writes this copy and the lane copy byte-identically; fails closed on
  any coverage disagreement).
- Verify: `python3 ~/workspace/skill-taxonomy-20261206/scripts/audit.py`
  must print AUDIT PASS before the facet is relied on.
- Maintenance rule: a new skill is not admitted until it has a PRIMARY
  line in taxonomy.py and the audit passes. A skill with no category is
  a build failure, not a backlog item.
- Shape source: VoltAgent/awesome-openclaw-skills category facet
  (REPORT-BATCH5.md §4, ADAPT-SHAPE-ONLY). Zero skills and zero
  catalogue data were imported; categories describe mechanism only.
- Dual service (amendment, 2026-12-06): this manifest serves
  **routing as well as trust**. The `local-router-fingerprint` skill
  scopes its candidate sets solely from these categories (selected
  via a project's `estate-project-fingerprint/1` fingerprint), so a
  category change is also a routing change: re-run the router probe
  suite (`local-router-fingerprint/scripts/run_probes.py`) after any
  rebuild that moves a skill's primary category, and treat a probe
  regression as a facet defect, not a router defect.
