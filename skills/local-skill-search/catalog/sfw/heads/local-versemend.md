---
name: local-versemend
description: >-
  Author and gate versemend, the fantasy RPG that teaches real
  Tiger Style Lua: the 14-domain curriculum, commission and
  inscription-repair authoring (planting the seam), guild-trial
  gate suites split half validation / half adversarial, the
  three-route interpreter determinism proof (in-process mlua,
  system Lua, LuaJIT strand via jitrunner), and the nine root
  gate scripts. Use when building a versemend domain, writing a
  level/repair/trial, running its gates or proofs, or packaging
  its Android build. Distinct from local-tiger-style-lua (which
  teaches the agent to write Lua; this skill teaches authoring
  a curriculum that teaches it).
  Trigger keywords: versemend, domain authoring, guild trial,
  inscription repair, strand-proof, selftest, stage1-gates,
  gate2.sh, jitrunner, Spellwright.
origin_lane: ntranch
content_label: sfw
metadata:
  evidence:
    strength: self-reported
    supporting-families: 0
    maturity: unrated
---


# Versemend — curriculum authoring and determinism proof

Repo `NTRanch/versemend`. A fantasy RPG where you mend a
kingdom's failing magic by **writing real Lua**: commissions
teach one language domain at a time, inscription repairs hand
the player a real program with a seam in it to fix in the
embedded interpreter, and each domain ends in a guild trial.
What is taught is **Tiger Style Lua** (contracts before code,
bounded loops, errors as values). Free on release.

**Status of record (README):** in development — Domains 1–2
built and fully gated (**147 checks, zero failures**, identical
proof transcripts across all three routes); Domains 3–14 are
built one at a time, **in curriculum order**. Host: Rust
(Bevy 0.20 shell) + mlua vendored Lua 5.5.1, `host/` crate
(cdylib+rlib); satellites `jitrunner/` and `versemend-tui/`.

**Recorded observation — version-register anomaly (do not
"fix"):** `host/Cargo.toml` carries `versemend 1.0.0` while
`jitrunner` and `versemend-tui` sit at 0.1.0 and there is no
workspace manifest. Under the estate two-register rule a title
with 2 of 14 domains built belongs in the development register
(0.x); 1.0.0 is a production-register commitment not yet
earned. Re-versioning is an **Owner act** — record the anomaly
wherever the version is cited; never silently bump or correct it.

## The 14-domain curriculum

From first values and control flow through tables, closures,
metatables, coroutines, to the C API and embedding. Each domain
is a region of the kingdom with its own master, commissions, and
trial. Level data lives in `host/game/levels.lua`; all other
in-game text in `host/game/content.lua` (one home, so the
sanitization sweep has one throat); reference solutions live in
`host/tests/fixtures.lua`, **never in the game**.

### Level record format (from Domain 1, the worked example)

Each level is data: `id` (`d1l1`), `domain`, `number`, `title`,
`mechanism`, `verb`, `brief` (in-fiction commission text),
`demo` (demonstration cards: title, lines, boxes — watch the
mechanism work once, in the world), `contract` (the exact
signature and return spec, stated before code), `starter` (the
program **with the seam planted** — a draft that does the wrong
thing in exactly the way the lesson targets, with the seam
commented), `provides`, `tests`, and a hint ladder. For every
test, `say` holds the plain words the domain's master speaks
when that test is the first to fail.

### Authoring discipline

1. **Curriculum order is law.** Build domains in sequence; a
   later domain may only use mechanisms earlier domains taught.
2. **The seam is the lesson.** A repair's starter must fail for
   the one reason the level teaches (Domain 1's census counts
   places, not kinds) — not from incidental breakage. If a
   player can pass without learning the mechanism, the seam is
   wrong.
3. **Trial gate suites split half validation / half
   adversarial** — test ids `v*` / `a*`, each with its `say`
   line. Adversarial cases probe the contract's edges (absence
   as a value, `false` as a value, empty input), never trivia.
4. **Contracts before code**, in the level record and in the
   starter's header comment, worded identically.
5. Backlash charges time, never knowledge: a failed gate returns
   the player to the editor with their draft intact and the
   gate's finding spoken — author failure paths to that rule.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-versemend/SKILL.md (~1834 est. tokens)
