---
name: local-moonwalk-debug
description: 'Debug any Lua work with Moonwalk (the Owner''s Lua DAP debugger) inside headless Neovim nightly running his latest diver config. Includes the self-improvement loop: fix Moonwalk itself when it is at fault, rebuild, reinstall, and re-run.'
content_label: sfw
---


# Moonwalk Debug

## Purpose

Moonwalk is the default debugger for **all** Lua work: diver modules, test
suites, debuggees, anything Lua. No ad-hoc print-debugging as a substitute —
use probe mode (below) instead, so even cheap debugging is captured and
verifiable. Debug sessions always run the Lua under test inside headless
Neovim nightly with the Owner's most up-to-date diver config, so `vim.*` is real
and the code under test is the code he will run.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-moonwalk-debug/SKILL.md (~1817 est. tokens)
- references/debug-session.md — 5015 bytes
- skill.yaml — 448 bytes
