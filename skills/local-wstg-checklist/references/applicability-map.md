# Estate applicability map (estate-authored)

For every WSTG category: whether and how it applies to the surfaces
the estate actually ships, what already covers it, and -- where a
category or item does not apply -- the reason, stated so a later lane
can re-check the reason instead of trusting the ruling. A category
marked N/A without a checkable reason is a defect in this map.

## The surfaces (named once, referenced by number)

- **S1 -- phlow's faces.** phlow-mcp's seven `flow_*` tools
  (`flow_run`, `flow_check`, `flow_status`, and the attention board:
  `flow_attention_publish`, `flow_attention_focus`,
  `flow_attention_alignment`, `flow_attention_decide`) and phlow's
  A2A HTTP face. Authorization of record: phlowgard `decide()` at
  dispatch, with the SemFW passport layer (narrowing-only) being
  wired into the same mediation (hand-offs H1--H6). (Naming:
  phlowgard is the component's name under the Owner's 2026-12-06
  ruling; records predating the ruling, the SemFW record among
  them, call it phlowgard -- same component.)
- **S2 -- rose's faces.** The gRPC-primary `rose.core.v1` service and
  its WebTransport adapter (explicitly experimental). No HTTP web
  application, no GraphQL, no browser client.
- **S3 -- the MCP server fleet.** The rmcp, modern-era-only servers
  in the conformance census (`~/workspace/mcp-conformance-20261019/
  SERVERS.md`): meister, ardor, lumen, buccaneer, fathom, lupin,
  phaedrus, periscope, torogao, and the rest of the census. Mostly
  stdio/local transports; network exposure varies per server.
- **S4 -- hackerone-mcp (in buccaneer).** Read-only by construction:
  disclosed-report search, public program/scope reads, the Owner's
  own programs/reports when keyed. It is a data arm over HackerOne's
  API, not a target the estate operates against third parties. WSTG
  applies to it in two narrow ways only: as an S3 member (its own
  tool surface can be tested like any fleet server's) and as the
  reporting workflow's taxonomy consumer (see SKILL.md).
- **S5 -- estate web pages.** The estate ships no first-party browser
  web application. Public pages live on third-party hosts (itch.io,
  Devpost, GitHub, the MCP Registry) whose platforms are the host's
  to test, not ours. Slint is the game face -- native, not browser.

## Category rulings

### WSTG-INFO -- Information Gathering
**Applies, translated, to S1/S2/S3.** The RPC form of recon is
surface enumeration: `tools/list` and resource lists on MCP faces,
service/method enumeration (including reflection) on the gRPC face,
the agent card and well-known endpoints on the A2A face. The estate
question is whether the enumerated surface exceeds the declared one.
*Already covered:* the declared-vs-live half by MCP contract testing
(S3, and S1 as a fleet member); host/service fingerprinting by the
OpenVAS seat trial. *N/A items:* search-engine reconnaissance and
webserver metafile review -- no estate face is a web site indexed by
search engines or serving webroot metafiles (S5); the enumeration
delta in rpc-deltas.md replaces them for RPC faces.

### WSTG-CONF -- Configuration and Deployment Management
**Partially applies.** Applies to S1/S2/S3 for platform and service
configuration: transport security settings, management/diagnostic
endpoints left enabled, overly permissive defaults, debug surfaces.
*N/A items, with reasons:* the browser-header items (HSTS, CSP,
browser security controls) apply only where a surface serves browser
content -- none of S1--S4 does; the A2A HTTP face is a JSON API face,
not browser content, and inherits the APIT deltas instead.
Subdomain takeover and cloud storage: the estate's public names are
platform-hosted (S5) or Tailscale-private; no estate-operated public
DNS zone or cloud bucket backs an RPC face. *Already covered:* host
and TLS configuration by OpenVAS; credential-file hygiene by the
secrets pass.

### WSTG-IDNT -- Identity Management
**Mostly N/A, one item translated.** Estate RPC faces have no user
registration, provisioning, or username policy: callers are the
operator, agent clients holding issued credentials, and (under
SemFW) per-task passports. IDNT-02/03/05 therefore have no estate
object to test -- that is the reason, and it expires the day any face
gains self-service account creation. *Translated:* IDNT-01 (role
definitions) maps to the role/label model the authorization layer
enforces -- planner/coder/reviewer roles in phlow, passport label
bundles under SemFW -- and is tested through the ATHZ/APIT deltas,
not as a standalone web test. Account enumeration (IDNT-04)
translates to: does an error distinguish "no such task/object" from
"exists but not yours" -- carried in the BOLA delta (APIT-02).

### WSTG-ATHN -- Authentication
**Applies, translated, to S1/S2/S3.** The estate's authentication
objects are API credentials, pass-store-held tokens, and SemFW
passports -- not passwords in a login form. Default credentials,
credential transport, lockout/ throttling of failed attempts, and
bypass of the authentication schema all have direct RPC analogues
and are carried in the APIT-05 delta. *N/A items, with reasons:*
remember-password, browser-cache, and security-question items
presuppose a browser login flow -- none exists on S1--S4. The draft's
new federation items (ATHN-11 SAML, ATHN-12 passkeys/WebAuthn,
ATHN-13 OIDC) are N/A today: no estate face is a SAML service
provider, WebAuthn relying party, or OIDC relying party; estate
sign-in is credential- and pass-based. If a face ever federates,
these three rulings expire first.

### WSTG-ATHZ -- Authorization
**Applies directly; a named gap.** This is the category the estate
had no testing practice for: object-level and function-level
authorization on tool calls (BOLA/BFLA in API terms). Full deltas in
rpc-deltas.md (ATHZ-01..04, cross-referenced from APIT-02/04).
*N/A item:* ATHZ-05 (OAuth weaknesses) -- no estate face is an OAuth
authorization server or resource server; token checks on estate
faces are the APIT-05 delta's subject. *Neighbour, not coverage:*
MCP contract testing's declared-vs-detected access check is the
schema-level cousin -- it catches a tool that writes while declaring
read-only, but never sends a cross-principal object reference, so it
does not discharge ATHZ.

### WSTG-SESS -- Session Management
**Applies, translated, to S1 and S2.** The estate's session objects
are MCP transport sessions and SemFW passports: issuance shape,
binding to holder and task, expiry, replay resistance, and
termination are the testable properties, and several are already
exercised at unit level by the SemFW prototype battery (holder
mismatch, task mismatch, replayed envelope, expired passport) --
the delta's job is to re-ask them against the live faces once H1
lands. SESS-10 (JWT) applies to the passport layer in its JWS form.
*N/A items, with reasons:* cookie attributes, session fixation in
the browser sense, and CSRF presuppose browser-carried sessions;
estate faces carry credentials in headers/envelopes, not cookies.
The CSRF-shaped residue -- a legitimate session spent on unintended
actions -- is real, and it is the BUSL/APIT confused-deputy problem,
tested there, not here.

### WSTG-INJT -- Injection (v4.2: WSTG-INPV)
**Applies, translated; the largest single gap.** Estate tools take
structured arguments, and the injection question is whether argument
values can escape their data role inside the tool: into a shell
command (the agent guardrails are the standing defence for the
shell the *agent* runs; a tool that itself shells out is a
different surface), a filesystem path, a query, a template, or a
downstream parser. The payload classes translate per argument type;
the procedure is the INJT delta in rpc-deltas.md. *Item notes:* the
XSS items (INJT-01/02) apply only where tool output is rendered in a
browser or webview -- today that is no S1/S2 face; they stay in the
checklist for any future rendered surface (e.g. a web dashboard over
phlow) and are N/A until one ships. SSRF (INJT-18) applies wherever
a tool fetches a caller-supplied URL. Deserialization and parser
differentials (INJT-22/25) apply to every face that parses caller
bytes -- which is all of them.

### WSTG-ERRH -- Error Handling
**Applies to S1/S2/S3.** The RPC form: error responses (MCP error
objects, gRPC status details, A2A error payloads) that leak stack
traces, filesystem paths, internal addresses, or schema internals;
and error-shape differences that oracle-guess object existence
(shared with the BOLA delta). One test in the category; cheap to
run against every face; no estate check covers it today.

### WSTG-CRYP -- Weak Cryptography
**Partially applies; partially already covered.** Transport-layer
weakness on network-exposed faces is covered by the OpenVAS trial's
TLS posture checks -- the map records CRYP-01/03 as covered-by for
host-reachable endpoints, and not covered for any face OpenVAS
cannot reach (stdio transports have no TLS to test; that is a
reason, not an omission). CRYP-04 (weak primitives) applies to the
estate's own cryptographic choices in the authorization layer --
the SemFW prototype's ES256 issuance is the current instance --
and is tested by design review against the implementation, not by
black-box probing. Padding-oracle (CRYP-02) applies only where a
face decrypts caller-supplied ciphertext; name one before running
it, else record N/A with that reason.

### WSTG-BUSL -- Business Logic
**Applies, translated, with the highest conceptual transfer of any
category.** A tool call is a business-logic operation: forging a
request, skipping a workflow step, exceeding a per-function use
limit, or spending an approval on a different action than the one
approved are precisely the abuses phlowgard's `decide()` and the
SemFW passport layer exist to narrow. BUSL findings against S1 are
therefore adversarial evidence for the SemFW hand-offs (see the
cross-references in rpc-deltas.md). *N/A items:* payment
functionality and denial-of-inventory (BUSL-10/11) -- no estate face
moves money or inventory. Upload items (BUSL-08/09) apply only to
tools that accept file content; several fleet tools do, so those
two are in scope for S3 per-tool, not category-wide.

### WSTG-CLNT -- Client-side
**N/A for S1--S4, with one watch item.** The estate's faces are not
browser clients: no DOM, no browser storage, no cross-origin browser
context (S5). Slint surfaces are native applications, outside this
catalogue's model entirely. *Watch item:* CLNT-09 (WebSockets) --
no estate face offers a WebSocket endpoint today (rose's second
adapter is WebTransport, a different protocol with its own abuse
shape, tested under APIT/CONF deltas for S2); if a WebSocket face
ships, this category's ruling must be revisited for that face.
Recording the whole category N/A-with-reason is deliberate: the
first pass should spend its budget where the estate's risk is.

### WSTG-APIT -- API Testing
**Applies directly; the core category and the named first
consumer.** S1 and S2 are APIs by construction; S3 likewise. The
estate-authored deltas for APIT-01..07, 09, 10, 99 are in
rpc-deltas.md. APIT-99 (GraphQL) is the category's one N/A: no
estate face exposes GraphQL -- the estate's API shapes are MCP
(JSON-RPC tool calls), gRPC, and A2A; if a GraphQL face ever ships
the upstream procedure applies unmodified and this ruling expires.

### WSTG-WASM -- WebAssembly Testing
**N/A for every estate surface.** No estate surface serves
WebAssembly to a browser or embeds a WASI host: the census
(SERVERS.md) contains no Wasm entry, and the estate's client face is
native (Slint) or terminal. This is the map's cleanest N/A and is
used as the applicability control in the lane record: the reasoning
is checkable against the census and the skill/connector trees, and
the check is re-run there mechanically. The ruling expires if any
estate artefact ships a browser Wasm module or a WASI-hosted
component.

## Reading this map in a pass

A pass scopes itself as (category subset) x (surface). Every test in
scope leaves the pass as PASS, FAIL, or N/A-with-reason, where the
reason cites this map's ruling or a more specific fact about the
surface as tested. "Not applicable" asserted without a reason is
not a result. When a ruling's stated expiry condition has occurred
(a face gains accounts, federation, GraphQL, WebSockets, a browser
client, or Wasm), the map is wrong until amended -- amend it in the
same act that records the pass.
