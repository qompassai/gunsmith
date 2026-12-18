---
name: local-tiger-style-astro
description: >
  Write or review Astro code in the Owner's Tiger Style: safety-first Astro
  standard with explicit contracts, bounded build work, and disciplined
  ownership. Use when writing, regenerating, refactoring, reviewing, or
  debugging Astro - especially content sites, docs, and hybrid apps where
  pages must ship zero JavaScript by default and every byte of client code is
  a deliberate island. Toolchain pairing: the Astro language server for LSP,
  prettierd/prettier for formatting with the project's prettier-plugin-astro
  (Prettier cannot parse .astro without it), and astro check as the
  type/diagnostics gate; no DAP is catalogued for Astro in Diver. Covers
  frontmatter contract discipline, content-collection schema validation,
  island and hydration budgets, request-state isolation in server endpoints,
  set:html injection discipline, and half-adversarial test splits. Trigger
  keywords: Astro, islands, content collections, frontmatter, getStaticPaths,
  astro check, prettier-plugin-astro, set:html.
license: Apache-2.0
compatibility: >
  Requires Astro 7 (reference: 7.4.0) on Node.js 22 LTS with the Astro language server for LSP support; astro check additionally requires the @astrojs/check and typescript project dependencies. Built for Neovim with the Owner's diver config (lsp/astro_ls.lua, astro mapped to prettierd/prettier in the formatter map); usable by any coding agent that can read the guide and invoke the toolchain.
metadata:
    language: astro
    lsp: astro
    formatter: prettier
    dap: not-configured
    scip_indexer: not-configured
    content_label: sfw
allowed-tools: Read Edit Bash
---

# Tiger Style Astro

## Purpose

Apply the Owner's Tiger Style standard to Astro. Priority order, always:
**Safety > Performance > Developer Experience.** The full guide lives in
[references/TIGER_STYLE_ASTRO.md](references/TIGER_STYLE_ASTRO.md);
this file is the operational core. When the two disagree, the full
guide wins.

## Workflow

1. Declare the target up front: Astro major (reference: 7.4), the
   output mode (static by default; server/hybrid only with an
   adapter and a named reason), and the Node version (22 LTS).
   Rendering mode is an architecture decision, not a config toggle.
2. Lay the project out canonically: `src/pages` routes,
   `src/content` collections with schemas, `src/components`,
   `src/layouts`. A component file's layout — frontmatter, template,
   scoped `<style>`, `<script>` last — is its table of contents.
3. Validate at the boundaries: content frontmatter against its
   collection schema, endpoint input against explicit checks, props
   against their `Props` interface and a runtime bound. Build-time
   validation is the cheapest kind there is; use all of it.
4. Bound everything with named constants: collection sizes rendered,
   paths generated, image variants, island count per page.
5. Review against the checklist below before calling the code done.

## Operating Rules

- **Contracts first.** Every component declares its `Props`; every
  endpoint declares its inputs, outputs, and status codes; every
  collection declares its schema. Failure behaviour is part of each:
  a failed build is a published verdict, a 500 is a different one.
- **Errors:** build-time failures fail the build loudly (a thrown
  error in frontmatter stops `astro build` — that is the desired
  blast radius for bad content). Endpoints return explicit status
  codes with machine-readable bodies; never a 200 carrying an error
  string.
- **Bound everything.** `getStaticPaths` returns a bounded list;
  list pages paginate or cap with the cap named; content queries
  sort before they slice. An unbounded route generator is a build
  time and memory incident scheduled in advance.
- **Control flow:** frontmatter is ordinary TypeScript — early
  returns and small helpers over nested ternaries in templates.
  Templates render; they do not compute. Logic that needs a loop
  belongs above the `---` fence, named and testable.
- **Absence discipline:** a missing content field is a schema
  violation at build time, not a runtime `undefined` hunt. Optional
  props are optional in the interface (`prop?: type`) with the
  rendering for their absence written, not implied.
- **Names:** `PascalCase` component files, `kebab-case` routes
  (routes are URLs — lowercase, stable, no renames without
  redirects), units in names (`limit_count`, `width_px`).
- **Typing:** `interface Props` on every component; `astro check`
  green is a gate, which makes `@astrojs/check` + `typescript`
  required project dependencies, not garnish. Types are build-time
  checks only — runtime bounds still apply to data.
- **Formatting:** Prettier with `prettier-plugin-astro` (Diver maps
  astro to prettierd, then prettier). Without the plugin, Prettier
  cannot parse `.astro` at all; the plugin is a project dependency
  and its version is pinned in the lockfile.
- **Functions:** frontmatter helpers stay near or below 70 lines;
  a component whose frontmatter outgrows its template is a module
  asking to be extracted into `src/lib` and imported.
- **Resources:** images go through `astro:assets` (`<Image />`) so
  dimensions are intrinsic and variants are bounded; remote images
  are allowlisted in config, never data-driven. Fonts and scripts
  from third parties are dependencies with names and reasons.
- **Security:** template expressions are escaped by the compiler;
  `set:html` is the raw-injection door — it never receives content
  that was not sanitised by a named sanitizer, and its use is
  commented as a trust decision. Endpoint and action input is
  untrusted; Astro's origin checking for form-like requests is a
  seatbelt, not validation.
- **Processes:** the build is a batch job with resource bounds
  (page count, image count) stated in config review. Server output
  is a long-lived process: **module-level mutable state is shared
  across requests** — request state lives in the handler, in
  `Astro.locals`, or in a store designed for it, never in a
  top-level `let`.
- **Determinism:** builds are byte-reproducible from the lockfile:
  sort collections explicitly (never rely on filesystem/glob order),
  take displayed dates from content, not from the build clock, and
  compare by codepoint where ordering is a contract.
- **Comments explain why**, not what. A component's leading comment
  (or its layout's docs) carries the public contract: props, bounds,
  rendering mode assumptions.

## Output Contract

Astro you produce for the Owner must: build under `astro build` with the
declared output mode, pass `astro check`, declare and bound its
props/collections/routes, escape by default with every `set:html`
justified, state kept out of module scope, sort before slicing,
and zero client JavaScript except in named, budgeted islands.

## Review Checklist

- [ ] `Props` declared; runtime bounds enforced on data-shaped
      props and collections.
- [ ] Collection schemas reject unknown/missing fields at build.
- [ ] `getStaticPaths` bounded and explicitly sorted.
- [ ] Every `set:html` input sanitised by a named step.
- [ ] No module-level mutable state in server code paths.
- [ ] Islands enumerated; each `client:*` directive has a reason.
- [ ] `astro check` and `astro build` green; Prettier (with the
      astro plugin) clean.
- [ ] Displayed dates/ordering derive from content, not build time.
