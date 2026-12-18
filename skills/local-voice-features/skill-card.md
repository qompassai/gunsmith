# skill-card: local-voice-features

Add voice features to an estate app or surface — dictation (speech-to-text), read-aloud (text-to-speech), voice notes, and voice mode — on estate routes, local first. Route table: whisper STT for dictation and transcription, Kokoro and Phonon for utility read-aloud, Qwen3-TTS through torori for locked character voices (Aria discipline), the spoken-audio surface for conversational voice notes. The Grok realtime leg from the source plugin is carried as a designed, unverified route — the estate holds no xAI API key of record — and realtime duplex, streaming STT, and diarization are named gaps, never back-filled with a paid signup. Adapted from grok-voice (MIT) with the hosted xAI APIs replaced by local serving. Use when adding dictation, transcription, read-aloud, narration, or voice output, or when choosing a voice route. Trigger keywords: dictation, transcribe, STT, read aloud, TTS, voice mode, narration, voice route.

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
    "skill_md_sha256": "882e8d098851d642f55a1a8889461df488ab4bdb29c69a77e9d2d7bb6cffbbf3"
  },
  "files": [
    {
      "digest": "sha256:882e8d098851d642f55a1a8889461df488ab4bdb29c69a77e9d2d7bb6cffbbf3",
      "size": 14118,
      "uri": "skill://local-voice-features/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-voice-features/flake.lock"
    },
    {
      "digest": "sha256:8186c829afaf82e15270b074781e17c8b5d0104ba590aabb213ca02e7f1ee1d6",
      "size": 923,
      "uri": "skill://local-voice-features/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "Add voice features to an estate app or surface — dictation (speech-to-text), read-aloud (text-to-speech), voice notes, and voice mode — on estate routes, local first. Route table: whisper STT for dictation and transcription, Kokoro and Phonon for utility read-aloud, Qwen3-TTS through torori for locked character voices (Aria discipline), the spoken-audio surface for conversational voice notes. The Grok realtime leg from the source plugin is carried as a designed, unverified route — the estate holds no xAI API key of record — and realtime duplex, streaming STT, and diarization are named gaps, never back-filled with a paid signup. Adapted from grok-voice (MIT) with the hosted xAI APIs replaced by local serving. Use when adding dictation, transcription, read-aloud, narration, or voice output, or when choosing a voice route. Trigger keywords: dictation, transcribe, STT, read aloud, TTS, voice mode, narration, voice route.",
    "name": "local-voice-features"
  },
  "uri": "skill://local-voice-features/SKILL.md"
}
```
