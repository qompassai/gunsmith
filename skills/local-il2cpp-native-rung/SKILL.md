---
name: local-il2cpp-native-rung
description: >
  Run the estate's Ghidra-class IL2CPP native rung on a held Unity IL2CPP title:
  from GameAssembly + global-metadata.dat to a metadata-named Ghidra project, a
  deterministic native census (functions, body sizes, call edges between named
  bodies), and on-demand decompilation of single methods — the native-code-level
  dynamics source for Lane D S3 specs. Sits on top of the il2cpp-index metadata
  slice (its front half) and under fathom's clean-room discipline: inputs parsed
  as data, no game binary executed, structure/dynamics/vocabulary only.
  Trigger keywords: il2cpp native, ghidra il2cpp, GameAssembly analysis,
  native rung, decompile il2cpp method, il2cpp dynamics, IHSA dynamics,
  undercity native, metadata census native.
metadata:
  evidence:
    strength: independent
    supporting-families: 2
    maturity: corroborated
  content_label: sfw
---

# IL2CPP Native Rung

## Purpose

The Lane D metadata slice (`il2cpp-index`, primo
`~/.local/share/pax/il2cpp-index-20261109/`) recovers everything that
lives in `global-metadata.dat`: types, methods, fields, string literals,
and each method's native address. It deliberately stops at addresses.
This rung is the back half: Ghidra headless analysis of the native
binary with the metadata symbol map applied, so method *bodies* become
readable — the call graph, the constants, the actual dynamics an S3
spec must measure. Commissioned by D-1202 (2026-11-10) on the Lane D
extraction census gap §6.3; design in the rung's `DESIGN.md`.

**Altitude.** Scripted pipeline + this skill, *not* an MCP tool — the
census (§2b) classifies this tooling family as standalone, honestly
not-MCP, and a Ghidra analysis is a bounded batch job under the primo
heavy-compute policy, not a tool call. An MCP wrap over a *finished*
project is deferred, as it was for the slice.

## The one command

```bash
~/.local/share/pax/il2cpp-native-20261110/il2cpp-native.sh \
  <title-workdir> <GameAssembly> <global-metadata.dat> \
  [--unity-version V] [--decompile <Method.identity.or.RVA>]
```

Run it on primo, from anywhere; it is a heavy job — one at a time,
and it nices the Ghidra stages itself. Inputs are the per-title
extracted copies from the intake rung (hash-first, per
`local-game-intake`); the originals tree is never a work surface.
Outputs land in `<title-workdir>`:

| Artifact | What it is |
|---|---|
| `index.json` | the slice's index, rebuilt in place (deterministic) |
| `symbols.tsv` | `il2cpp-symbols 1`: one row per distinct native body (RVA), primary metadata method + alias count |
| `apply-log.txt` | per-RVA outcome: created / renamed / already / inside / failed |
| `native-census.txt` | `il2cpp-native-census 1`: accounting + `fn` lines (RVA, size, name) + call `edge` lines |
| `decompile.txt` | only with `--decompile`: header + C-like text for one method |
| `ghidra-project.rep` | symlink to the kept, reopenable Ghidra project |

## Ghidra project-location law (proven 2026-11-10)

Ghidra 12.1 headless validates every element of the project *location*
path and refuses any element starting with `.` — so projects cannot
live under `~/.local/share/pax`. They live in `~/pax-ghidra-projects/`
(override `IL2CPP_GHIDRA_ROOT`), named
`<title-workdir>-<binary-stem>-il2cpp`; the location directory must
pre-exist (the driver creates it). Re-running the driver on a title
whose project exists applies symbols idempotently and re-exports the
census — no re-analysis.

## Reading the results honestly

- **Accounting closes or it didn't work.** Metadata side:
  `methods = Σ(1+aliases) + no-body + no-pointer`. Native side:
  `symbols = matched + inside + missing`. `inside` = the RVA falls
  inside a larger function Ghidra formed (reported, never forced);
  `missing` = no function there at all. Both classes are enumerated
  by RVA in the census — read them before trusting coverage.
- **Shared bodies are real.** IL2CPP folds identical code; one
  trivial constructor body can serve thousands of types. The census
  names the primary method per body and counts aliases; there is no
  per-instantiation native truth to recover.
- **Decompile for dynamics, census for coverage.** An S3 author
  measures a dynamic from `--decompile Type.Method` output (named
  callees, visible constants), and cites the census for the
  call-graph claims. Numbers cite artifacts (D-713) as always.

## Fail-closed behaviour

Preflight + the slice run *before* Ghidra is invoked: a Mono DLL
offered as GameAssembly, a truncated metadata, a text file — each
dies at the slice's own gates with one `error[<Class>]:` line, exit
2, and no census and no project. The slice binary is built from its
frozen sources by the driver if absent (its `bin/` is a cleanup
item); the build is a logged stage, never a substitution.

## The honest ceiling

Attribute *instance* data stays invisible (slice-level); static-field
storage addresses are not resolved; string literals are known by
value, not by the binary addresses that reference them; obfuscated
metadata fails closed by design. Proven shape is x86-64 PE
(Undercity Doll Shop); the ELF/`libil2cpp.so` route is expected from
Ghidra's loaders but is REVIEW until a held ELF title runs end to end.

## Gate state

Proof title: Undercity Doll Shop (QUEUE #22), cross-checked against
the slice's recorded counts — see `RUNG-REPORT.md` in
`~/workspace/lane-d-extraction-census-20261110/` for the numbers,
the rung's own suite (`tests/run-tests.sh` in the rung dir), and
the theodolite transcript (Python route, jedi; control-proven zero
on the converter; the Java Ghidra scripts carry no theodolite route
and are named not-LSP-validated there).

**Further title states (added 2026-12-01, per the skill-library
audit A-RUNG D2):**

- **Hypnosis2 — BLOCKED.** The rung is blocked on this title:
  its `global-metadata.dat` is transformed and fails with
  `MetadataBadMagic: magic 0x372b0b2c`; the same block stops
  Il2CppDumper/Cpp2IL identically, and Ghidra symbol-less
  analysis is the fallback. Record:
  `~/workspace/hypnosis2-re-20261201/FATHOM-RECORD.md` §3.
  (The corpus was recovered by another route — UnityPy
  `env.objects` + `read_typetree()` over 266 Addressables
  bundles — not by this rung.)
- **Kotama — metadata slice SUCCESS.** The IL2CPP metadata
  slice ran complete on a second IL2CPP title (Unity
  2022.3.62f3, IL2CPP index enumerated). Records:
  `~/workspace/kotama-re-20261201/RECORD.md` +
  `DISASSEMBLY.md`.

## Beside the rung — the fathom-dyn dynamic-census route

A dynamic-census lane now exists beside this rung family:
**fathom-dyn**, the core-first dynamic census piloted
2026-12-01 (`~/workspace/gef-fathom-20261201/PILOT-RECORD.md`,
all gates PASS; determination at
`~/workspace/gef-fathom-20261201/DETERMINATION.md`). The pilot
route is **100% native on the core route; GEF is not sourced**
(GEF remains reserved for live-target conveniences only, and
no GEF rung exists). Launch/attach modes exist only as named
refusals pending a per-title Owner ruling. This rung's own
framing is unchanged — its inputs are parsed as data and no
game binary is executed; fathom-dyn is the dynamic-census
route beside it, not a replacement for it.
