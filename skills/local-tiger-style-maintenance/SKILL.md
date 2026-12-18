---
name: local-tiger-style-maintenance
description: "Maintain the fleet's 73 local-tiger-style-* guides with a recurring audit loop: a driver gathers each guide, live upstream/toolchain probes, and landed-practice evidence from AGENTS.md/MEMORY.md/TOOLS.md, then a capable LOCAL model served by rose on primo ONLY (rose-only serving rule — no cloud models, no llama-server, no external model APIs) reviews it. Mechanical drift (stale review dates, superseded validation evidence, dead tool names) is caught by the driver's checks and corrected with before/after listed; substantive doctrine changes are proposals for the Owner, never self-applied. Use when auditing, refreshing, or expanding a tiger-style guide, when a language/tool releases a new version, or when a tranche record must state whether the model step ran. The model step is a single named call site (rose_review) in the driver; if rose is unreachable the step is recorded NOT RUN with its cause — a model run is never fabricated."
metadata:
  content_label: sfw
---

# Tiger Style Guide Maintenance

## Purpose

Keep the 73 `local-tiger-style-*` guides true against two moving
targets: upstream language/tool releases, and the estate's own
landed practice (rulings in AGENTS.md / MEMORY.md / TOOLS.md and the
day's records). Drift is **caught and corrected**, not just
documented: the driver runs mechanical drift checks, the reference
artefacts a guide carries are re-validated on the live toolchain,
and mechanical corrections land with before/after listed in the
run's REVIEW.md. Anything that changes doctrine is a proposal for
the Owner.

## Artefact of record

- Driver: `~/workspace/night-hardening-20261208/T-C/tiger_style_audit.py`
  (Python, Tiger Style Python; stdlib only; bounded everything).
- Per-guide outputs: `proposals-<guide>.json` (machine record,
  includes the model step's status verbatim) and
  `review-<guide>.md` (fragment for the tranche REVIEW.md).

## The loop (per guide, per pass)

1. **Gather.** The driver reads the guide's SKILL.md + `references/*.md`,
   hashes SKILL.md (sha256), and extracts every version and date the
   guide mentions.
2. **Probe upstream.** Live, read-only probes of the toolchain the
   guide governs (e.g. `rustc --version`). Tools are resolved
   through `~/.cargo/bin` explicitly — hatch's non-interactive PATH
   omits it, and a bare lookup is a false NOT-INSTALLED (TOOLS.md).
   A subject with no local probe is recorded NOT-PROBED, never silent.
3. **Gather landed practice.** Bounded grep of AGENTS.md, MEMORY.md,
   TOOLS.md for the guide's name; hits are evidence, capped and cited
   by file.
4. **Mechanical drift check.** The driver compares probed versions
   and the guide's date span against the guide's own review-date and
   validation claims. Each check that fires is a finding the pass
   must dispose of: land the mechanical correction, or write the
   proposal. A finding left as a bare note does not close.
5. **Re-validate carried artefacts.** Where a guide carries a
   complete reference module or example with a validation record,
   re-run it on the live toolchain before touching its review date:
   the new date rests on the new run, and the run is appended to the
   validation record (history is struck/corrected per rule 13, never
   silently rewritten).
6. **Model review — rose ONLY.** The driver calls the single named
   call site `rose_review()`: one bounded chat request to rose on
   primo (loopback :11434, `rose-serve.service`) via primo-ssh,
   default model `hf-devstral-24b-tools`. No other model endpoint
   exists in the driver. If rose is unreachable, the step is
   recorded **NOT RUN** with the cause in the JSON record, the
   REVIEW.md, and the tranche record. Never fabricate a model run,
   and never substitute a cloud model.
7. **Adjudicate the model's findings.** Model output is evidence,
   not verdict: verify each finding against the guide text and the
   probed/recorded facts before it becomes an edit or a proposal.
   Findings that misread the guide or the estate record are rejected
   in REVIEW.md with the reason. (First pass, 2026-12-08: 5 of 10
   model findings were rejected on exactly this ground.)
8. **Dispose.** Mechanical corrections (dates, version numbers,
   dead tool names, superseded validation evidence) land, each
   listed before/after in REVIEW.md. Substantive findings become
   numbered proposals for the Owner. The tranche record states the
   model-run status honestly (ran via rose / NOT RUN + cause).

## Run it

```sh
cd ~/workspace/night-hardening-20261208/T-C
python3 tiger_style_audit.py --self-test          # driver checks
python3 tiger_style_audit.py rust --out-dir audit-out   # full pass, rose model step
python3 tiger_style_audit.py rust --no-model --out-dir audit-out  # evidence-only pass
```

Cadence: run a pass over a guide when (a) its language/tool ships a
release the fleet adopts, (b) an estate ruling touches its doctrine
(the same day, not the next sweep), or (c) its review date is the
oldest in the fleet census. Subsets are named per pass; a pass over
all 73 is `GUIDES_PER_RUN_MAX`-bounded and should be split by
language family.

## Rules that bind every pass

- **Rose-only serving** (Owner, 2026-11-17): anything that would use
  a llama-server uses rose; no cloud models for this loop, ever.
- **Mechanical lands, substantive proposes.** When in doubt which
  class a change is, it is substantive.
- **Curative over cosmetic** (Owner, 2026-12-08): a step that
  documents drift without a mechanism to catch/correct it does not
  close the item.
- **Skill-trust recording:** every skill loaded in a pass is named
  in the tranche record.
- **No record, no completion:** the pass is claimable only from its
  REVIEW.md + the tranche RECORD.md carrying the gate verdicts.
