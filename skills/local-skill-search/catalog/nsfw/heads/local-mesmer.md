---
name: local-mesmer
description: >-
  Operate or extend mesmer, NTRanch's consent-gated hypnosis
  content composer MCP server: 15 tools for consent profiles,
  envelope checks, canon, theme packs, engagement/replay
  triggers, server-owned sessions, playlists with typed
  compounding, and composite delivery. Use when you need to
  compose a mesmer session package, deliver a theme pack,
  create or amend a consent profile, build a playlist, deliver
  a composite, or operate the socket-activated service on
  primo. Consent is the spine: nothing is generated outside a
  profile the user created for herself, disclose-before-deliver
  is fail-closed, and revocation is total. Trigger keywords:
  mesmer, compose a mesmer session package, consent profile,
  envelope_check, theme pack, playlist compounding, composite
  delivery, disclose-before-deliver, MESMER-ENVELOPE-CLASS.
origin_lane: ntranch
content_label: nsfw
metadata:
  evidence:
    strength: self-reported
    supporting-families: 0
    maturity: unrated
---


# Mesmer — consent-gated hypnosis composer, gated

Mesmer is NTRanch's deterministic, consent-gated hypnosis
content composer (repo `NTRanch/mesmer`, server name `mesmer`,
Registry name `io.github.NTRanch/mesmer`): an MCP server that
composes complete hypnosis session packages (induction,
deepener, suggestion body, anchor installation, emergence,
aftercare), layered subliminal editions, and longitudinal
conditioning programmes as data for the estate runtime to
render. Mesmer composes and consents; it renders nothing
itself. Composition is seeded and reproducible: the same
request and seed yield the byte-identical package.

Version: **0.1.0 (development register)** — the version string
lives in `Cargo.toml` and `.well-known/server.json`. Earlier
1.0.0 / 1.1.0 stamps in the tree's history (and in `REPORT.md`,
the explicitly unpublished "mesmer 1.1.0 — implementation
report") are production-register history, restamped to 0.1.0
on 2026-12-01; they are not the current line.

Deployment: socket-activated systemd user service on primo
(`mesmer.socket` / `mesmer@.service`), binary
`~/.local/bin/mesmer`, socket
`~/.local/share/mesmer/mesmer.sock` (0600, owner-only; no
network listener), modern MCP era only (`2026-07-28`), rmcp
3.8.0. Data dir via `MESMER_DATA_DIR` (consent profiles and
the disclosure log live there). Canon lives in-tree as data
(`canon/*.toml`: blocks, effects, encoding, engagement,
patterns, playlists, themes).

**Not this skill:** authoring estate-original hypnosis
*audio* for Torogao — SSB-AM subliminal encoding, layered-track
construction, Addition D production law — is
`local-hypno-technique`, a different surface. Mesmer's
composer targets the formats that skill's Torogao build
landed; the technique parameters themselves stay there.

Sources used for this skill (2026-12-02): GitHub
`NTRanch/mesmer` is current and was read through the
`custom.github-ntranch` connector (README, `docs/PLAN.md`,
`.well-known/server.json`, `.well-known/agent-card.json`,
`Cargo.toml`). The primo mirror's `origin/main` is stale
(plan + README only); its working tree on branch
`pax/mesmer-1.1.0-20261127` @ `ae9f047` holds the full code
tree and was used for the tool/gate/store census
(`src/tools.rs`, `src/gate.rs`, `src/consent.rs`,
`src/store.rs`, `canon/*.toml`). Where the two disagree, the
working tree's code is the surface of record.

## Consent and safety — the spine (read first)

These are structural. They are the server's reason for its
gates. Do not operate mesmer around them, and never present
one as optional:

1. **The consent profile is the consent act.** Mesmer
   generates nothing for a user without a consent profile: a
   typed, versioned record the user creates in an alert
   state, beginning with an adult attestation and the plain
   statement of what use means — *"Using this is consenting
   to be hypnotized within the bounds recorded here."* The
   profile enumerates allowed effect classes (the closed
   canon taxonomy), the user's own additional exclusions, an
   intensity ceiling (typed 1..=10), a maximum session length
   (1..=180 minutes), and three **separate, default-off
   grants** — subliminal layers, trigger persistence beyond
   a session, and longitudinal programmes. Each grant is its
   own act; none rides along with another.
2. **The envelope bounds everything.** Consent attaches to
   the *envelope* — the classes, themes, bounds, and ceiling
   in the profile. Payloads inside the envelope need not be
   previewed (that in-the-moment unawareness is the
   experience the user asked for); payloads outside it are
   refused by the pure `decide()` gate. The taxonomy is
   closed: unknown classes refuse, they do not pass, and
   classes smuggled under synonyms refuse the same way.
3. **Disclose-before-deliver, fail-closed.** Everything
   mesmer delivers is written to the **disclosure log in
   full** — every line, layer, and encoded payload — *before*
   the caller sees it. If the disclosure cannot be recorded,
   the delivery refuses with `MESMER-DISCLOSURE-FAILED`: no
   payload, no cadence consumed, no record gap. Unawareness
   is in-the-moment, never in-the-record.
4. **Consent cannot grow in trance.** Envelope-widening
   amendments (adding a class, raising the ceiling, raising
   max session minutes, adding a grant) require a fresh
   alert-state act and are refused while a session for that
   profile is active (`MESMER-WIDEN-IN-SESSION`). Creating a
   profile is likewise refused while any session is active.
   Narrowing — lowering a ceiling, removing a class,
   revoking a grant — is accepted at any time, from any
   state, effective immediately.
5. **Revocation is total, immediate, and ungated.**
   `consent_revoke` closes all of the profile's sessions,
   kills any playlist run bound to it, deletes its playlists,
   and deletes the profile in the same act. There is no
   gate on revocation and no resume: a revoked session's
   handle records nothing, ever.
6. **Longitudinal programmes are expiring grants.** A
   programme exists only under the longitudinal grant,
   carries an expiry (cap 28 days) after which it halts
   until renewed in an alert state
   (`MESMER-PROGRAMME-EXPIRED`), and enforces the profile's
   cadence caps (per-session delivery cadence cap in canon;
   programme cadence cap per day, max 8). Enrolment, renewal,
   and revocation are all user acts with records.
7. **Grounding and the off-ramp cannot be disabled.** Every
   session package ends with emergence and an aftercare
   block; every installed trigger is registered with its
   removal procedure at installation time. Rendering
   obligations ride in every delivery payload:
   `stop_cue_ends_session_at_once`,
   `never_for_driving`, and
   `emergence_and_aftercare_close_every_session`. A consumer
   that cannot honour the stop obligation does not get
   packages.
8. **Standing content rules.** No suggestion class may
   target the user's ability to refuse, stop, or remember
   the disclo
<!-- head truncated at 6000 body chars — the full text is one step deeper -->

## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-mesmer/SKILL.md (~4955 est. tokens)
