# MCPB packaging (MCP Bundles)

Source: the primary-source review of
`modelcontextprotocol/mcpb` recorded in the Apps skill's
`references/primary-sources.md` §4. Licence: the transition
licence (new code/specification Apache-2.0, documentation
CC-BY-4.0, pre-transition contributions without relicensing
consent remain MIT). Volume: `MANIFEST.md` ~500 lines + `CLI.md`
+ examples — a packaging reference, homed here (and cited by the
registry install story), not a standalone authoring skill.

## The shape

- A bundle is a `.mcpb` file: a zip carrying a `manifest.json`.
  The spec of record is the repo's `MANIFEST.md`; the CLI is
  `mcpb init` / `mcpb pack`.
- **Estate servers use `server.type: "binary"`** with the
  compiled executable under `server/`. The node / python / uv
  bundle shapes upstream demonstrates are not estate shapes —
  estate servers are compiled Rust binaries, and a bundle that
  ships an interpreter payload for a Rust server is the wrong
  artefact.

## The runtime-served rule

A surface the server serves at runtime is **never a bundle
asset**. The Apps case is the worked example: the `ui://` page
is rendered at read time by the server inside the bundle; the
bundle carries the binary, not the page. The same rule covers
any future Tasks/Skills surface: packaging transports the
server; the server produces its surfaces live. A bundle whose
contents duplicate a runtime-served surface will drift from it,
and drift between the shipped copy and the live surface is a
defect, not a convenience.

## Conformance

MCPB carries no scored or dedicated conformance scenarios
(SEP-1730: extensions are `not_scored`; packaging has no
scenario tree). The estate proof that substitutes, when a
bundle is first produced: a pack-and-load check — `mcpb pack`
succeeds, the archive unpacks to exactly the manifest-declared
shape, the declared binary runs from the unpacked tree, and
(for an Apps-carrying server) its protocol proof passes against
the bundled binary, not only the dev-tree one.
