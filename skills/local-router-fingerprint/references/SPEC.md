# Estate project fingerprint — routing pre-filter spec

**Status:** design + demonstrator (2026-12-06); **amended and landed
as the `local-router-fingerprint` skill (follow-on, 2026-12-06)** —
Amendment A (relative-floor fallback, §4) and Amendment B (language
refinement, §4) are part of this spec as amended; §7 records what
landed. Commissioned by the Owner's
ADAPT-SHAPE-ONLY ruling on gamedev-skills/awesome-gamedev-agent-skills
(batch 6 rank 8). The *shape* — fingerprint the project first, then
route — is adapted from that repo's router (Apache-2.0, read firsthand
2026-12-06). Everything below is estate-authored: the format, the
vocabulary, the mapping tables, and the code. Zero skills and zero
catalogue data were imported.

## 1. The problem this solves

Estate skill selection today is corpus-wide: BM25 keyword search over
256 skills, re-ranked by skill-trust outcome evidence (D-1068). That
works, but every query pays for the whole corpus and competes against
skills that could not possibly apply to the project in front of the
agent (Neovim-config skills surfacing inside a game title, RE skills
inside an editor config). The missing piece is *per-project scoping*:
a small declaration, carried by the project itself, that narrows the
candidate set before ranking ever runs.

## 2. The shape, in estate terms

Three ideas carry over from the source mechanism, restated:

1. **Fingerprint before routing.** The project is identified from
   evidence — marker files and dependency declarations in its tree —
   not from the wording of the request. A request that says "fix the
   physics" means different skills in a Bevy title and in a Godot
   title; the tree knows which one this is.
2. **Exactly one engine.** A project has one primary engine. Other
   axes (language, pipeline stage) are *additive* — they widen the
   candidate set, never narrow it past the engine's set.
3. **Silence falls back.** If the scoped set has nothing to say about
   a query, routing falls back to the full corpus rather than
   answering with an empty or irrelevant scoped list. A pre-filter
   that can strand a query is worse than no pre-filter.

The estate adds a fourth idea the source has no analogue for:

4. **Bloch lane is a hard boundary.** A fingerprint declares its lane
   (`sfw` / `nsfw`). On the SFW lane, skills whose primary taxonomy
   category is `nsfw-lane` are excluded before ranking — not demoted,
   excluded. This is Bloch law applied at routing time.

## 3. The fingerprint file

One file at the project root: `project-fingerprint.toml`.
Schema id: `estate-project-fingerprint/1`.

```toml
schema = "estate-project-fingerprint/1"
project = "light-show"
engine = "bevy"                 # exactly one, from the vocabulary below
engine_version = "0.14"         # the project's pinned version, from its own files
languages = ["rust"]            # every language the project is worked in
stage = "production"            # primary pipeline stage
stages = ["animation", "release"]  # additional active stages (additive only)
lane = "sfw"                    # "sfw" (Qompass) or "nsfw" (NTRanch)
```

Engine vocabulary: `bevy`, `torogao`, `lumen`, `ardor`, `meister`,
`godot`, `unity`, `unreal`, `diver`, `custom`, `none`. An engine the
estate has no skills for is still a valid fingerprint value — it
simply contributes no engine categories, and routing leans on the
other axes plus the fallback.

Stage vocabulary: `concept`, `production`, `animation`, `re`,
`media`, `release`, `ops`, `ui`, `platform`, `security`.

The fingerprint is a *declaration*, checked against the tree by the
detector (§6): if the declared engine contradicts the marker files,
that is a stale fingerprint and is reported, not silently trusted.

## 4. The routing rule

Categories come from the estate taxonomy facet —
`~/workspace/custom-skills/local-skill-trust/references/skill-categories.json`
(schema `estate-skill-categories/1`, 22 categories, 256 skills, one
primary category per skill plus secondary cross-references). This
design invents no parallel taxonomy.

Selected categories =

- **always-on:** `process-craft`, `agent-ops` — how work is done and
  how lanes are run; no project may scope these out.
- **engine map** (one engine → its categories), e.g.
  `bevy|torogao|lumen|ardor|meister|godot` → `game-engines-makers`;
  `unity|unreal` → `game-engines-makers` + `fathom-re` (the estate
  meets both chiefly as RE targets and editor surfaces);
  `diver` → `diver-nvim`.
- **language map:** any declared language → `tiger-style-languages`
  (that category *is* the per-language guide shelf), **refined by
  Amendment B (below)**.
- **stage map** (additive, per stage in `{stage} ∪ stages`), e.g.
  `animation` → `animation-grammar`, `animation-production`,
  `character-art-rigging`, `mesh-3d-pipeline`;
  `release` → `publishing-release`; `re` → `fathom-re`,
  `corpus-research`; `ops` → `mcp-fleet`; `ui` → `ui-motion`;
  `media` → `media-generation`, `measurement-gates`;
  `concept` → `studio-pipeline`, `corpus-research`;
  `production` → `studio-pipeline`, `game-titles`;
  `platform` → `firebase-platform`, `salesforce`, `mcp-fleet`;
  `security` → `security-crypto`.

A skill is **in scope** when its primary category *or any of its
secondary categories* is selected (secondaries are cross-references —
inclusion paths by design), and it survives the Bloch filter (§2.4).

Ranking inside either set is unchanged in kind: lexical relevance
first, skill-trust re-ranking after. The fingerprint is a
**pre-filter**, not a replacement ranker — it composes with BM25 +
trust exactly where the source design puts fingerprinting in front of
its task table.

**Fallback rule (Amendment A, relative floor — supersedes the
original zero-threshold):** if the best in-scope candidate covers
less than half the query's distinct tokens
(`best_scoped_score / |distinct query tokens| < 0.5`), the router
returns the unscoped ranking and flags the result `fallback`. The
original rule (fall back only at best score exactly 0) was measured
brittle: incidental score-1/2 matches suppressed the rescue on the
fallback probe. The coverage form subsumes the zero rule and fires
on weak scoped signal generally; it is a *relative* floor (relative
to the query), chosen because a floor relative to the unscoped best
cannot discriminate — the scoped set is a subset of the unscoped
set, so its best can never exceed the unscoped best, and on the
measured failure the two bests were equal noise (2 = 2).

**Language refinement (Amendment B):** a `tiger-style-languages`
primary skill is in scope only when its name slug
(`local-tiger-style-<slug>`) matches a declared language (via the
router's language→slug map), or when one of its own secondary
categories is selected (the cross-reference path is preserved).
Languages with no slug in the map do not refine — the full shelf
stays in scope for them (fail-open, stated). Measured effect
(pre-admission facet): light-show scoped 179 → 111 by refinement
alone (114 with the fingerprint amendment of the follow-on also
applied), diver 122 → 51.

## 5. What scoping can and cannot promise

- It removes *impossible* candidates cheaply and deterministically.
- It cannot judge relevance inside the scope — that stays with
  search + trust.
- Its known failure mode: a skill whose category no axis selects,
  where some in-scope skill scores positively on the query, so the
  fallback never fires. The probe suite includes a stress probe
  for exactly this (§ RECORD). Amendment A shrinks the class (weak
  signal now rescues) but does not eliminate it — measured residual:
  the pre-amendment stress probe's in-scope coverage was 0.571,
  above the 0.5 floor, so no rescue fired even under the amended
  rule. The mitigation is declaration hygiene (a project's `stages`
  list is its own honest statement of what work happens there), not
  a cleverer filter.

## 6. Detection grammar (estate marker files)

`route.py --detect <dir>` drafts a fingerprint from a tree:

| Signal in tree | Engine |
|---|---|
| `Cargo.toml` declaring a `bevy` dependency | `bevy` (version from the dep) |
| `project.godot` | `godot` |
| `*.uproject` | `unreal` |
| `Assets/` + `ProjectSettings/ProjectVersion.txt` | `unity` |
| `lua/` tree + `selene.toml` or an nvim pack/lazy lockfile | `diver` |
| workspace/package name matching an estate engine | that engine |
| none of the above | `unknown` → routing unscoped |

Detection drafts; a human (or a lane, at admission) confirms and
commits the fingerprint. Detection never writes into the project.

## 7. Follow-on — LANDED (2026-12-06)

The follow-on was commissioned by the Owner (decision walk item 10) and
landed the same day: the `local-router-fingerprint` skill carries
this spec (as amended) + the amended `route.py`; the facet
maintenance doc (`category-facet.md`) notes that
`skill-categories.json` serves routing as well as trust; and the
skill's lane-brief admission section (§ SKILL.md) makes a lane state
the fingerprint it routed under. Live skill machinery
(`muse.skill_search` itself) remains untouched — the skill composes
in front of it.
