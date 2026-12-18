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
metadata:
  evidence:
    strength: reviewer
    supporting-families: 1
    maturity: provisional
  content_label: sfw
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

## The format (measured against real titles before coding)

MV and MZ use one byte format; only the on-disk layout differs
(MV: game root holds `www/` with `data/` and `img/` beneath it;
MZ: `data/` and `img/` sit at the game root).

- Every encrypted payload opens with a 16-byte fake header whose
  first five bytes are the ASCII `RPGMV`. Drop the header.
- XOR the first 16 body bytes with the 16-byte key (the 32 hex
  characters of `encryptionKey`); the rest of the body is verbatim.
- `.rpgmvp` decrypts to PNG, `.rpgmvo` to Ogg Vorbis (`OggS` magic),
  `.rpgmvm` to MPEG-4 audio (`ftyp` magic) — **audio, not video**,
  despite the extension and despite the brief that commissioned this
  rung calling it video. Side finding, reported not fixed: the
  census in `game.rs` files `.rpgmvm` under "movies"; the format
  truth is m4a audio.

Pre-build verification (bounded probe, key never printed): 13 titles
in the RE tree carry encrypted images in the standard layout;
**MCQ** (MV, `www` layout, 277 `.rpgmvp`, ~30 MB) sampled 40/40
valid PNG (first dims 432×384) and **Lilith_Awakens** (MV) 40/40
(960×960). No MZ-generation encrypted title exists in the tree;
MZ rests on the shared byte format plus a synthetic-layout fixture
test, and is reported as such — not as proven on a real MZ title.

## The tool

`extract_rpgmaker_mv_images` (Observe class, lane `rpgmaker`),
`crates/fathom-native/src/mvmz.rs`:

| Aspect | Contract |
|---|---|
| Inputs | `target` (game root or its `www/` parent), `output_dir` (both must sit under configured target roots) |
| Key source | `<root>/data/System.json` → `encryptionKey`; missing key → typed `UnsupportedTarget`; malformed → typed error naming only the length |
| Bounds | `MV_SYSTEM_JSON_BYTES_MAX` 16 MiB (System.json read), `MV_FILES_MAX` 100,000 files, `MV_FILE_BYTES_MAX` 256 MiB per file, `GAME_EXTRACT_BYTES_MAX` 4 GiB total plaintext |
| Decrypt core | `audio_re::mv_decrypt` / `mv_key_from_hex`, shared with the audio lane (made `pub(crate)` for this rung) — one implementation, never a second copy |
| Write rule | **Verify before write, stricter than the audio lane:** a payload is written only if it parses as PNG (signature + IHDR, dimensions recorded in the manifest). The audio lane writes `decrypted_unverified`; the image lane deliberately does not — an unverified PNG is indistinguishable from wrong-key garbage |
| Manifest | `manifest.json` in the output dir; per-file status `verified` / `bad_header` / `unverified` / `failed` / `skipped_budget`; verified rows carry bytes, width, height, sha256. No key material in any field |

Per-file refusals are typed outcomes (`DecryptRefusal::BadHeader` /
`::Unverified`) mapped to manifest statuses — one bad file never
aborts a title, and never produces a partial plaintext file.

Registering the tool moved the full-profile catalog 192 → 193; the
census-of-record assertion in `fathom-cli/src/composition.rs` was
updated in the same commit, with the lineage comment extended.
(That 192 → 193 step is landing-time truth; the full-profile
catalog of record is now **195** — composition.rs lineage
192 → 193 → 195, per the 2026-12-01 V3 validation.)

## Verifying a run (the gates, D-1651 landing record)

1. **Functional, real title.** MCQ end-to-end through the CLI:
   277 entries, **277 verified**, 0 of every refusal status. An
   independent verifier (full PNG chunk walk, CRC-32 on every chunk,
   manifest-dimension cross-check) parsed **277/277**, 30,419,171
   plaintext bytes.
2. **Never-record scan (the decisive gate).** After the full run
   including error paths, the real key was read in memory only and
   searched — lowercase hex, uppercase hex, raw 16 bytes — across
   every run artifact and the whole worktree (excluding `target/`
   and `.git`): **528 files, 36,770,008 bytes, 0 hits**. Sanity: the
   patterns do match the title's own `System.json`, so the zero is a
   true negative.
3. **Fail-closed, live fixtures** (synthetic key): wrong key → the
   real image records `unverified`, no PNG written; truncated files
   (10 bytes → `bad_header`; header-only 16 bytes → `unverified`),
   no PNG written; missing key → typed `unsupported_target` error,
   exit 1, message carries no key material. Error output dirs
   contained **0 PNGs** in total.
4. **Code gates** on the committed tree: `cargo test --workspace`
   **795 passed / 0 failed** (the rung adds 7 tests in `mvmz.rs`:
   3 validation, 4 adversarial — wrong key writes nothing, truncated
   and header-less payloads write nothing, missing key is a typed
   refusal, and a malformed-key error must not echo the submitted
   string; both handler tests also assert the synthetic key appears
   nowhere in manifest or evidence), clippy `-D warnings` clean,
   `cargo fmt --check` clean.
5. **Theodolite control gate** on the copy tree
   (`evidence/theo-tree`, `git archive` of the commit): rust-analyzer
   read path, 0 errors settled on all four changed files → planted
   type error seen (1, `E0308`) while an untouched file stayed 0 →
   restored byte-identical (sha256 `dfbd41c2…` both ways) → 0 again.
   Record: `evidence/theo-gate-record.json`. Same single-session and
   warmup discipline as the IoStore rung's gate.

## Failure modes and traps

- A title whose `System.json` lives somewhere else (packed,
  NW.js-wrapped, nonstandard layout) refuses as
  `UnsupportedTarget` — locate the real data root; do not go hunting
  for keys in other files, and never accept a key from the caller.
- `hasEncryptedImages: false` titles with stray `.rpgmvp` files will
  still decrypt if a key exists; the lane follows the key, not the
  flag.
- Budget refusals (`skipped_budget`) are per-file and recorded; a
  title larger than 4 GiB of plaintext needs a bounds ruling, not a
  quiet limit bump.
- The MZ gap is real: until an MZ-generation encrypted title enters
  the tree, MZ support is format-shared and fixture-tested only.

## Record

- Landing: fathom branch `pax/mvmz-decrypt-rung-20261116`, commit
  `c3b93c0` on base `1fde7c7` (origin/main at rung start, D-1651).
  **Landed state (corrected 2026-12-01, per the skill-library
  audit A-RUNG D4):** the rung commit (the `55923d7` line) is an
  ancestor of fathom main at `84e117a` — verified by primo
  ancestry test (`git merge-base --is-ancestor … main` → YES).
  The earlier "branch-local only — landing and push are a
  future ruling" claim was false and is struck: the rung is
  **on fathom main**.
- Evidence: primo `~/.local/share/pax/mvmz-decrypt-rung-20261116/evidence/`
  (gate logs, MCQ manifest + decrypted study PNGs, error fixtures,
  never-record scan, theodolite record).
- Bloch birth record: **attempted at rung close, refused by policy**
  — `memory_propose` (topic `never-record-key-discipline`,
  content_label sfw) answered `lease_required: no attention lease
  for pax on repo wt`; bloch's tool surface has no lease-grant tool,
  so the record awaits an operator-granted attention lease. The
  lesson text lives in this skill and in the rung report. A second
  lesson rides with it when the lease exists: the census `.rpgmvm`
  "movies" mislabel against the m4a truth.
