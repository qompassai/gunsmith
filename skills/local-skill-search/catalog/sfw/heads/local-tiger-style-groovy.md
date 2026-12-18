---
name: local-tiger-style-groovy
description: >
  Write or review Groovy code in the Owner's Tiger Style: safety-first Groovy standard with explicit contracts, assertions, bounded work, and disciplined ownership. Use when writing, regenerating, refactoring, reviewing, or debugging Groovy - especially Gradle build logic, Jenkins shared libraries, and JVM services or scripts. Toolchain pairing: groovy language server (groovy-language-server, run as a Java jar) for LSP, no formatter catalogued in Diver for Groovy (npm-groovy-lint is catalogued as the linter, with an opt-in fix pass), no DAP adapter catalogued. Covers contract-first design with @CompileStatic as the default posture, def discipline, GString and truthiness traps, metaprogramming bans on production paths, GroovyShell evaluation security, bounded I/O and retries, and half-adversarial test splits. Trigger keywords: CompileStatic, def, GString, closure, Spock, Gradle, Jenkinsfile, metaclass, safe navigation, Elvis. See references/TIGER_STYLE_GROOVY.md for the full guide.
license: Apache-2.0
compatibility: >
  Requires a JDK and Groovy (guide target: Apache Groovy 6.0, 5.0 supported) with the groovy language server jar for LSP support. Built for Neovim with the Owner's diver config (lsp/groovy_ls.lua; linters/npm_groovy_lint.lua); usable by any coding agent that can read the guide and invoke the toolchain.
content_label: sfw
metadata:
    language: groovy
    lsp: groovy
    formatter: not-configured
    dap: not-configured
    scip_indexer: not-configured
allowed-tools: Read Edit Bash
---


# Tiger Style Groovy

## Purpose

Apply the Owner's Tiger Style standard to Groovy code. Priority order,
always: **Safety > Performance > Developer Experience.** The full guide
lives in [references/TIGER_STYLE_GROOVY.md](references/TIGER_STYLE_GROOVY.md);
this file is the operational core. When the two disagree, the full guide
wins. Groovy's danger is its kindness: dynamic dispatch, truthiness
coercion, and GString interpolation all hide behaviour. This standard
makes the hidden explicit.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-groovy/SKILL.md (~1752 est. tokens)
- references/TIGER_STYLE_GROOVY.md — 51208 bytes
- skill.yaml — 1213 bytes
