# skill-card: local-agent-cards

Author, validate, and maintain A2A Agent Cards for the estate's MCP fleet: the current A2A v1.0.x standard (proto is normative), the spec-valid fleet profile for MCP-over-stdio servers (custom-binding interface, D-1605/D-1607) plus the socket-activated binding for unix-socket-activated servers, the card <-> server.json join invariant, and the validation route (official JSON Schema + positive control). Use when creating or updating an agent-card.json for any fleet server, when wiring a new server into the fleet's manifests, when a card fails validation, or when generating client configs from cards.

- content_label: sfw
- audit: unaudited
- eval: dataset=absent benchmark=none
- signature: oms=absent
- category_state: pre-spine

```json
{
  "estate": {
    "audit": {
      "date": "2026-12-18",
      "verdict": "unaudited"
    },
    "category_state": "pre-spine",
    "content_label": "sfw",
    "environment": {
      "flake": "present",
      "lock": "committed",
      "verification": "unverified"
    },
    "eval": {
      "benchmark": "none",
      "dataset": "absent"
    },
    "served_from": "qompass-skill-index/2",
    "signature": {
      "oms": "absent"
    },
    "skill_md_sha256": "64592e75c4a4b1a7682c1e2474dcda9f8b82b1863de2353155ce79f3c94c6728"
  },
  "files": [
    {
      "digest": "sha256:64592e75c4a4b1a7682c1e2474dcda9f8b82b1863de2353155ce79f3c94c6728",
      "size": 10493,
      "uri": "skill://local-agent-cards/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-agent-cards/flake.lock"
    },
    {
      "digest": "sha256:ae7d1da775e603d62dad0e0307961b652e33f92d7220e628fb00cabb7d9cb289",
      "size": 800,
      "uri": "skill://local-agent-cards/flake.nix"
    },
    {
      "digest": "sha256:a9654a4e468d3c4b9bcf3d51a05dff5ea479251f586f3cb13092bceb13616c7e",
      "size": 5802,
      "uri": "skill://local-agent-cards/references/A2A-CARD-REFERENCE.md"
    },
    {
      "digest": "sha256:81ded031d54e5ceec330e897b79a6ad9002080325c000133bd221a242312a828",
      "size": 4748,
      "uri": "skill://local-agent-cards/references/fleet-profile-card-socket-activated.json"
    },
    {
      "digest": "sha256:4262156ab8ea62656203fee96fcc813a4f7d57dca9d35c8f48a773c35e3dc227",
      "size": 6067,
      "uri": "skill://local-agent-cards/references/fleet-profile-card.json"
    }
  ],
  "frontmatter": {
    "description": "Author, validate, and maintain A2A Agent Cards for the estate's MCP fleet: the current A2A v1.0.x standard (proto is normative), the spec-valid fleet profile for MCP-over-stdio servers (custom-binding interface, D-1605/D-1607) plus the socket-activated binding for unix-socket-activated servers, the card <-> server.json join invariant, and the validation route (official JSON Schema + positive control). Use when creating or updating an agent-card.json for any fleet server, when wiring a new server into the fleet's manifests, when a card fails validation, or when generating client configs from cards.",
    "license": "Apache-2.0",
    "name": "local-agent-cards"
  },
  "uri": "skill://local-agent-cards/SKILL.md"
}
```
