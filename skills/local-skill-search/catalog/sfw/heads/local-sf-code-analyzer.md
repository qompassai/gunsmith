---
name: local-sf-code-analyzer
description: >-
  Scan and fix Salesforce code with Salesforce Code Analyzer (v5) and the lightning-flow-scanner through the `sf` CLI: run scans over Apex, flows, and metadata from the terminal or from the Owner's Neovim (which wires the analyzer as a linter), read the results, triage violations by severity, and drive the fix-verify loop until the scan is clean or the remainder is consciously accepted. Use when the user asks to "run code analyzer", "scan this apex", "check this flow", "fix the analyzer violations", or mentions PMD, ESLint-for-LWC, RetireJS, DFA, or flow-scanner findings. Companion to apex-dev, which owns the edit/test/deploy loop this feeds.
content_label: sfw
---

# Salesforce Code Analyzer

Code Analyzer is an umbrella: one `sf` command runs several engines —
PMD (Apex and more), the separate `sfge` engine (the DFA graph-engine
rules — data-flow analysis is `sfge`, not part of PMD), ESLint (LWC /
JavaScript), RetireJS (known-vulnerable JS libraries), and the
lightning-flow-scanner rules for flows — and merges their findings into a
single report. Treat its output as a worklist, not a verdict: severity and
rule context decide what must be fixed.

## Run a scan

```bash
# Whole project (from the SFDX project root)
sf code-analyzer run -w force-app -f report.html

# Targeted: one class, one flow directory, machine-readable output
sf code-analyzer run -t "force-app/main/default/classes/AccountService.cls" -f results.sarif
sf code-analyzer run -t "force-app/main/default/flows" -f results.csv

# Only certain engines or rule categories
sf code-analyzer run -w force-app --rule-selector "pmd:Recommended" 
```

- `-w` = workspace paths (files/dirs to scan), `-t` = specific targets.
- Formats: `html` for the Owner to read, `sarif`/`csv` for agents to process.
  Produce both when the scan is a deliverable. Note: plugin 5.16.0's
  `sf code-analyzer run` has **no `--json` flag** (verified against live
  help, sf 2.159.7 / code-analyzer 5.16.0, 2026-12-01) — machine-readable
  output goes through `-f <file>` with the format chosen by the file
  extension (`.sarif`, `.csv`, `.xml`, …), never a `--json` switch.
- Exit status is non-zero when violations at/above the severity threshold
  are found — a non-zero exit with a written report is a *successful scan
  with findings*, not a failed command. Read the report either way.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-sf-code-analyzer/SKILL.md (~1300 est. tokens)
- skill.yaml — 864 bytes
