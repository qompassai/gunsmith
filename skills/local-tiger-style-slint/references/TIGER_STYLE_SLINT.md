# Tiger Style Slint — full guide (v1, 2026-12-01)

The full guide for `local-tiger-style-slint`. SKILL.md is the
operational core; this guide carries the reasoning and the record
citations at length. When the two disagree, this guide wins.

Version basis: Slint 1.19.1, the estate's ruled game face
(`~/MEMORY.md`; Fyrox review §1.7/§N4: "Slint 1.19.1 is the ruled
face for app shells"). Every claim below traces to an estate record
named in-line; nothing here is a general Slint tutorial.

## 1. The pin is the contract

The DialoguePanel proof (`~/workspace/fg-dialoguepanel-proof-20261130/RECORD.md`)
is the pinning pattern of record: a minimal crate with
`slint = "=1.19.1"` and `slint-build = "=1.19.1"` (exact pin, both
crates), `build.rs` running `slint_build::compile("ui/main.slint")`,
`Cargo.lock` resolving slint to exactly 1.19.1, build run offline
against primo's registry cache. The panel compiled byte-identically
on two machines (sha256 recorded in the proof). A surface that
floats its Slint version has no such proof available to it; version
moves are deliberate, recorded acts.

## 2. The state split

Three kinds of state, three homes — decided before markup is
written:

- **Document state** lives in the Rust core. In the lumen editors
  the document wraps the format's own validated types
  (`Model`, `CanonRecord`); load is the format's strict parser,
  save is its canonical serialisation, and validation is the
  format's validator — the surface invents none of it.
- **View state** lives in the surface. The toolbench record states
  the rule from the other side: "The bench mutates no state of its
  own… tool selection and form edits are view state, and a run is
  exactly the registry call."
- **Settings state** lives in a `global`. The estate's one proven
  global is `MotionSettings` with `reduced-motion`, set by the host
  and consumed inside components' animate blocks (DialoguePanel:
  220 ms entrance, 120 ms under reduced motion — values owned by
  the motion gate's standards, cited here only as the shape).

Working-document nuance from the lumen editors: per-step
validation on an editor document is scoped to the
working-document invariant (keyed/id uniqueness), with full
conformance kept at the save/freeze gate, because a document
under authoring is legitimately incomplete between commands.
Freeze = serialize → strict parse; a lenient load that resolves
defaults must mirror the core validator's defaults exactly, and
unknown values are refused by code (LRF-405 in the rig editor).

## 3. Editor surfaces: the command stack

The standard (`EDITOR-COMMAND-STACK-STANDARD.md`, adopted
2026-11-30) in one paragraph: all mutations flow through named
commands; a command is data (targets, before-values,
after-values, parameters as plain serialisable values — never
closures over live state); execute is deterministic, undo
restores the exact prior state, redo reproduces the post-execute
state; multi-step user acts are one composite command, one stack
entry, one undo step; automation issues commands through the
same public path as a user's gesture.

The lumen editors record is the conformance evidence: both
`Document` structs have zero public fields; the only `&mut
Document` entry points are the `Command` trait's apply/revert and
the stack; both bins call only `stack.execute/undo/redo`;
scripted sequences undo to the bottom and redo to the top with
every intermediate state equal to its snapshot; stack read-back
returns names in order with the applied cursor. That grep-level
evidence shape — not an assertion — is what "no direct-mutation
path" means when this guide asks for it.

Remainder carried honestly from that record: pre-existing editors
(exposure, composite, plastic) keep their in-crate stacks and
adopt the shared core at their next material revision — the
standard binds new surfaces now and existing ones at revision,
per AGENTS.md; there is no retrofit campaign.

## 4. Forms and lists derive, never copy

The toolbench's `form_for` generates a form from each registered
tool's own `input_schema_json` at runtime: kind from the schema
type (string→text, boolean→checkbox, number/integer→number,
array/object→JSON text), required flag and description from the
schema. Its census gate compares, for all 57 tools, field count
against schema property count and every required flag against
the schema's `required` array — a hand-copied parameter fails by
construction. `collect_args` refuses by name on a missing
required field, an unparsable number, or malformed JSON; a
disabled tool refuses through the core's own gate, shown in the
surface with its gate text. Generalised: any surface that renders
a schema, a registry, or a model renders the thing of record,
and its refusals are the core's refusals, surfaced typed.

Grouping follows the data's own taxonomy: the bench groups by
the registry's namespaces because "the registry carries no
separate toolbox/conversion/scene taxonomy, so the surface
invents none."

## 5. Renderers

Estate editor surfaces of record run Slint's software renderer
(creator-ui; the toolbench follows it). Two consequences:

- Transforms do not exist on the software renderer; a transform
  entrance is a silent pop there. Surfaces that can fall back to
  it carry an opacity-only path (gate: `local-review-ui-motion`
  Standard 7 caveat).
- Resource features can be masked by dev-dependency feature
  unification: the toolbench's first build passed `cargo test`
  but failed `cargo run` because std-widgets' SVG resources got
  image support only from a dev-dependency. Cure of record:
  `i-slint-backend-testing` as a regular dependency, and gate the
  normal build (its `--dump` run), not only the tests.

## 6. Dual usability

The doctrine (AGENTS.md, 2026-12-01): every tool/feature ships
fully usable by hand and to surgical precision through code;
neither surface is a stub for the other. On Slint surfaces the
proven code-drive shapes are: headless modes on the shipping
binary (`--dump`, `--call`), the headless testing backend for UI
smoke (window builds, model lists all 57 tools, honours
`reduced-motion`), and parity batteries — hand edits vs the same
edits authored as data produce identical models and identical
canonical bytes (lumen rig battery), bench outcomes byte-identical
to the CLI face's documents (toolbench parity, modulo one named
envelope field, recorded as a finding rather than smoothed).

## 7. What this guide does not cover

- Motion values, easing tokens, duration budgets, the
  `// frequency:` header grammar, and the `ui_motion_check`
  pre-pass: `local-review-ui-motion` and its
  `references/STANDARDS-SLINT.md`.
- Whole-surface motion surveys and execution plans:
  `local-improve-ui-motion`.
- Rust host style: `local-tiger-style-rust`. This guide governs
  the `.slint` side and the seam between surface and core; the
  host's Rust follows the family standard for Rust.
