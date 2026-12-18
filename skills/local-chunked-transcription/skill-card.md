# skill-card: local-chunked-transcription

Transcribe long video and audio on primo with the estate's two proven routes (whisper.cpp CPU and GPU torch large-v3): pre-flight against the 3,600 s single-pass cap, chunk media over the cap into ~3,300 s WAV segments with a recorded chunk map, transcribe chunk by chunk with whisper-cli and the large-v3-turbo model, stitch with timestamp offsets and seam marks, and ship every transcript with a full provenance block. File processing only under the AUDIO SILENCE RULE — nothing is ever played aloud. Use when transcribing a video or audio file, especially one over an hour, when a single pass is refused, or when a transcript needs to stand as a record. Trigger keywords: transcribe long video, whisper chunked, large-v3-turbo, transcript lane, 3600 second cap.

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
    "skill_md_sha256": "9ea4e324863cd3168a45e7399c5355318d36523adcb8ca44257a96cd765e2a90"
  },
  "files": [
    {
      "digest": "sha256:9ea4e324863cd3168a45e7399c5355318d36523adcb8ca44257a96cd765e2a90",
      "size": 14086,
      "uri": "skill://local-chunked-transcription/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-chunked-transcription/flake.lock"
    },
    {
      "digest": "sha256:231b60bd45cd16d1217efe79c16f6bdf702f872b1ffa6eaaf94409cfbd85ff2d",
      "size": 1158,
      "uri": "skill://local-chunked-transcription/flake.nix"
    },
    {
      "digest": "sha256:4d25e0c6b7a6ab67f0e7b9dd59c5bfed4a40a99272db4aca1cb8d5caefdb8f39",
      "size": 13715,
      "uri": "skill://local-chunked-transcription/scripts/loop_census.py"
    }
  ],
  "frontmatter": {
    "description": "Transcribe long video and audio on primo with the estate's two proven routes (whisper.cpp CPU and GPU torch large-v3): pre-flight against the 3,600 s single-pass cap, chunk media over the cap into ~3,300 s WAV segments with a recorded chunk map, transcribe chunk by chunk with whisper-cli and the large-v3-turbo model, stitch with timestamp offsets and seam marks, and ship every transcript with a full provenance block. File processing only under the AUDIO SILENCE RULE — nothing is ever played aloud. Use when transcribing a video or audio file, especially one over an hour, when a single pass is refused, or when a transcript needs to stand as a record. Trigger keywords: transcribe long video, whisper chunked, large-v3-turbo, transcript lane, 3600 second cap.",
    "name": "local-chunked-transcription"
  },
  "uri": "skill://local-chunked-transcription/SKILL.md"
}
```
