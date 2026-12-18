# skill-card: local-skill-content-audit

Audit a third-party skill, plugin or prompt pack for hidden or hostile content before anything in it is adapted, installed or trusted: a static scan of every file for orders aimed at the reading agent (English and Chinese), invisible or encoded text, credential and upload shapes, fetch-and-run and destructive commands, then a ruled verdict of CLEAN, FLAGGED or MALICIOUS-SUSPECT tied to the exact bytes. Use before adapting or installing any skill written outside the estate, when comparing skill collections, or when an adopted skill's source changes. Not for whole files from an outside agent (local-agent-file-intake) or model files (local-gguf-radar, local-model-gate).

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
    "skill_md_sha256": "4696880f6bbf0535027d1ef4cc43117f94fc18d22145ef1d88383687be4bd0da"
  },
  "files": [
    {
      "digest": "sha256:4696880f6bbf0535027d1ef4cc43117f94fc18d22145ef1d88383687be4bd0da",
      "size": 6099,
      "uri": "skill://local-skill-content-audit/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-skill-content-audit/flake.lock"
    },
    {
      "digest": "sha256:f2e5e0ee04de2792dd7c6bc1ff79a785a3841560d55da37426687fd1f5f0de58",
      "size": 1030,
      "uri": "skill://local-skill-content-audit/flake.nix"
    },
    {
      "digest": "sha256:793d870066b9718e4e25217eda52feb0aca439a1105e07e86bead39c7ae95a3a",
      "size": 538,
      "uri": "skill://local-skill-content-audit/references/CENSUS.md"
    },
    {
      "digest": "sha256:fa1a0d0aa45323d527b0ab95a411c92b9945f72637cb390a149ca1d973c9150c",
      "size": 16607,
      "uri": "skill://local-skill-content-audit/scripts/skill_audit.py"
    },
    {
      "digest": "sha256:47c6ac1857b677365d926d2f73066e7275126f7f133502ca0f66be497d7dfa33",
      "size": 7044,
      "uri": "skill://local-skill-content-audit/tests/test_skill_audit.py"
    }
  ],
  "frontmatter": {
    "description": "Audit a third-party skill, plugin or prompt pack for hidden or hostile content before anything in it is adapted, installed or trusted: a static scan of every file for orders aimed at the reading agent (English and Chinese), invisible or encoded text, credential and upload shapes, fetch-and-run and destructive commands, then a ruled verdict of CLEAN, FLAGGED or MALICIOUS-SUSPECT tied to the exact bytes. Use before adapting or installing any skill written outside the estate, when comparing skill collections, or when an adopted skill's source changes. Not for whole files from an outside agent (local-agent-file-intake) or model files (local-gguf-radar, local-model-gate).",
    "license": "Apache-2.0",
    "name": "local-skill-content-audit"
  },
  "uri": "skill://local-skill-content-audit/SKILL.md"
}
```
