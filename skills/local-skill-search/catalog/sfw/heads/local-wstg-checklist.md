---
name: local-wstg-checklist
description: "Run an application-security testing pass over the estate's own network-facing surfaces (phlow's MCP/A2A faces, rose's gRPC face, the MCP server fleet), scoped from a pinned OWASP WSTG ID index: estate applicability map, estate-authored RPC/tool-call procedure deltas for APIT + ATHZ, and versioned WSTG citations as finding labels (incl. the buccaneer/HackerOne reporting taxonomy). Use when scoping or running a WSTG-anchored pass, labelling an application-security finding, or checking whether a WSTG category applies to an estate surface. Upstream WSTG prose is CC BY-SA 4.0 and is never vendored here -- IDs, titles, and citations only; procedure text is estate-authored or linked."
content_label: sfw
---


# WSTG Checklist -- application-security testing for estate faces

## Purpose

The estate has intake gates (model gate, gguf-radar), enforcement
(phlowgard `decide()`, the agent guardrails), and host/network
scanning (the OpenVAS seat). What it did not have is an
application-security *testing* practice for its own network-facing
surfaces. This skill is that practice, in checklist form: a pinned
index of OWASP Web Security Testing Guide (WSTG) test IDs, an
estate applicability map that says which tests apply to which
estate face and why the rest do not, and estate-authored procedure
deltas that translate the API/authorization tests into the
tool-call vocabulary of MCP and gRPC faces.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-wstg-checklist/SKILL.md (~2679 est. tokens)
- references/applicability-map.md — 12450 bytes
- references/index.json — 46156 bytes
- references/index.md — 12249 bytes
- references/rpc-deltas.md — 16719 bytes
- scripts/build_index.py — 8098 bytes
- scripts/prose_scan.py — 6088 bytes
