---
name: local-bunker
description: >-
  Work with bunker, the estate's Nix binary cache with
  post-quantum hybrid signing, from its landing state: the
  triple-sign law (Ed25519 compatibility arm, advertised
  hybrid Ed25519+ML-DSA identity, SPHINCS+ third arm),
  the classical_public_key rule for stock-Nix consumers,
  file-based key custody, and the /opt install (INSTALLED
  2026-12-08: the four binaries from b21a678 plus
  bunker-mcp, 7 tools, from bb83388; an 8th tool,
  artifact_prune, is built and gated on its branch with
  its /opt refresh following). Use when a lane touches bunker caches, signing,
  custody, the bunker MCP face, or the /opt install.
  Trigger keywords: bunker, bunkerd, bunkeradm,
  bunker-proxy, triple-sign, classical_public_key, narinfo,
  hybrid signing, SPHINCS.
origin_lane: qompassai
content_label: sfw
---


# Bunker — PQ-signed Nix cache (installed 2026-12-08)

## Install status (/opt) — INSTALLED, verified 2026-12-08

~~PENDING-INSTALL state struck 2026-12-08 by the fleet
skills audit: the install and the MCP face both landed
the same day.~~ The four binaries (bunkerd, bunkeradm,
bunker, bunker-proxy) are installed at `/opt/bunker/bin/`
from the landing branch
`pax/bunker-candidate-signing-20261208` @ `b21a678`
(pushed to qompassai/bunker 2026-12-08), built
**inside that tree's `nix develop`**: the candidate
tree needs cargo 1.99.0 (edition2024); a plain host
toolchain (1.80.1) cannot build it, and the manifest
records two failed plain attempts with cause. The MCP
face (`bunker-mcp`, branch `pax/bunker-mcp-20261208` @
`bb83388`) is installed alongside them: 7 tools of
record (cache_info, artifact_push, artifact_list,
artifact_index, artifact_verify, artifact_pin,
path_push), smoked from /opt with both PQ arms
verified live. An 8th tool, `artifact_prune` (with its
retention endpoint; branch
`pax/bunker-retention-endpoint-20261208` @ `30013f4`,
suite 25/0), is built and gated; its /opt refresh
follows with the ping-cure refresh. Basis: /opt
MANIFEST §7.10 + §16 and the bunker-mcp record.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-bunker/SKILL.md (~738 est. tokens)
