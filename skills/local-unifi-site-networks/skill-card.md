# skill-card: local-unifi-site-networks

Design and run a five-site network on UniFi Dream Machine Pro/Pro Max gateways: a non-overlapping subnet plan, zone-based firewall segmentation that isolates IoT/guest from clinical traffic, per-site IPsec tunnels to Azure, an explicit site-to-site decision, and the firmware/configuration discipline (staged updates, off-box backups, change log) that survives a one-person IT shop. Use when baselining a site, planning segmentation or VPN changes, or running the monthly firmware window. Companion to bacchetta curriculum Module 08.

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
    "skill_md_sha256": "268447e364f5396bafcda64dd161606cb0b4d72eadf12af97e3298323afcdd9c"
  },
  "files": [
    {
      "digest": "sha256:268447e364f5396bafcda64dd161606cb0b4d72eadf12af97e3298323afcdd9c",
      "size": 5738,
      "uri": "skill://local-unifi-site-networks/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-unifi-site-networks/flake.lock"
    },
    {
      "digest": "sha256:1b6b941ab1c985f1c404697e081565a450c30ac550c4b3549aff254c005f983a",
      "size": 824,
      "uri": "skill://local-unifi-site-networks/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "Design and run a five-site network on UniFi Dream Machine Pro/Pro Max gateways: a non-overlapping subnet plan, zone-based firewall segmentation that isolates IoT/guest from clinical traffic, per-site IPsec tunnels to Azure, an explicit site-to-site decision, and the firmware/configuration discipline (staged updates, off-box backups, change log) that survives a one-person IT shop. Use when baselining a site, planning segmentation or VPN changes, or running the monthly firmware window. Companion to bacchetta curriculum Module 08.",
    "name": "local-unifi-site-networks"
  },
  "uri": "skill://local-unifi-site-networks/SKILL.md"
}
```
