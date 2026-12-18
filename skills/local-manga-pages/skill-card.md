# skill-card: local-manga-pages

Produce manga/doujin pages with the estate's deterministic page pipeline — a structured page spec (JSON) drives panel-art generation (wai on primo; identity anchored on the admitted keeper — img2img from keeper crops for close-ups, identity-prompt + fixed seeds for wides) and a PIL composition engine (RTL/LTR layout, focal cover-crops, procedural screentone, balloons + lettering) that renders a finished page with no hand steps and byte-identical re-runs. Trigger when the Owner asks for a manga page, doujin page, comic page, or a paginated sequence for an estate character.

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
    "skill_md_sha256": "73de06dc3dcc754c17bdce0f27520da584af896cc906bedd9a8853f6fb51d593"
  },
  "files": [
    {
      "digest": "sha256:73de06dc3dcc754c17bdce0f27520da584af896cc906bedd9a8853f6fb51d593",
      "size": 15319,
      "uri": "skill://local-manga-pages/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-manga-pages/flake.lock"
    },
    {
      "digest": "sha256:f2dca03079b5db33b6ef7ed80656b00ae5f60d41263087373c8f3206f410fb0f",
      "size": 1093,
      "uri": "skill://local-manga-pages/flake.nix"
    },
    {
      "digest": "sha256:3d8d92a251a7e2c000d369489d962da9fdc8b2e06c6dcdfd7e8b392ac85a9658",
      "size": 11515,
      "uri": "skill://local-manga-pages/pipeline/README.md"
    },
    {
      "digest": "sha256:3a1636a0d671e53d9dc7c18a9c3fad0a5c51f72c6df281398c50a842eb240d8a",
      "size": 9318,
      "uri": "skill://local-manga-pages/pipeline/generate_panels.py"
    },
    {
      "digest": "sha256:47962a3f8beb7f5019e1bd9488123241b5d0a2862e717aab70bece77baf64ede",
      "size": 39687,
      "uri": "skill://local-manga-pages/pipeline/manga_page.py"
    },
    {
      "digest": "sha256:221d724462105e1c5370d6c16318541460bf78314123fac6fb4bafd93a54c59d",
      "size": 5772,
      "uri": "skill://local-manga-pages/references/dialogue-devices.md"
    }
  ],
  "frontmatter": {
    "description": "Produce manga/doujin pages with the estate's deterministic page pipeline — a structured page spec (JSON) drives panel-art generation (wai on primo; identity anchored on the admitted keeper — img2img from keeper crops for close-ups, identity-prompt + fixed seeds for wides) and a PIL composition engine (RTL/LTR layout, focal cover-crops, procedural screentone, balloons + lettering) that renders a finished page with no hand steps and byte-identical re-runs. Trigger when the Owner asks for a manga page, doujin page, comic page, or a paginated sequence for an estate character.",
    "name": "local-manga-pages"
  },
  "uri": "skill://local-manga-pages/SKILL.md"
}
```
