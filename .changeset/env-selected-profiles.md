---
"gunsmith": minor
---

Env-selected launch profiles: a card's launch profile may now select its launch by environment as well as by args. `invocation.env` is a typed field on the card model (it already existed in the wild in meister's authored declarations); a launch is identified by its (args, env) pair, `card_verify` re-fetches every declared launch under its own invocation, and `params.defaultProfile` — now typed — names the profile the bare launch serves, so an env-selected default (meister: MEISTER_PROFILE) verifies in full instead of standing on authored declarations alone. Args-only declarations (fathom's twelve) serialize and verify exactly as before. Landing act 2026-12-21 (Owner ruling 10:21 PT).
