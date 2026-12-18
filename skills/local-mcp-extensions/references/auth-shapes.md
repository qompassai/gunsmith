# Auth shapes (ext-auth — the extension reference set)

Source: the primary-source review of
`modelcontextprotocol/ext-auth` (and the correction concerning
`modelcontextprotocol/access`) recorded in the Apps skill's
`references/primary-sources.md` §§9–10. Licence of ext-auth as
found: MIT. Volume: four extension specs — a family-sized
reference set, homed here; the builds are separate commissioned
lanes.

## Framing facts (read first)

- **Core MCP authorization lives in the base spec, not in this
  repo.** ext-auth carries only the *extension* shapes layered
  on the core.
- **An Apps surface adds no auth surface.** The View lives in
  the host's sandbox under the host's session; a server that
  requires auth does so at the transport/session layer exactly
  as it does without any extension. (Same for Tasks and Skills:
  no domain in this family mints its own auth.)
- **`modelcontextprotocol/access` is NOT an auth source.** It
  is the MCP project's internal access administration (GitHub
  teams, Google Workspace, Discord roles, Cloudflare policies,
  applied with Pulumi). The B2 review corrected the lane brief
  that had grouped it with ext-auth; no future lane should
  repeat that mistake.

## The Stable shelf (both keyed to protocol 2026-07-28)

1. **Enterprise-Managed Authorization (EMA)** — authorization
   mediated by the enterprise identity provider, so an
   enterprise admin's IdP policy governs access to MCP servers
   employees use.
2. **OAuth Client Credentials** — the machine-to-machine shape:
   a client authenticates with its own credentials (the
   JWT-assertion shape — a signed JWT presented as the client
   assertion — is the form the estate notes for its
   server-to-server cases), no user in the loop.

## The Experimental shelf

3. **DPoP profile** — proof-of-possession token binding
   (sender-constrained tokens) as an MCP profile.
4. **Workload Identity Federation** — exchanging workload
   identity credentials (e.g. platform-issued tokens) for MCP
   access without stored secrets.

Experimental means tracked, not adopted: neither shape is
implemented by citing this reference.

## Adoption and graduation

The EMA lab and the OAuth Client Credentials builds are
separate commissioned lanes; when either builds, its discipline
graduates from this reference into that lane's record (and, on
the evidence, potentially its own skill — body §"graduation
rule"). Until then this reference is the family's pointer, and
no estate server claims EMA / OAuth-CC / DPoP / WIF support.

## Conformance

The conformance repo carries authorization-server scenario
trees for the core authorization flows; the extension shapes
here are `not_scored` under SEP-1730 and carry no dedicated
scored scenarios in the frozen requirement sets. Estate proof
that substitutes: **none exists yet, and none is claimed** —
the auth lanes' own protocol proofs, named in their records
when commissioned, are the substitute. This is stated plainly
because an unbuilt auth shape with an implied proof would be
worse than no reference at all.
