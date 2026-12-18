# Code craft & language style — SFW scope skill catalog

Derived artefact of the fleet skill census — regenerate, never hand-edit.
Category intent: writing/reviewing code in a named language or stack: tiger-style, API design, clippy, LSP, Salesforce/Firebase

## firebase-ai-logic-basics
Integrates Firebase AI Logic (formerly Vertex AI for Firebase) into mobile and web apps (Android, iOS, Web, and Flutter) to call Gemini…
— side: shared-mechanism · keys: gemini, web, models, app, formerly, on-device, vertex

## firebase-basics
Provides foundational Firebase CLI setup, CLI installation, version checks (`firebase-tools@latest --version`), CLI login (including…
— side: shared-mechanism · keys: cli, app, login, hosting, creation, project, config

## firebase-firestore
Sets up, manages, queries, and configures Cloud Firestore databases (Standard/Enterprise edition), including data modeling, security rules,…
— side: shared-mechanism · keys: databases, sdk, subagent, indexes, data, queries, security · also in: research-writing

## firebase-security-rules-auditor
Audits Firebase (Firestore, Cloud Storage) security rules for vulnerabilities, privilege escalation, role bypasses, create vs update…
— side: shared-mechanism · keys: vulnerabilities, exhaustion, privilege, inconsistencies, hasonly, audits, escalation

## firestore-rules-creation
Designs, authors, refactors, and hardens production-grade Cloud Firestore Security Rules (firestore.rules). IMPORTANT: If subagent…
— side: shared-mechanism · keys: firestore-rules-author, subagent, delegation, firestore.rules, production-grade, ide, refactors

## local-agentscript-dev
Author and test Salesforce Agentforce agents written in AgentScript (.agent files) from the terminal and the Owner's Neovim: structure an…
— side: shared-mechanism · keys: agentforce, agent, .agent, preview, deploy, actions, agentblazer

## local-create-formal-verification-skill
Generate a project-local skill that formally verifies the code where a bug costs the most and tests reach the least, in any language, with…
— side: shared-mechanism · keys: formally, reach, code, tests, retry, model-check, bug

## local-diver-lsp-config
Regenerate Neovim LSP configs in qompassai/diver with code-action support. Use when adding code actions to a diver lsp/<server>_ls.lua…
— member: diver · side: qompassai · keys: regenerate, code-action, ls.lua, qompassai, configs, adding, neovim · also in: fleet-members

## local-improve-ui-motion
Read-only audit of UI motion on Slint surfaces (torogao apps, MoonDeep mobile, rig editor, workbench) that emits brief-grade execution…
— side: shared-mechanism · keys: audit, should, animate, slint, measure, frame, app · also in: character-animation

## local-receiving-code-review
Receive code review feedback — a Pax gate verdict on lane work, reviewer comments on a pull request (upstream projects, NUR,…
— side: shared-mechanism · keys: comments, feedback, what, finding, reviewer, was, verdict · also in: publishing-release

## local-review-ui-motion
Block/Approve gate for application-UI motion in Slint: review .slint diffs (menus, panels, sheets, toasts, drawers, in torogao apps,…
— side: shared-mechanism · keys: slint, duration, animate, sheets, animation, gate, against · also in: game-building

## local-sf-code-analyzer
Scan and fix Salesforce code with Salesforce Code Analyzer (v5) and the lightning-flow-scanner through the `sf` CLI: run scans over Apex,…
— side: shared-mechanism · keys: scan, violations, fix, apex, salesforce, loop, which

## local-sf-org-workflows
Run Salesforce hands-on work from the terminal with the `sf` CLI against the Owner's orgs — inventory and target the right org,…
— side: shared-mechanism · keys: hands-on, trailhead, module, challenge, playground, apex, deploy

## local-strict-clippy-burndown
Drive a Rust workspace to strict clippy green (`-D warnings`, all targets, all features) incrementally and reviewably — one full-workspace…
— side: shared-mechanism · keys: workspace, lint, rust, has, debt, begin, per-lint

## local-tiger-style-apex
Write or review Salesforce Apex code in the Owner's Tiger Style: safety-first Apex standard with explicit contracts, assertions, bounded…
— side: shared-mechanism · keys: salesforce, handler, sharing, analysis, bulkification, triggers, fls

## local-tiger-style-astro
Write or review Astro code in the Owner's Tiger Style: safety-first Astro standard with explicit contracts, bounded build work, and…
— side: shared-mechanism · keys: prettier-plugin-astro, frontmatter, prettier, content, set, check, server

## local-tiger-style-awk
Write or review AWK code in the Owner's Tiger Style: safety-first AWK standard with explicit contracts, bounded record processing, and…
— side: shared-mechanism · keys: gawk, pattern-action, getline, catalogued, diver, record, generators

## local-tiger-style-bash
Write or review Bash scripts in the Owner's Tiger Style: safety-first shell standard with explicit contracts, strict mode, bounded work,…
— side: shared-mechanism · keys: bats, shellcheck, bashdb, shfmt, scripts, quoting, shell

## local-tiger-style-c
Write or review C code in the Owner's Tiger Style: safety-first C standard with explicit contracts, assertions, bounded work, and…
— side: shared-mechanism · keys: static, code, checks, hidden, use-after-free, c.md, error-code

## local-tiger-style-cmake
Write or review CMake build definitions in the Owner's Tiger Style: safety-first CMake standard with explicit contracts, assertions,…
— side: shared-mechanism · keys: definitions, dependency, file, 3.27+, cmakepresets, neocmakelsp, cmake-format

## local-tiger-style-cpp
Write or review C++ code in the Owner's Tiger Style: safety-first C++ standard with explicit contracts, assertions, bounded work, and…
— side: shared-mechanism · keys: expected, std, raii, 23, static, checks, cpp.md

## local-tiger-style-csharp
Write or review C# code in the Owner's Tiger Style: safety-first C# standard with explicit contracts, assertions, bounded work, and…
— side: shared-mechanism · keys: async, code, microsoft.codeanalysis.languageserver, linq, idisposable, csharpier, .net · also in: game-building

## local-tiger-style-css
Write or review CSS in the Owner's Tiger Style: safety-first CSS standard with explicit contracts, bounded work, and disciplined ownership.…
— side: shared-mechanism · keys: layer, cascade, specificity, stylelint, reduced, properties, queries · also in: fleet-members

## local-tiger-style-dockerfile
Write or review Dockerfiles in the Owner's Tiger Style: safety-first container build standard with digest-pinned inputs, multi-stage…
— side: shared-mechanism · keys: buildkit, hadolint, multi-stage, dockerfiles, non-root, buildx, image

## local-tiger-style-ffmpeg
Drive ffmpeg/ffprobe media pipelines in the Owner's Tiger Style: safety-first standard where every conversion is a deterministic converter…
— side: shared-mechanism · keys: ffprobe, converter, blackdetect, gif, contact, assembly, frame · also in: media-production

## local-tiger-style-fish
Write or review fish shell code in the Owner's Tiger Style: safety-first fish standard with explicit contracts, bounded work, and…
— side: shared-mechanism · keys: indent, universal, shell, substitution, builtin, --no-execute, expansion

## local-tiger-style-gdscript
Write or review GDScript code in the Owner's Tiger Style: safety-first GDScript standard with explicit contracts, bounded work, and…
— side: shared-mechanism · keys: godot, port, gdformat, editor, built-in, default, server · also in: game-building

## local-tiger-style-go
Write or review Go code in the Owner's Tiger Style: safety-first Go standard with explicit contracts, assertions, bounded work, and…
— side: shared-mechanism · keys: wrapping, dlv, goroutines, goroutine, gofmt, go.md, goimports

## local-tiger-style-graphql
Write or review GraphQL schemas and operations in the Owner's Tiger Style: safety-first standard treating the schema as the contract…
— side: shared-mechanism · keys: schema, persisted, introspection, nullability, operations, sdl, pagination

## local-tiger-style-groovy
Write or review Groovy code in the Owner's Tiger Style: safety-first Groovy standard with explicit contracts, assertions, bounded work, and…
— side: shared-mechanism · keys: compilestatic, def, gstring, gradle, catalogued, groovy.md, jar

## local-tiger-style-hcl
Write or review HCL configuration in the Owner's Tiger Style: safety-first HCL2 standard with explicit contracts, validation blocks,…
— side: shared-mechanism · keys: terraform, tofu, opentofu, sensitive, validation, configuration, fmt

## local-tiger-style-hlsl
Write or review HLSL and ShaderLab for Unity URP in the Owner's Tiger Style: safety-first shader authoring with the Properties block as the…
— side: shared-mechanism · keys: shader, urp, toon, unity, srp, batcher, shaderlab · also in: research-writing
