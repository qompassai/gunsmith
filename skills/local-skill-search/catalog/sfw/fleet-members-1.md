# Fleet members & MCP tools — SFW scope skill catalog

Derived artefact of the fleet skill census — regenerate, never hand-edit.
Category intent: estate MCP servers & fleet tools by name (fathom, spina, bloch, bunker…): installs, cards, gates

## local-acp-diver
ACP in Diver — Agent Context Protocol structure. Use when resuming or extending a project that carries an agent/ context tree in diver,…
— member: diver · side: qompassai · keys: agent, context, protocol, prmichaelsen, distinct, resuming, extending

## local-agent-cards
Author, validate, and maintain A2A Agent Cards for the estate's MCP fleet: the current A2A v1.0.x standard (proto is normative), the…
— side: shared-mechanism · keys: fleet, a2a, card, servers, validation, server, spec-valid · also in: knowledge-meta

## local-bacchetta
Work on Bacchetta, Qompass AI's remote device provisioning MCP server (ai.qompass/bacchetta): device inventory and diagnostics across…
— member: bacchetta · side: qompassai · keys: device, mdm, provisioning, ai.qompass, ios, stage, gate

## local-bloch
Operate bloch, the estate's fleet memory CLI+MCP: codebase maps plus cross-repo memory (propose / promote / reclassify) under Bloch lane…
— member: bloch · side: qompassai · keys: memory, birth, promote, content, wall, lane, propose

## local-bunker
Work with bunker, the estate's Nix binary cache with post-quantum hybrid signing, from its landing state: the triple-sign law (Ed25519…
— member: bunker · side: qompassai · keys: signing, hybrid, key, opt, custody, ed, triple-sign

## local-diver-docs
Query versioned language-reference metadata instead of curling docs. Use before fetching any language documentation, stdlib reference, or…
— member: diver · side: qompassai · keys: fetching, version-accurate, language-reference, curling, versioned, costs, syntax

## local-diver-lsp-config
Regenerate Neovim LSP configs in qompassai/diver with code-action support. Use when adding code actions to a diver lsp/<server>_ls.lua…
— member: diver · side: qompassai · keys: regenerate, code-action, ls.lua, qompassai, configs, adding, neovim · also in: code-craft

## local-eigenstyle
Operate the eigenstyle MCP server — the Owner's measured writing fingerprint as a tool: check_draft (CLOSE / DRIFTING / OFF-VOICE /…
— member: eigenstyle · side: qompassai · keys: fingerprint, draft, sample, off-voice, recompute, get, ingest · also in: research-writing

## local-fathom
Drive fathom, the estate's reverse-engineering MCP server, from its /opt install: profile-based tool surfaces (core 15 tools by default;…
— member: fathom · side: qompassai · keys: scan, artifact, tools, gguf, model, needs, model-intake · also in: extraction-corpus

## local-fathom-dyn-census
Run fathom's dynamic census over a core file: the scripted plain-gdb lane (dyn_census.py driver + fathom-dyn.sh wrapper on primo) that…
— member: fathom · side: qompassai · keys: core, file, dynamic, elided, regions, census.py, fathom-dyn · also in: extraction-corpus

## local-fathom-game-extract
Call fathom's game-extract lane: the clean-room reverse-engineering MCP's census and extraction tools for shipped game trees — Unity…
— member: fathom · side: qompassai · keys: census, moc, moc3, tools, cubism, unity, config · also in: extraction-corpus

## local-flow-agent
Work on phlow, the Owner''s agent runtime (Rust workspace; legacy Python tree is history): bounded planner→coder→reviewer workflows with a…
— member: phlow · side: qompassai · keys: legacy, mcp, runtime, phlow, python, tree, tui

## local-game-lessons-harvest
Harvest a game in active production into the estate's existing MCPs: census the game's codified tools and lessons ledger, decompose each…
— side: shared-mechanism · keys: mcps, label, item, names, host, existing, production · also in: game-building

## local-gguf-radar
Run gguf-radar, the estate's GGUF intake scanner, from its /opt install: scan/compare-template/sanitize, the exit-code contract (0 pass, 2…
— member: gguf-radar · side: qompassai · keys: scan, intake, gguf-radar, scanner, sanitize, quarantine, delete

## local-lumen
Drive lumen, the estate's SFW game engine and torogao's SFW sibling, from its /opt install: the lumen MCP face, lumen-factory, the GeoFunc…
— member: lumen · side: qompassai · keys: geofunc, opt, lumen-factory, probe, sfw, lumen-policy, host-state

## local-lumen-sfw-pipes
Drive the Qompass lane's SFW content pipelines homed in lumen — genesis, canon census, content graphs, keeper chains, determinism+ship — on…
— member: lumen · side: qompassai · keys: content, freeze, qompass, checking, replay, stamping, generation-record

## local-lumen-sprite-to-3d
Drive lumen's parametric 2D-sprite-to-3D character factory, the production route: identity lock against the keeper-governed foundry spec,…
— member: lumen · side: qompassai · keys: panel, spec, character, foundry, springs, fac, factory · also in: character-animation

## local-lupin-phaedrus
Run the estate revenue pipeline pair: phaedrus (research feed — finding_list, finding_get, research_submit, watchlist_list,…
— member: lupin+phaedrus · side: qompassai · keys: opportunity, revenue, research, capability, summary, submit, list

## local-mcp-contract-testing
Validate an MCP server's tool surface as a contract: probe the live server, diff its tools/list against the declared surface (server.json,…
— side: shared-mechanism · keys: server, surface, census, declared-vs-detected, suspected, released, downstream · also in: publishing-release

## local-meister
Work on Meister, the Qompass lane's SFW game-maker MCP server (ai.qompass/meister): project spine above lumen — scaffold, canon, authored…
— member: meister · side: qompassai · keys: sfw, handoff, canon, ai.qompass, spine, lumen, project

## local-model-gate
Run the estate model gate (model_gate.py) from its /opt install: static analysis of non-GGUF model artefacts (safetensors, PyTorch…
— member: model-gate · side: qompassai · keys: gate.py, suspicious, quarantine, control, verdict, pickles, checkpoints

## local-moonwalk-debug
Debug any Lua work with Moonwalk (the Owner''s Lua DAP debugger) inside headless Neovim nightly running his latest diver config. Includes…
— member: moonwalk · side: qompassai · keys: lua, fault, self-improvement, nightly, reinstall, includes, rebuild

## local-nanolize-run
Run a nano-freeze/1 rewrite: a repository rewritten from scratch into a compact implementation whose selected behavior is proven against…
— side: shared-mechanism · keys: rewrite, behavior, knock-out, blind, census, freeze, author · also in: research-writing

## local-periscope
Work on Periscope, the MCP server that brokers to a real Neovim running the user's actual diver config (ai.qompass/periscope): MCP clients…
— side: shared-mechanism · keys: attach, managed, mode, ai.qompass, neovim, user, mcp · also in: character-animation

## local-phlow-patterns
Consult the estate's phlow pattern catalogue: a registry (cookbook-shaped YAML grammar, estate-authored) of phlow workflow, gate, and MCP…
— member: phlow · side: qompassai · keys: pattern, estate, instance, annex, workflow, tool, mcp

## local-pratique
Census-first skill for pratique, the estate MCP server with the thinnest record in the fleet: landed 2026-10-28 at qompassai/pratique main…
— side: shared-mechanism · keys: ffca6c9, ffca, census, primo, census-first, 2026-10-28, 607 · also in: character-animation

## local-repo-standard
Apply the estate repo standard (adopted 2026-12-08): tiered per-repo file requirements — AGENTS.md and the Bloch .agents/ memory tree (base),…
— side: shared-mechanism · keys: .ai, server.json, derivation, .well-known, clause, agent, conformance · also in: knowledge-meta

## local-rose
Operate rose, the estate's agent runtime server, from its /opt install: the serve/ask/route/chat subcommands, the deployed rose-serve…
— member: rose · side: qompassai · keys: opt, rose-serve, row, runtime, binary, deployment, ask

## local-rose-nvim
Work on the Owner''s rose.nvim plugin: local in-Neovim AI chat and bounded planner→coder→validation→reviewer workflows, Ollama backend,…
— member: rose · side: qompassai · keys: rose.nvim, flow, in-neovim, ollama, planner, coder, backend

## local-sam3rs
Operate the sam3rs seat at /opt/sam3rs: the estate's SAM 3 segmentation rung (Rust seat over the pinned model weights), its CLI…
— member: sam3rs · side: qompassai · keys: seat, device, selfcheck, segment-text, iou, self-check, segmentation · also in: character-animation

## local-seahawk
Operate seahawk, the estate's authenticated MCP broker: Unreal Engine 5.8's built-in MCP behind token auth and class curation…
— member: seahawk · side: qompassai · keys: token, execute, provider, default-deny, broker, packs, blender

## local-sf-mcp
Work on sf-mcp, the Neovim client module for Salesforce''s Hosted MCP servers: Lua client over Streamable HTTP, OAuth 2.0 + PKCE via an…
— member: sf-mcp · side: side-specific · keys: client, sf-mcp, salesforce, lua, not, http, pass-held
