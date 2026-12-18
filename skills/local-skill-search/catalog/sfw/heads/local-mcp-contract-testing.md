---
name: local-mcp-contract-testing
description: "Validate an MCP server's tool surface as a contract: probe the live server, diff its tools/list against the declared surface (server.json, registry record, census entry), check declared-vs-detected access, and grade the release on a stated basis. Use when a server is built, released, published, or suspected of drift; when the conformance census is updated; or when a downstream failure smells like a schema problem. Do NOT use for general code review or for probing third-party servers we do not operate."
content_label: sfw
---


# MCP Contract Testing

**Gated and installed 2026-10-21** (Pax personal gate; drafted
under the mcprush skills adoption, Owner-approved 2026-10-21).

## Purpose

An MCP server's tool surface is a contract between the server and every
caller. This skill runs the estate's contract test: the declared surface
and the live surface must agree, schemas must be complete and valid,
declared access must match detected access, and every grade carries the
basis it was earned on. Built from the estate's Inspector practice
(MCP Inspector sweep 2026-10-20; census
`~/workspace/mcp-conformance-20261019/SERVERS.md`).


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-mcp-contract-testing/SKILL.md (~1360 est. tokens)
