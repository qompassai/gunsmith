# skill-card: local-media-qa-gate

Run the estate's deterministic media-QA gate over finished audio, video or still files before delivery: loudness against named presets (podcast/youtube/ebu/…), true peak, loudness range, dead air, clipping, truncation, missing/silent track, black frames, frozen frames, stream alignment, caption↔audio offset, narration pace, presenter-name check, format and audio-format conformance, blank-still detection, and a conservative lip-sync correlation check. Per-check PASS/FAIL/SKIP with measured values, fail-closed (an unprobable file fails; a run that measured nothing exits non-zero). Fully local: ffmpeg/ffprobe + stdlib Python, no network, no API keys. Use when a podcast episode, trailer, img2video clip, festival audio file or verdict-pack media is about to ship, or when asked to QA, check or validate a media file's levels, silence, captions, sync or format.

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
    "skill_md_sha256": "cc90eba41ad30689ee6f0cc3cbf468f621c2be5fd5e8f2b959dfd5f0ece13a98"
  },
  "files": [
    {
      "digest": "sha256:cc90eba41ad30689ee6f0cc3cbf468f621c2be5fd5e8f2b959dfd5f0ece13a98",
      "size": 5815,
      "uri": "skill://local-media-qa-gate/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-media-qa-gate/flake.lock"
    },
    {
      "digest": "sha256:dbebe1b83741332da637b43250dc0a351565144c3a33f002a7c1eb57f79c6b35",
      "size": 1071,
      "uri": "skill://local-media-qa-gate/flake.nix"
    },
    {
      "digest": "sha256:8b95dae7744cd597676bb855babe40882088b7187fdf542a900d3228740c311d",
      "size": 6790,
      "uri": "skill://local-media-qa-gate/references/CHECKS.md"
    },
    {
      "digest": "sha256:7a1028c15c5ca2703d04cc8950ce9e1ca4b9d951595d6db0d9b17b4a4966ca8b",
      "size": 17406,
      "uri": "skill://local-media-qa-gate/scripts/make_controls.py"
    },
    {
      "digest": "sha256:2ca03f770911e31a09bf67ec0b30145d19ea630422835085bf1d147d0cd97cf5",
      "size": 45863,
      "uri": "skill://local-media-qa-gate/scripts/media_qa.py"
    },
    {
      "digest": "sha256:c8b45d1368304ad97d043045231122806f27e3f0cee62bd087755dfbe79e0604",
      "size": 813,
      "uri": "skill://local-media-qa-gate/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Run the estate's deterministic media-QA gate over finished audio, video or still files before delivery: loudness against named presets (podcast/youtube/ebu/…), true peak, loudness range, dead air, clipping, truncation, missing/silent track, black frames, frozen frames, stream alignment, caption↔audio offset, narration pace, presenter-name check, format and audio-format conformance, blank-still detection, and a conservative lip-sync correlation check. Per-check PASS/FAIL/SKIP with measured values, fail-closed (an unprobable file fails; a run that measured nothing exits non-zero). Fully local: ffmpeg/ffprobe + stdlib Python, no network, no API keys. Use when a podcast episode, trailer, img2video clip, festival audio file or verdict-pack media is about to ship, or when asked to QA, check or validate a media file's levels, silence, captions, sync or format.",
    "name": "local-media-qa-gate"
  },
  "uri": "skill://local-media-qa-gate/SKILL.md"
}
```
