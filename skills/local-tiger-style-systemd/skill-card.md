# skill-card: local-tiger-style-systemd

Write or review systemd units in the Owner's Tiger Style: safety-first standard for service, timer, and companion unit files with explicit contracts, bounded work, and disciplined ownership. Applies whenever units are written, regenerated, refactored, reviewed, or debugged - from user services and timers on the workstation to system services on servers. Toolchain pairing: systemd-analyze (verify + security) as the gate toolchain, systemd_ls for LSP (diagnostics, completions) in Neovim; no canonical formatter and no DAP adapter exist for unit files, and this guide says so rather than inventing one. Covers unit anatomy and dependency contracts, ExecStart honesty, restart budgets, the sandboxing checklist as measured by systemd-analyze security, resource bounds, journal logging discipline, timer correctness, and half-adversarial test splits. Trigger keywords: unit file, drop-in, daemon-reload, sandboxing, ProtectSystem, DynamicUser, OnCalendar. See references/TIGER_STYLE_SYSTEMD.md for the full guide.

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
    "skill_md_sha256": "4f5c9121f3ce0df7f3e7c778e3010f9cb6d097e55b9f59687b2e0b2d705b5f20"
  },
  "files": [
    {
      "digest": "sha256:4f5c9121f3ce0df7f3e7c778e3010f9cb6d097e55b9f59687b2e0b2d705b5f20",
      "size": 11100,
      "uri": "skill://local-tiger-style-systemd/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-tiger-style-systemd/flake.lock"
    },
    {
      "digest": "sha256:7c9e21d4a365200bcd1ffb41de18be43bf6be090e72dd7e603ebeb8a3cf31fc6",
      "size": 1126,
      "uri": "skill://local-tiger-style-systemd/flake.nix"
    },
    {
      "digest": "sha256:37e121baf1f459b86d8e9b48168e4514babd37e42092bf1912861fceedeeb41b",
      "size": 18411,
      "uri": "skill://local-tiger-style-systemd/references/CORE_CONTRACTS.md"
    },
    {
      "digest": "sha256:8e672dff4d80e7b63cc3c975bf504750400371d243b97b81f49c5b6eba40a392",
      "size": 4558,
      "uri": "skill://local-tiger-style-systemd/references/DOCUMENTATION_FORMATS.md"
    },
    {
      "digest": "sha256:091c585cc60e1ecea88c7c6e2f2d669bf5b67a1d77c1a7ca57c5fc142ca5c5dc",
      "size": 10171,
      "uri": "skill://local-tiger-style-systemd/references/SANDBOX_AND_FILESYSTEM.md"
    },
    {
      "digest": "sha256:a830d9e31fe0f0d993bdd0e6edce361a7b11191908ff925b4cfeb8c633ea0724",
      "size": 11976,
      "uri": "skill://local-tiger-style-systemd/references/TESTING_AND_REFERENCE_UNITS.md"
    },
    {
      "digest": "sha256:0715f27dbed433774d17c95f437ab4214883fcaa230e159bd30a32c69f93ac3c",
      "size": 20073,
      "uri": "skill://local-tiger-style-systemd/references/TIGER_STYLE_SYSTEMD.md"
    },
    {
      "digest": "sha256:e584fcb350eae74ede05cdf964c4dd967fc9d1025c67e6fd95482a814dfae474",
      "size": 22391,
      "uri": "skill://local-tiger-style-systemd/references/UNIT_MECHANICS.md"
    },
    {
      "digest": "sha256:c4f4f1b1039136a4a514d588958d08533e36f665a2c3396178d52d8a041f8f8d",
      "size": 1235,
      "uri": "skill://local-tiger-style-systemd/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Write or review systemd units in the Owner's Tiger Style: safety-first standard for service, timer, and companion unit files with explicit contracts, bounded work, and disciplined ownership. Applies whenever units are written, regenerated, refactored, reviewed, or debugged - from user services and timers on the workstation to system services on servers. Toolchain pairing: systemd-analyze (verify + security) as the gate toolchain, systemd_ls for LSP (diagnostics, completions) in Neovim; no canonical formatter and no DAP adapter exist for unit files, and this guide says so rather than inventing one. Covers unit anatomy and dependency contracts, ExecStart honesty, restart budgets, the sandboxing checklist as measured by systemd-analyze security, resource bounds, journal logging discipline, timer correctness, and half-adversarial test splits. Trigger keywords: unit file, drop-in, daemon-reload, sandboxing, ProtectSystem, DynamicUser, OnCalendar. See references/TIGER_STYLE_SYSTEMD.md for the full guide.",
    "license": "Apache-2.0",
    "name": "local-tiger-style-systemd"
  },
  "uri": "skill://local-tiger-style-systemd/SKILL.md"
}
```
