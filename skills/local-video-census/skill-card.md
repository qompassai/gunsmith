# skill-card: local-video-census

Take a deterministic census of a video file before any audit, adaptation, or production planning that depends on what the video actually is: stream/format facts from ffprobe, a cut census (shot count, shot-length distribution, cuts per minute), a cadence census (duplicate-frame ratio — full-cadence vs held-frame), active-area geometry over time (letterbox/pillarbox segments, black segments), an audio census (integrated LUFS, true peak, loudness range, silence map), and captioned evidence stills. Output is one structured census (JSON + Markdown): every number carries its method, anything unmeasurable is NOT MEASURED, never estimated. Fully local (ffmpeg/ffprobe + stdlib Python); nothing played aloud. Use when a video arrives for fathom-style audit (a reference video to learn from, a candidate for adaptation, a delivered cut to characterise), when a plan needs the reference's cut density / cadence / geometry / loudness, or when asked to census, characterise, or take the measure of a video file.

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
    "skill_md_sha256": "2d5905b3576532f64822b0596ba17d2bd512e616fca99a53fb254a6789aa5366"
  },
  "files": [
    {
      "digest": "sha256:2d5905b3576532f64822b0596ba17d2bd512e616fca99a53fb254a6789aa5366",
      "size": 7458,
      "uri": "skill://local-video-census/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-video-census/flake.lock"
    },
    {
      "digest": "sha256:4d5e7c796ba95bef361f4b0063f4e00bfc4f1a0a837a92e5beede42f7408bb60",
      "size": 1071,
      "uri": "skill://local-video-census/flake.nix"
    },
    {
      "digest": "sha256:1d84b455eb22116e7a44000ff324dfb00fc9d0d33a4dfc291c92754d67154ac4",
      "size": 2925,
      "uri": "skill://local-video-census/references/THRESHOLDS.md"
    },
    {
      "digest": "sha256:98d1f01f21ab2335500fbd586013cb3eb0f32fa045926d2ae5765833ccf042fc",
      "size": 3707,
      "uri": "skill://local-video-census/scripts/make_controls.py"
    },
    {
      "digest": "sha256:6ae8da8cd40078b03682bb418b034c2facf622856fc2f8c1d69258e32b78d9b3",
      "size": 28898,
      "uri": "skill://local-video-census/scripts/video_census.py"
    }
  ],
  "frontmatter": {
    "description": "Take a deterministic census of a video file before any audit, adaptation, or production planning that depends on what the video actually is: stream/format facts from ffprobe, a cut census (shot count, shot-length distribution, cuts per minute), a cadence census (duplicate-frame ratio — full-cadence vs held-frame), active-area geometry over time (letterbox/pillarbox segments, black segments), an audio census (integrated LUFS, true peak, loudness range, silence map), and captioned evidence stills. Output is one structured census (JSON + Markdown): every number carries its method, anything unmeasurable is NOT MEASURED, never estimated. Fully local (ffmpeg/ffprobe + stdlib Python); nothing played aloud. Use when a video arrives for fathom-style audit (a reference video to learn from, a candidate for adaptation, a delivered cut to characterise), when a plan needs the reference's cut density / cadence / geometry / loudness, or when asked to census, characterise, or take the measure of a video file.",
    "name": "local-video-census"
  },
  "uri": "skill://local-video-census/SKILL.md"
}
```
