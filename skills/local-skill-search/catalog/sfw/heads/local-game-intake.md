---
name: local-game-intake
description: >
  Intake studied games into the NTRanch RE tree on primo:
  hash-before-extract into one per-game directory per title,
  a manifest line per job, Downloads and bulk-directory sweeps
  classified fail-closed, hash-dedupe verdicts on re-homed
  pairs, a two-layer engine census, version pairs flagged for
  mechanics diffing, and a mechanical pick for the follow-on
  extraction pilot. Reference material only: knowledge
  transfers, assets never ship. Use when new game archives or
  loose builds land in Downloads or an unknown bulk directory,
  when re-homing a title already in the tree, when censusing
  the RE tree by engine, or when reporting an intake pass.
  Trigger keywords: game intake, RE tree intake, downloads
  sweep, archive extraction pipeline, hash dedupe, engine
  census.
content_label: sfw
metadata:
  evidence:
    strength: reviewer
    supporting-families: 1
    maturity: provisional
---


# Game Intake — extraction, census, RE tree

NTRanch RE lane. Studied games are reference material — the BASEDKICK
rule from local-strobe-asset-intake applies in full: knowledge
transfers, assets never ship, and nothing from the RE tree enters a
publishable build. Skill-first (2026-10-21): a protocol, not a server.
Programme home: `~/workspace/game-intake-20261102/` (the 2026-11-02
pass: summaries, census, dedupe on disk; `INTAKE-REPORT.md` the final
artifact; 113 dirs in the tree).

## 1. Intake home and the manifest

**Amendment 2026-12-09 (corpus-screen tranche 1): the unsandboxed
host extraction route below is RETIRED for untrusted holdings.**
Game archives are corpus material: no holding has ever been
malware-screened, and bare `unrar`/`7z`/`unzip` on the analyst
host was the estate's open front door. Extraction now runs
through the corpus-screen tool (sibling tool, design of record
`~/workspace/corpus-screen-20261209/DESIGN.md`): a corpus
declaration names the archives (path + sha256), the tool's
listing verdict gates extraction, and extraction itself runs
inside its bubblewrap + systemd-scope sandbox into quarantine.
Only a screening-CLEARED archive's extracted tree is placed into
the per-game directory. Where a format is not yet covered by the
tool's openers, the tool's listing verdict still gates the job
and any extraction runs only inside the same sandbox shape —
never as a bare host command against an untrusted holding. The
pre-amendment text is struck through in place per rule 13, not
deleted.

**Amendment 2026-12-09 (the fold): the screening tool is now
fathom's intake module.** By Owner ruling (the Owner, 2026-12-09
16:38 PT) the corpus-screen pipeline folded into fathom as
the `fathom-intake` crate; there is no sibling tool. The
route this skill names is fathom's core-profile intake
tools: `intake_declare` (build the corpus declaration over
the holding), `intake_verify_declaration` (hash-verify it),
`intake_preflight` (provision + verify the sandbox), and
`intake_screen` (the gated listing + sandboxed extraction
into quarantine). The by-hand surface over the same code
paths is the `fathom-intake` binary. The discipline is
unchanged by the fold: the declaration names the archives,
the listing verdict gates extraction, extraction runs only
inside the module's bubblewrap + locked-closure sandbox,
and only a screening-CLEARED tree is placed into the
per-game directory. `intake_preflight` and `intake_screen`
are execute-class: the operator names them in the fathom
config's `allow_tools` before a lane calls them.

- Home: primo `~/.local/share/ntranch-game-re/`, one
  per-game directory per title. ~~Extraction happens in place
  into that directory~~ Extraction happens in the screening
  tool's quarantine; the cleared tree is placed into that
  directory; the archive is kept as recorded.
- Every archive is sha256'd BEFORE extraction. No hash, no
  extraction — the hash is the identity the manifest,
  dedupe (§4), and any later re-download comparison rely on.
- Every job writes one `manifest.jsonl` line in the shape of
  `summary.json`: `slug`, `game_dir`, `archive`,
  `archive_bytes`, `sha256`, `tool`, `extract_rc`, `status`,
  `extracted_files`, `extracted_bytes`, `seconds`, plus (since
  the 2026-12-09 amendment) `screen_run` (the screening run
  record path) and `screen_verdict` (the item's SCREEN_*
  verdict).
- ~~Tool per format, no substitutions: `unrar` for `.rar`,
  `7z` for `.7z`, `unzip` for `.zip`, `unzip-apk` for
  `.apk`. (Sweep B also evidenced `bsdtar` for a
  `.tar.bz2` Ren'Py build; use it only for that format.)~~
  Tool per format lives inside the screening tool's locked
  closure (7z peels one container layer at a time; the ZIP
  central directory is parsed by the tool itself). There is no
  analyst-shell extraction step for untrusted holdings.
- Multipart RAR: open part 1 only; later parts are pulled
  in automatically. A set missing later parts is FAILED
  and named, never worked around. Proven: Projekt_Melody
  missing part5+ was excluded from ground truth until the
  Owner re-downloaded; the single whole file the Owner
  later supplied supersedes the set and is the copy of
  record.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-game-intake/SKILL.md (~3233 est. tokens)
