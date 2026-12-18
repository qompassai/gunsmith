---
name: local-tiger-style-zig
description: >
  Write or review Zig code in the Owner's Tiger Style: safety-first Zig standard with explicit contracts, error-union handling, bounded work, and disciplined allocator ownership. Use when writing, regenerating, refactoring, reviewing, or debugging Zig - especially systems code, cross-platform libraries, and comptime-heavy designs. Toolchain pairing: zls for LSP (diagnostics, completions, code actions), zig fmt for formatting, lldb-dap for DAP debugging. Covers contract-first design, explicit allocators, exhaustive error sets, bounded buffers, and half-adversarial test splits. Trigger keywords: allocators, error unions, comptime, undefined behavior, packed structs. See references/TIGER_STYLE_ZIG.md for the full guide.
license: Apache-2.0
compatibility: >
  Requires the Zig toolchain with zls for LSP, zig fmt for formatting, and lldb-dap for DAP debugging. Guide baseline is Zig 0.17.1 — primo's actual toolchain, probed 2026-12-01 (`zig version` = 0.17.1; A-TS3 drift D5 — the guide itself was authored and verified against the 0.17.0 release, and historical 'verified on 0.17.0' statements in it and below stand as records of that pass, not as the current primo pin); older pins (0.13–0.16) are served by per-version delta files under references/deltas/ (see the Version resolution protocol below, and the full guide §2 for the delta index and the ZLS pairing note). Built for Neovim with the Owner's diver config (lsp/z_ls, formatters/zig_fmt, lua/dap/zig); usable by any coding agent that can read the guide and invoke the toolchain.
content_label: sfw
metadata:
    language: zig
    lsp: zls
    formatter: zig fmt
    dap: lldb-dap
    scip_indexer: not-configured
allowed-tools: Read Edit Bash
---


# Tiger Style Zig

## Purpose

Apply the Owner's Tiger Style standard to Zig code. Priority order, always:
**Safety > Performance > Developer Experience.** The full guide lives in
[references/TIGER_STYLE_ZIG.md](references/TIGER_STYLE_ZIG.md); this file is
the operational core. When the two disagree, the full guide wins.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-zig/SKILL.md (~2661 est. tokens)
- references/TIGER_STYLE_ZIG.md — 42102 bytes
- references/deltas/0.13.md — 2787 bytes
- references/deltas/0.14.md — 2892 bytes
- references/deltas/0.15.md — 3421 bytes
- references/deltas/0.16.md — 2010 bytes
- skill.yaml — 938 bytes
