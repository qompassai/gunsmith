# skill-card: local-midi-generation

Generate MIDI files as chart-source music for the estate's games: compose melodies, chord progressions, and rhythm patterns with proper music theory using the vendored, audited MIDI Generation bundle (MIT, tubone24 via mcprush). Use when creating or prototyping music for light-show (chart extraction), Strobe's D6 music layer (beat charts), or as design input to atelier S3 (Aria) — notation work, not rendered audio. Do NOT use for trailer-music selection (tabled) or for generating finished audio (that is ACE-Step/Aria's lane).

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
    "skill_md_sha256": "0aaef88046443f246f481f90df16884337d11cd72d4e979647cca088c198015b"
  },
  "files": [
    {
      "digest": "sha256:ff94374c6866dcef2a3474db0de6ff3cea7c3eb2d686e1295a29524782b7412b",
      "size": 3010,
      "uri": "skill://local-midi-generation/PROVENANCE.md"
    },
    {
      "digest": "sha256:0aaef88046443f246f481f90df16884337d11cd72d4e979647cca088c198015b",
      "size": 3663,
      "uri": "skill://local-midi-generation/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-midi-generation/flake.lock"
    },
    {
      "digest": "sha256:539e49ea141fa6898c4f137508447173640489259b733d3e9f5c7bda33906d63",
      "size": 1385,
      "uri": "skill://local-midi-generation/flake.nix"
    },
    {
      "digest": "sha256:36d8be5c973f5b03b2370ea3df275e6e835d85e671c3f0d28818855675307478",
      "size": 25282,
      "uri": "skill://local-midi-generation/vendor/bundle.tar.gz"
    },
    {
      "digest": "sha256:6efd3c598267b7b7dc859a2131485c137ac3dadb86022e260ddc78955f711465",
      "size": 2781,
      "uri": "skill://local-midi-generation/vendor/midi-generation/.mcprush.json"
    },
    {
      "digest": "sha256:5b5ff201b4c9fa40787b6b32656c0f9ef95592bff9bc55d05f8063ba66a56f80",
      "size": 2546,
      "uri": "skill://local-midi-generation/vendor/midi-generation/LICENSE.txt"
    },
    {
      "digest": "sha256:ec54ab5ab45b419e5fe8c5d718ddde557809c3a4a91602638538e1a7d11f4139",
      "size": 6577,
      "uri": "skill://local-midi-generation/vendor/midi-generation/README.md"
    },
    {
      "digest": "sha256:a19c5131bb605e510bcdcbebb28f1442ca42a5cdef9c0b402ad78360948439bd",
      "size": 4779,
      "uri": "skill://local-midi-generation/vendor/midi-generation/SKILL.md"
    },
    {
      "digest": "sha256:c51c53120b08dfdab01dee72dd9044994ed76d6b37fe5d7f2e896cc6298a0fa6",
      "size": 436,
      "uri": "skill://local-midi-generation/vendor/midi-generation/midi_types/__init__.py"
    },
    {
      "digest": "sha256:30af652db4249f2da5dccb5dfcb666e0360b51a53064d2542715b8c91be71c96",
      "size": 6523,
      "uri": "skill://local-midi-generation/vendor/midi-generation/midi_types/gm_instruments.py"
    },
    {
      "digest": "sha256:a88bf1b50b1a3120d8584c1e27ebc68233941c6ddb067482833da3b41e04074c",
      "size": 1585,
      "uri": "skill://local-midi-generation/vendor/midi-generation/midi_types/music.py"
    },
    {
      "digest": "sha256:fdb2e7ef2a14b9ab52cab36fb07414bcdcf8949f1aa3c4dbf4462f852b7148ea",
      "size": 178,
      "uri": "skill://local-midi-generation/vendor/midi-generation/requirements.txt"
    },
    {
      "digest": "sha256:00e9cc2f7a838f96dec935121b0983fcb54935de961998acefca5c3b2bc31a21",
      "size": 3135,
      "uri": "skill://local-midi-generation/vendor/midi-generation/resources/chord-progressions.md"
    },
    {
      "digest": "sha256:b27151a4a9124e017414a83c492448d4770699edf8a140f4285fd3dd44e66a25",
      "size": 5085,
      "uri": "skill://local-midi-generation/vendor/midi-generation/resources/counterpoint.md"
    },
    {
      "digest": "sha256:ee577838ef2bd1e17fcec89c8e522c1a802f656de92f37773311e4bfcf8ecb77",
      "size": 4640,
      "uri": "skill://local-midi-generation/vendor/midi-generation/resources/modes-scales.md"
    },
    {
      "digest": "sha256:781e587c1dccc2b09f58a336cee7832261ce310b815c24cd48fc482a930d6d59",
      "size": 3480,
      "uri": "skill://local-midi-generation/vendor/midi-generation/resources/music-theory.md"
    },
    {
      "digest": "sha256:9c13e96384b74d8807c25576f6658f627462b554231f8424f96e335e512c4d99",
      "size": 5983,
      "uri": "skill://local-midi-generation/vendor/midi-generation/resources/orchestration.md"
    },
    {
      "digest": "sha256:09dfabf79b48a203dbbf2608c5254e5a3d0b2a706033e503a0c9b1027e07c6af",
      "size": 4980,
      "uri": "skill://local-midi-generation/vendor/midi-generation/resources/rhythm-patterns.md"
    },
    {
      "digest": "sha256:e46e2244bd959ed8df2398353fc97eb0ec018083af03778158de99b74ebb6ef0",
      "size": 4077,
      "uri": "skill://local-midi-generation/vendor/midi-generation/resources/voice-leading.md"
    },
    {
      "digest": "sha256:1aeda83251e2430ffe8e6b4a49bb8ca7c0f3daa66fff5f441aa4994d0cd63ce9",
      "size": 624,
      "uri": "skill://local-midi-generation/vendor/midi-generation/skills/__init__.py"
    },
    {
      "digest": "sha256:686db018221ad0db97ba12e7d3363b9771ad86526862560271f2e11183ebf859",
      "size": 5145,
      "uri": "skill://local-midi-generation/vendor/midi-generation/skills/convert_to_wav.py"
    },
    {
      "digest": "sha256:46feaeed71e4c9d510ea47c5e8e63df5f6df92471d471370fcd7daa52d35e991",
      "size": 6507,
      "uri": "skill://local-midi-generation/vendor/midi-generation/skills/generate_midi.py"
    },
    {
      "digest": "sha256:23e09d1666ae759fe6bff5ad3a122cedf793130375ce996a1b8baca859e5f5b6",
      "size": 3335,
      "uri": "skill://local-midi-generation/vendor/midi-generation/skills/normalize_composition.py"
    },
    {
      "digest": "sha256:210c19f4a0f4ccb756a11bc39ccaf9525010014fc3f2f8a7ea28ebc45fdd280e",
      "size": 3978,
      "uri": "skill://local-midi-generation/vendor/midi-generation/skills/refine_composition.py"
    }
  ],
  "frontmatter": {
    "description": "Generate MIDI files as chart-source music for the estate's games: compose melodies, chord progressions, and rhythm patterns with proper music theory using the vendored, audited MIDI Generation bundle (MIT, tubone24 via mcprush). Use when creating or prototyping music for light-show (chart extraction), Strobe's D6 music layer (beat charts), or as design input to atelier S3 (Aria) — notation work, not rendered audio. Do NOT use for trailer-music selection (tabled) or for generating finished audio (that is ACE-Step/Aria's lane).",
    "name": "local-midi-generation"
  },
  "uri": "skill://local-midi-generation/SKILL.md"
}
```
