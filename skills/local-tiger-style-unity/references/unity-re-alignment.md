# Unity RE alignment — detail

Detail for `TIGER_STYLE_UNITY.md`. Open this file when studying a Unity game or deciding what Torogao adopts from one. Evidence marks are defined in the main guide.

## RE alignment

How the estate studies Unity games, and what Torogao — the
singular build engine (D-457) — takes from Unity. Sources read
for this section: `sources/TOROGAO-UNIFIED-ENGINE-MAP.md` and
`sources/PHASE1-REPORT.md` in the engine-tiger-guides workdir.

Estate rules for every Unity study: RE alignment summary in `TIGER_STYLE_UNITY.md`.

### The two Unity classes

Alphabetical:

- **Unity IL2CPP (pilot: Hypnosis Master) — Partial.** Route: a
  hand-built `global-metadata.dat` v29 parser censused 12,261
  types (fathom's il2cpp tools are Ghidra-targeted, not a
  census; the provider belongs in fathom). The game's content
  and logic ship in 3,804 **encrypted** hot-update bundles and
  are statically unreachable — a **recorded negative**. Unblock
  would be bundle-key extraction via Ghidra on
  `GameAssembly.dll`, or runtime capture; both are outside
  static scope. Torogao consequence (unified map §4): **no
  importer** — census → study → authored records is the only
  honest route. Parity is two-tier (D-470): structural parity
  from type/field measurement; behavioural parity only after a
  dynamic-evidence route runs. The pilot's gauge dynamics are
  unmeasured and no parity gate may pretend otherwise. The
  hot-update channel itself is ruled handoff-owned if ever
  adopted (D-467): versioned project revisions via
  slipway/Ardor, no runtime loader.
- **Unity Mono (pilot: RJ318915) — Full.** Route: `monodis`
  typedef / field / method census over `Assembly-CSharp.dll` —
  the entire state model from stock tooling in minutes, the
  cheapest route in the Phase 1 tranche. The Mono IL census
  provider belongs in fathom's managed family. Torogao
  consequence (unified map §4): **no importer** either — IL is
  not a data layer, and there is nothing to import *from* that
  a study does not say better. What Torogao takes is primitives
  and patterns, authored from the BUILD-BRIEF.

### What Torogao adopts, adapts, or improves (Unity-derived)

Each item enters through the unified map's intake shape (§3):
measured behaviour cited from the STUDY, one Torogao layer, a
named anchor or missing primitive, a parity gate stated before
the build, and a concrete "better".

- **Face-first progression readout** (RJ318915 GAP #1; Torogao
  app + the rig seam). Measured: the progression state is
  legible on the character's face via `eyeLv0–4` whole-eye
  material swaps plus a slider, UI gauge secondary. Adoption:
  tier → expression-id binding as authored data (unified map §6
  slice 4). Parity gate: the five-step ladder reproduced as
  five governed expression ids bound to five tier bands, with
  the D-221 visual gate on rendered frames and hash-chain
  evidence that the binding is state-driven. Facial side: see
  `FACIAL-RIGGING.md` — the same swap is the cleanest
  construction for extreme eye states (hard swap to painted
  extremes); using it for blinks is adaptation, not measurement.
- **Ledger day-stamps** (RJ318915 GAP #3; format layer).
  Measured: `SaveData` day / conversation counter fields drive
  recency- and cadence-based conditions. Expected adoption: a
  canonical pattern over existing atoms, with a fixture
  (slice 3); a primitive only if the fixture demands it.
- **Performed-prop minigame seam** (RJ318915 GAP #2; app host).
  Measured: a continuous physical-input minigame (pendulum +
  one balance coefficient). Ruled (D-465): the host lives in the
  app, continuous input is reduced to one logged aggregate event
  at a tick boundary, and the tick contract is unchanged. The
  prop's simulation never enters the authored records.
- **SpriteMask sorting-range model** (engine-level study, not a
  game). Unity's 2D mask + sorting-range + `maskInteraction`
  model is the clearest 2D precedent for Torogao's clip-plus-
  order primitive (aperture by occlusion; draw-order role lint).
  Settled in `FACIAL-RIGGING.md` (**S** there); the transfer is
  direct, being 2D in both systems, with Torogao's own verdict
  recorded in the facial leg's Torogao checks (clip masks
  supported, with named limits).

### What Torogao deliberately does not take

- **No Unity importer.** Neither Unity class gets one (above).
  Any future proposal that reads Unity project files or game
  assemblies *into* a Torogao project contradicts the unified
  map and needs a new ruling, not a converter.
- **No IL2CPP behavioural claims from metadata alone.** The
  census gives the stat model, not the behaviour (D-470).
- **No Unity runtime, Editor, or asset format inside Torogao.**
  Unity is a study target and a build/measurement tool for
  estate projects that still live in Unity (Strobe Track B);
  Torogao's own projects never depend on it (D-457).
