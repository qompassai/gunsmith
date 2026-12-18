# skill-card: local-voice-debug

Debug an estate voice integration from logs, not guesses: propose the instrumentation plan and stop for alignment, install a dev-only NDJSON log pipeline (client logger to a local sink, audio reduced to byte counts — never raw audio, tokens, or keys), then run the fix loop: match the reported symptom to a log signature, fix one thing, re-test, and append the confirmed row. Hook points and the starter symptom table cover the estate's stacks — whisper transcription, Kokoro and torori/Qwen3-TTS generation, app mic and playback wiring — plus the designed-unverified Grok realtime leg. Adapted from grok-voice's debug-voice (MIT), whose log contract is stack-portable. Use when voice mode, dictation, or read-aloud misbehaves, when a voice feature has no debug logging yet, or when a voice session must be reconstructed after the fact. Trigger keywords: debug voice, voice logs, NDJSON, voice session, dictation broken, read-aloud broken.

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
    "skill_md_sha256": "191ad704ba996d64194ae7d162c8d166490984d5fb3a104a2d89335f728e3633"
  },
  "files": [
    {
      "digest": "sha256:191ad704ba996d64194ae7d162c8d166490984d5fb3a104a2d89335f728e3633",
      "size": 14201,
      "uri": "skill://local-voice-debug/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-voice-debug/flake.lock"
    },
    {
      "digest": "sha256:f53febc23304c4a3b8425bd07775fff9198ab3319333dfa5e9d8ec66bf8f7858",
      "size": 1054,
      "uri": "skill://local-voice-debug/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "Debug an estate voice integration from logs, not guesses: propose the instrumentation plan and stop for alignment, install a dev-only NDJSON log pipeline (client logger to a local sink, audio reduced to byte counts — never raw audio, tokens, or keys), then run the fix loop: match the reported symptom to a log signature, fix one thing, re-test, and append the confirmed row. Hook points and the starter symptom table cover the estate's stacks — whisper transcription, Kokoro and torori/Qwen3-TTS generation, app mic and playback wiring — plus the designed-unverified Grok realtime leg. Adapted from grok-voice's debug-voice (MIT), whose log contract is stack-portable. Use when voice mode, dictation, or read-aloud misbehaves, when a voice feature has no debug logging yet, or when a voice session must be reconstructed after the fact. Trigger keywords: debug voice, voice logs, NDJSON, voice session, dictation broken, read-aloud broken.",
    "name": "local-voice-debug"
  },
  "uri": "skill://local-voice-debug/SKILL.md"
}
```
