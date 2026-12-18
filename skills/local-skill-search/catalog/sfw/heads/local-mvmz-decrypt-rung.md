---
name: local-mvmz-decrypt-rung
description: >
  Decrypt RPG Maker MV/MZ encrypted images (.rpgmvp to PNG) with fathom
  under never-record discipline: the key is read from the title's own
  data/System.json (encryptionKey) at runtime, held in memory only, and
  never written to any log, manifest, error, fixture, or commit. The lane
  is the images half of the MV/MZ encrypted-media story; the audio half
  (.rpgmvo/.rpgmvm) predates it in audio_re.rs and shares one decrypt
  core. Commissioned by D-1651 (2026-11-16) to close audit item B-03 in
  the D-1563 remake programme. Trigger keywords: rpgmvp, rpg maker mv,
  rpg maker mz, mv/mz decrypt, encryptionKey, never-record, fake header,
  RPGMV, extract_rpgmaker_mv_images.
content_label: sfw
metadata:
  evidence:
    strength: reviewer
    supporting-families: 1
    maturity: provisional
---


# MV/MZ Decrypt Rung

## The discipline (the rung's reason to exist)

- The decryption key is read from the title's own data at runtime
  (`data/System.json`, field `encryptionKey`) and held in memory only.
- The key is **never recorded**: not in logs, manifests, error
  messages, census output, test fixtures, or commits. Test fixtures
  use a synthetic key generated inside the test. Error paths must not
  echo key material — a malformed key errors with its *length*, never
  its value.
- Decryption happens on primo; plaintext goes only into the RE-tree
  study area / the caller's output dir — study material, never
  shipped.
- The census is untouched by this lane: it still records only the
  boolean (encrypted or not). Decryption is a separate, explicit
  operation.

A violation of any line above fails the rung, however well the
decryption itself works.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-mvmz-decrypt-rung/SKILL.md (~2217 est. tokens)
