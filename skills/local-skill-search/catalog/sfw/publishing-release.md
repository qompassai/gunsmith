# Publishing & release — SFW scope skill catalog

Derived artefact of the fleet skill census — regenerate, never hand-edit.
Category intent: shipping: F-Droid, Google Play, crates.io, LuaRocks, MCP registry, publish gates

## local-crates-publish
Publish an estate Rust crate to crates.io the way that actually shipped: cargo publish on primo, with the account token read only inside…
— side: shared-mechanism · keys: crates.io, cargo, token, crate, ntranch-token, dry-run, account

## local-fdroid-publish
Take an Android app from source repo to a merged F-Droid submission: eligibility, fastlane metadata, fdroiddata recipe, deterministic…
— side: shared-mechanism · keys: f-droid, fdroiddata, app, metadata, gitlab, merged, fastlane

## local-light-show-publish
Publish the Owner's Light Show game (ai.qompass.lightshow) to Google Play, F-Droid, and Windows: the release build, artifact-level…
— side: shared-mechanism · keys: release, f-droid, game, ai.qompass.lightshow, artifact-level, three, google

## local-mcp-contract-testing
Validate an MCP server's tool surface as a contract: probe the live server, diff its tools/list against the declared surface (server.json,…
— side: shared-mechanism · keys: server, surface, census, declared-vs-detected, suspected, released, downstream · also in: fleet-members

## local-ontrack-publish
Publish the Owner's ONTrack app (ai.qompass.ontrack) to Google Play and F-Droid: build/sign flow, its networked-app Data Safety posture,…
— side: shared-mechanism · keys: f-droid, release, generic, networked-app, light-show-publish, ai.qompass.ontrack, mechanics

## local-p3-production
Run an estate production unit — a goal, tracked item, lane, or adoption — with the micro.P3.express discipline adapted to estate machinery:…
— side: shared-mechanism · keys: unit, machinery, what, closing, goal, item, cycle

## local-receiving-code-review
Receive code review feedback — a Pax gate verdict on lane work, reviewer comments on a pull request (upstream projects, NUR,…
— side: shared-mechanism · keys: comments, feedback, what, finding, reviewer, was, verdict · also in: code-craft

## local-spring-gesture-physics
Spring and gesture physics for Slint UI surfaces: which primitive to use for drags, sheets, swipes, and dismissals — damping-ratio/response…
— side: shared-mechanism · keys: drags, slint, rubber-banding, flings, trails, jumps, swipes · also in: character-animation

## local-strobe-asset-intake
Screen third-party models, rigs, and packs for the publishable Strobe game (Track B): inventory a drop in the Strobe trials inbox on primo,…
— side: shared-mechanism · keys: publishable-clean, inbox, trials, third-party, screening, license, dumps · also in: extraction-corpus

## local-studio-gate-check
Run one named gate from the studio gate registry against an artifact, story, or phase transition. Always runs the deterministic layer first…
— side: shared-mechanism · keys: phase, registry, transition, story, layer, integrity, seated

## local-tiger-style-lua
Write or review Lua code in the Owner's Tiger Style: safety-first Lua standard with explicit contracts, assertions, bounded work, and…
— side: shared-mechanism · keys: lua.md, neovim, config, assertions, disciplined, especially, references

## local-tiger-style-mojo
Write or review Mojo code in the Owner's Tiger Style: safety-first Mojo standard with explicit contracts, assertions, bounded work, and…
— side: shared-mechanism · keys: python-interop, accelerator, mojo.md, numerical, kernels, code, gpu

## local-tiger-style-powershell
Write or review PowerShell in the Owner's Tiger Style: safety-first PowerShell standard with explicit contracts, assertions, bounded work,…
— side: shared-mechanism · keys: psscriptanalyzer, unwrapping, windows, services, pipeline, editor, discipline

## local-tiger-style-rust
Write or review Rust code in the Owner's Tiger Style: safety-first Rust standard with explicit contracts, assertions, bounded work, and…
— side: shared-mechanism · keys: rust.md, runtime, phlow, neovim, services, tools, cli

## local_mcp_publish_verify
Verify that every published surface of an estate MCP agrees on name and version before a release is called landed, covering crates, the MCP…
— side: shared-mechanism · keys: called, agrees, covering, crates, cards, published, landed · also in: fleet-members

## luarocks
Upload and manage LuaRocks packages on luarocks.org using the Owner's stored API key via the custom.luarocks connector: pack, upload…
— side: shared-mechanism · keys: upload, rocks, moonrocks, manage, luarocks.org, custom.luarocks, stored
