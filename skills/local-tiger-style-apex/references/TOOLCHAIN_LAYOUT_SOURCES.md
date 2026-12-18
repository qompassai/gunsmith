# Tiger Style Apex — Toolchain, Repository Layout, and Sources

Detail file for `TIGER_STYLE_APEX.md`. Open when setting up or pinning
the Arch/diver toolchain, laying out an SFDX repo, or checking a
platform claim against its source.

## Arch Linux Development

The estate develops on Arch Linux with Neovim (diver) as the workbench;
the org is the runtime. The toolchain, pinned as a set:

| Tool | Role | Notes |
| --- | --- | --- |
| Salesforce CLI (`sf`) | Deploys, tests, org auth, analyzer host | Install via npm (`@salesforce/cli`) under a user-level Node (the estate's nvm-managed Node) or the official standalone Linux tarball; pin the version |
| JDK (estate: 17 / 21) | Runs the Jorje language server and Code Analyzer's Java engines | Resolved from `JAVA_HOME` by the diver apex_ls config |
| apex-jorje-lsp.jar | The Apex Language Server behind apex_ls | Ships with Salesforce's editor tooling; path configured in `lsp/apex_ls.lua` |
| apexfmt | The one formatter (§23) | Prebuilt Linux binary from the project's releases, or built from source with Go; version pinned per project |
| Code Analyzer plugin | PMD, SFGE, ESLint, RetireJS, CPD, flow engines | `sf plugins install @salesforce/plugin-code-analyzer`; its Java engines need the JDK, the flow engine needs Python 3.10+ |
| lightning-flow-scanner | Flow static analysis | Runs via Code Analyzer's flow engine (its maintained home in v5) or the standalone sf plugin |

Headless auth and the validation recipes are in the main guide (§27,
§19); verify the pinned set first with `sf --version` and `java -version`.

The Neovim loop mirrors them: apex_ls for diagnostics and navigation
(formatting disabled — apexfmt's hook owns format-on-save), the diver
`lua/dap/apex.lua` adapters for interactive debugging against a debug log
and for replay debugging from a saved log, and the `local-sf-code-analyzer`
skill's report discipline for triage — findings are a worklist with
severities, not a verdict (§29).

---

## Suggested Repository Layout

An SFDX project carrying this guide keeps the guide with the project
documentation (or in the skills collection), production metadata in the
default package directory, and boundary tests beside the code they cover:

```text
sfdx-project.json            Pinned sourceApiVersion; package directories
code-analyzer.yml            Analyzer engines, rule overrides, gate config
force-app/main/default/
  classes/                   Services, selectors, handlers, jobs, tests
  triggers/                  One trigger per object
  objects/  flows/  lwc/     Metadata by type, source format
docs/
  TIGER_STYLE_APEX.md        This guide, if vendored into the project
  assets/                    Optional real diagrams and media
```

Keep tool configuration, dependency pins, and CI checks under version
control. In this skill the guide and its detail files live in
`references/`, beside `../SKILL.md`. No image or video files are required.

Keep credentials, org auth files, deploy/test result artifacts, and
scratch directories out of version control (§19). Record tool versions in
CI logs, with environment values redacted.

---

## Sources

The supplied **TIGER_STYLE_LUA(8).md**, version 1.0, supplies the document
structure and engineering priorities. Its language-specific rules are
adapted, not mechanically renamed. Primary conceptual source:
[TigerBeetle Tiger Style](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md).

Platform and tool references (reviewed 2026-10-14; use documentation
matching your pinned API and tool versions):

- **[A1]** [Apex Developer Guide — Execution Governors and Limits](https://developer.salesforce.com/docs/atlas.en-us.apexcode.meta/apexcode/apex_gov_limits.htm) — the per-transaction limit table in §5, the uncatchable `LimitException`, per-test-method limits, scheduled Apex under synchronous limits, and the custom-metadata SOQL exemption.
- **[A2]** [Apex Developer Guide](https://developer.salesforce.com/docs/atlas.en-us.apexcode.meta/apexcode/apex_dev_guide.htm) — language reference and developer guide root: triggers, testing and deployment rules, Batch and Queueable Apex, user-mode database operations.
- **[A3]** [Salesforce Developer Limits and Allocations Quick Reference](https://resources.docs.salesforce.com/latest/latest/en-us/sfdc/pdf/salesforce_app_limits_cheatsheet.pdf) — static limits (default callout timeout, callout body sizes, SOQL run-time ceiling), trigger batch sizes, concurrent batch and scheduled-job ceilings, and the 250,000-or-licenses×200 daily asynchronous execution limit.
- **[A4]** [The Salesforce Developer's Guide to the Winter '27 Release](https://developer.salesforce.com/blogs/2026/10/developers-guide-to-the-winter-27-release) — Winter '27 ships API version 68.0; release cadence and API changes.
- **[A5]** [Elevate Your Team's Code Quality with Salesforce Code Analyzer v5](https://developer.salesforce.com/blogs/2025/07/elevate-your-teams-code-quality-with-salesforce-code-analyzer-v5) — Code Analyzer v5, its engines, rule selectors, and `code-analyzer.yml`.
- **[A6]** [forcedotcom/sf-skills — dx-code-analyzer-run](https://github.com/forcedotcom/sf-skills/blob/HEAD/skills/dx-code-analyzer-run/SKILL.md) — engine inventory (`pmd`, `sfge`, `flow`, `cpd`, `retire-js`, `eslint`, `regex`, `apexguru`) and severity taxonomy for the v5 CLI.
- **[A7]** [Secure Apex Code with User Mode Database Operations](https://help.salesforce.com/s/articleView?id=release-notes.rn_apex_UserMode_Database_Operations_Pilot.htm&language=zh_CN&release=232&type=5) — the `AccessLevel` parameter on `Database` query and DML methods and what user mode enforces (CRUD, FLS, sharing); the mechanism is GA in the current Apex Developer Guide [A2].
- **[A8]** [apex-recipes — StripInaccessibleRecipes](https://github.com/trailheadapps/apex-recipes/wiki/StripInaccessibleRecipes) — Salesforce's own sample code for `Security.stripInaccessible` and `SObjectAccessDecision`.
- **[A9]** [octoberswimmer/apexfmt](https://github.com/octoberswimmer/apexfmt) — the formatter of §23: behavior, flags (`-w`, `-l`, `-s`), tab indentation, installation.
- **[A10]** [Flow-Scanner/lightning-flow-scanner](https://github.com/flow-scanner/lightning-flow-scanner) — the open-source flow scanner; in Code Analyzer v5 its rules live on as the `flow` engine.
- **[A11]** [Apex Language Server (Salesforce VS Code extensions guide)](https://developer.salesforce.com/docs/platform/sfvscode-extensions/guide/apex-language-server.html) — the Jorje-based language server behind apex_ls, as referenced by the diver configuration.
- **[A12]** [Prettier Code Formatter (Salesforce Extensions for Visual Studio Code)](https://developer.salesforce.com/docs/platform/sfvscode-extensions/guide/prettier.html) — Salesforce's documented formatting route: Prettier supports Apex when the `prettier-plugin-apex` plugin is installed (§23).

The numeric budget *policies* (the one-half headroom rule, chunk sizes in
examples, the 70-line review threshold) are this guide's choices, not
platform mandates. Platform limit values are Salesforce's and drift
between releases; §5's rule — read the live budget from the `Limits`
class — outranks any table, including the one in this guide.
