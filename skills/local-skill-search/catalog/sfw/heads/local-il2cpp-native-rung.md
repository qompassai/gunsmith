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
content_label: sfw
metadata:
  evidence:
    strength: independent
    supporting-families: 2
    maturity: corroborated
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


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-il2cpp-native-rung/SKILL.md (~1805 est. tokens)
