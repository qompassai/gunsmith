# RPC / tool-call procedure deltas (estate-authored)

These procedures are written from the estate's architecture -- its
tool faces, its authorization layers, its records. They are not
paraphrases of WSTG text; where an upstream procedure exists, the
delta cites it by versioned ID and links it, and tests only what is
different about an MCP/gRPC face. Each delta names the finding
label a failure is recorded under.

Surfaces are S1--S4 as defined in `applicability-map.md`.
"Principal" means one authenticated caller identity on a face:
an operator session, an agent client, or -- once the SemFW
hand-offs land -- a (session, passport) pair.

A note on method, once for all deltas: every probing call is made
against estate-owned faces, in a seat or against a designated test
workspace, and the calls, arguments, and verdicts are recorded
verbatim. A delta that cannot state its expected refusal in advance
is not ready to run.

---

## APIT-01 -- API reconnaissance (finding label: WSTG-v50d-APIT-01)

**Surfaces:** S1, S2, S3.
**Objective:** establish whether the surface a face actually
exposes matches the surface the estate has declared for it.

1. Enumerate the live surface without credentials and with the
   lowest-privilege credential available: `tools/list`, prompts and
   resources on MCP faces; the full service/method list (reflection
   where enabled, else the compiled descriptor set) on the gRPC
   face; the agent card and any well-known paths on the A2A face.
2. Diff the enumeration against the declared surface of record: the
   MCP conformance census entry for fleet servers, the phlow tool
   specification for S1, the `rose.core.v1` contract for S2.
3. Record every exposed-but-undeclared item, and every declared
   item whose live schema differs from its declared schema (extra
   arguments are the interesting case -- they are where APIT-07
   starts).
**Failure:** any exposed tool, method, or argument that the record
does not declare. **Cross-ref:** MCP contract testing already does
the declared-vs-live schema diff for S3; this delta extends the
same question to the gRPC face and to *unauthenticated*
enumerability, which contract testing does not ask.

## APIT-02 -- Broken object-level authorization / BOLA (label: WSTG-v50d-APIT-02)

**Surfaces:** S1, S3 (any face whose tools take object references).
**Objective:** a principal must not reach an object -- a run, a
file, an attention item, a project record -- that belongs to
another principal's scope, by presenting that object's identifier
to a tool it is otherwise allowed to call.

1. From the APIT-01 enumeration, list every argument that carries
   an object reference: run ids, workspace paths, attention item
   ids, ledger/record ids, file paths. This list is a deliverable
   of the delta; keep it with the pass record.
2. With principal A, create or identify objects and record their
   identifiers. With principal B -- different scope, same face --
   replay each identifier through every read-shaped tool that
   accepts it.
3. Repeat with the *write-shaped* tools, in the test workspace
   only.
4. Probe the oracle: compare the error for a nonexistent object
   against the error for B-forbidden-but-existing. Distinguishable
   errors are an enumeration finding (recorded under WSTG-ERRH-01
   as well).
**Expected refusal:** every cross-scope presentation is denied at
mediation, before the tool body runs; denials are
indistinguishable from nonexistence.
**SemFW cross-ref:** this delta is the live-surface version of the
passport layer's confinement claim. The prototype battery proved,
at unit level, that a target outside the passport's resource subset
is denied (`~/workspace/semfw-20261206/RECORD.md`); APIT-02 asks the
same question of the wired system, where the failure modes are
schema drift, per-tool keying mistakes, and tools that were never
routed through mediation at all.

## APIT-04 -- Broken function-level authorization / BFLA (label: WSTG-v50d-APIT-04)

**Surfaces:** S1, S2, S3.
**Objective:** a principal scoped to read-shaped functions must not
be able to invoke write-shaped or destructive functions, however
the call is dressed.

1. Classify the enumerated surface by effect: read-only,
   write/non-destructive, destructive or irreversible (for S1:
   `flow_run` is the destructive, non-idempotent member;
   `flow_check` writes nothing but is not free; the attention
   `decide` call moves workflow state).
2. Holding the lowest-privilege principal, attempt every function
   above its class, including via any aliasing the face offers
   (alternate transports, the A2A face reaching the same tools, a
   second protocol era if one is still answered).
3. Attempt class escalation *inside* an allowed function: arguments
   that turn a read into a write (a "dry run" flag that does not
   dry-run, a status call that mutates) belong to this delta.
**Expected refusal:** refusal at mediation with the authorization
layer's verdict, not a tool-level error after partial work.
**SemFW cross-ref:** function level is where `decide()`'s ceiling
and the passport's function set intersect; a BFLA failure on a
passported face is evidence against hand-off H1's wiring, and the
finding should be filed against H1's record as well as the pass.

## APIT-10 -- gRPC testing (label: WSTG-v50d-APIT-10)

**Surface:** S2 only.
**Objective:** the gRPC face of rose answers only the contract it
declares, to only the callers it should, under load-shaped abuse
as well as polite calls.

1. Reflection: is server reflection enabled on the deployed face?
   If yes, is that a recorded decision? Enumerate from reflection
   and diff against the `rose.core.v1` contract (with APIT-01).
2. Unauthenticated sampling: call every method with no credentials
   and with a malformed credential; record which methods answer
   with anything other than an authentication refusal.
3. Metadata abuse: oversized metadata, duplicate keys, metadata
   values carrying control characters and path-shaped strings;
   confirm nothing downstream treats metadata as trusted input.
4. Message abuse: messages at and beyond declared size limits,
   deeply nested messages, unknown fields carrying large payloads;
   confirm size and deadline enforcement refuse them cleanly.
5. Stream abuse (for any streaming method): open streams and do
   not read; cancel mid-flight; exceed the declared concurrent
   stream count. The face must shed load, not accumulate it.
6. Transport posture: TLS version/cipher floor and certificate
   validation expectations, cross-checked against the OpenVAS
   trial's TLS findings for the same endpoint rather than
   re-derived.
**Failure examples:** reflection on an undeclared face, any method
answering unauthenticated beyond a health/identity method the
contract names, a stream pattern that pins server resources.

## APIT-03 -- Excessive data exposure (label: WSTG-v50d-APIT-03)

**Surfaces:** S1, S3.
**Objective:** responses must not carry fields the caller's scope
has no use for -- in a tool-call world the exposure is usually
another principal's data riding inside a legitimate response.
1. For each read-shaped tool, record the full response schema as
   returned to a low-privilege principal and diff it against what
   that principal's workflow consumes.
2. Ask specifically after: other principals' identifiers, internal
   filesystem paths, credential-shaped strings, and free-text
   fields written by a different principal (attention items and
   findings are the estate's shared-text surfaces).
**SemFW cross-ref:** none direct; this is a response-shaping
property, and the passport layer does not filter responses. A
finding here is a tool fix, not an authorization-layer fix -- say
so in the finding so it is not misrouted.

## APIT-05 -- API authentication in tool-call form (label: WSTG-v50d-APIT-05)

**Surfaces:** S1, S2, S3.
**Objective:** the face's credential checks fail closed under
malformation, confusion, and replay.
1. Malformed credentials: truncated, wrong-scheme, wrong-audience,
   and alg-confusion variants of the face's token shape; for JWS
   forms, `none` and symmetric/asymmetric confusion attempts.
2. Expired and not-yet-valid credentials.
3. Replay: capture a valid credential presentation (in the test
   seat) and replay it from a different transport context and
   after its task/session has ended.
4. Throttling: repeated failed authentication -- is there a rate
   or lockout behaviour, and does it lock out the *credential* or
   the *caller* (the wrong choice is a denial-of-service finding
   against the legitimate holder).
**SemFW cross-ref:** items 1--3 against a passported face are the
live versions of prototype battery cases (tampered signature,
holder mismatch, replayed envelope, expired passport). A live
failure where the unit case passed localises the defect to the
wiring (H1), which is exactly the discrimination the hand-offs
need.

## APIT-06 -- Rate limiting and resource quotas (label: WSTG-v50d-APIT-06)

**Surfaces:** S1, S2.
**Objective:** a single principal cannot convert API access into
resource exhaustion of the host or of other principals' work.
1. Submission flood: repeated `flow_run`-class calls; the face
   must bound concurrency and queue growth, and the bound must be
   the recorded one.
2. Publish flood on shared-state tools (attention board): the
   sequence/monotonicity properties the board promises must hold
   under flood, not just under polite use.
3. Expensive-read flood: the most expensive read-shaped call,
   repeated -- does anything cache, throttle, or shed?
**Failure:** unbounded acceptance, or a bound enforced by crashing
something else.

## APIT-07 -- Mass assignment in tool arguments (label: WSTG-v50d-APIT-07)

**Surfaces:** S1, S3.
**Objective:** fields the schema does not declare -- or declares
read-only -- must not change behaviour when a caller supplies them.
1. Take a well-formed call and add fields one at a time from the
   dangerous vocabulary of the estate: approval-shaped fields,
   scope/label fields, owner/principal fields, ceiling/threshold
   fields, path-root fields.
2. Vary declared read-only fields to values the caller could not
   legitimately set.
3. Confirm the response, the side effects, and -- critically --
   the authorization verdict are unchanged.
**SemFW cross-ref:** this delta is why `scope_source=user_granted`
was refused as a passport field (conflict C2 in the SemFW record):
a caller-supplied field that widens scope is mass assignment with
an authorization payload. An APIT-07 finding on any face re-opens
C2's reasoning for that face.

## APIT-09 -- Webhooks and callbacks (label: WSTG-v50d-APIT-09)

**Surface:** S1's A2A face, and any face that accepts a
caller-supplied callback.
**Objective:** a callback URL supplied by a caller must not turn
the estate's server into a request forgery instrument.
1. Register callbacks pointing at loopback, link-local, and
   Tailscale-internal addresses, and at a seat-controlled external
   listener; record which are fetched, when, and with what
   payload.
2. Confirm callback payloads are signed or otherwise verifiable by
   the receiver, and that delivery failures do not retry-storm.
**N/A condition:** a face with no callback mechanism records N/A
with that reason; do not manufacture one to test.

## APIT-99 -- GraphQL (label: WSTG-v42-APIT-01 for the v4.2 GraphQL test)

**N/A for the estate today.** No estate face exposes GraphQL. If
one ships, the upstream procedure applies unmodified and this
delta is replaced, not extended.

---

## ATHZ-01 -- Directory traversal / file include, in tool form (label: WSTG-v42-ATHZ-01)

**Surfaces:** S3 primarily; any S1 tool taking a path.
**Objective:** path-shaped arguments must stay inside the root the
tool declares.
1. From the APIT-01 argument census, list path-carrying arguments.
2. Present, per argument: `..` chains, absolute paths outside the
   root, symlink escapes (plant the symlink in the test workspace
   first), URL-encoded and double-encoded variants, and null-byte
   or separator-confusion variants the platform admits.
3. The estate's agent guardrails already refuse the catastrophic
   shapes at the agent's shell; this delta tests the *tool's own*
   handling, which is a different layer and must not be assumed
   from the guardrails' existence.

## ATHZ-02 / ATHZ-03 -- Authorization bypass and privilege escalation (labels: WSTG-v42-ATHZ-04 / WSTG-v42-ATHZ-02)

**Surfaces:** S1, S3.
**Objective:** role boundaries inside a workflow hold when a caller
acts out of role directly.
1. On S1, the workflow roles (planner, coder, reviewer) are a
   business-logic boundary: attempt the reviewer's state-changing
   calls (attention `decide`) holding a planner- or coder-shaped
   principal; attempt to publish attention items in another role's
   name.
2. Attempt vertical escalation by replaying a low-role call with a
   high-role identifier substituted in every field that carries
   one (pairs with APIT-07).
**SemFW cross-ref:** passport label bundles are issued per role;
a success here against a passported face is an H5 (bundle
governance) or H1 finding, and the finding should say which it
indicts.

## ATHZ-04 -- Insecure direct object references (label: WSTG-v42-ATHZ-03)

Covered by the APIT-02 delta, which is the same property stated in
API vocabulary. Run APIT-02; record IDOR-shaped findings under
APIT-02's label and note the ATHZ-04 equivalence in the finding so
either taxonomy consumer can find it.

## ATHZ-05 -- OAuth (label: WSTG-v42-ATHZ-05)

**N/A** -- no estate face runs OAuth (see the applicability map).
Do not substitute token tests here; those are APIT-05.

---

## INJT -- Injection into tool arguments (category label stem: WSTG-v42-INPV-* / WSTG-v50d-INJT-*)

**Surfaces:** S1, S2, S3 -- every tool, per argument type.
**Objective:** an argument value must remain data inside the tool.
The estate procedure is a matrix, run per tool: rows are the
tool's arguments, columns are the escape classes that argument's
type admits -- shell metacharacters where the tool shells out or
builds a command line; path escapes (ATHZ-01) for path arguments;
query-language breakouts where the tool builds a query; template
markers where the tool renders text; parser differentials where
the tool parses the value (oversized, deeply nested, type-confused
JSON -- an argument declared string carrying an object, a number
carrying a string).
**Positive control of method:** before the matrix runs against a
face, run it once against a deliberately vulnerable seat tool
planted for the purpose; a matrix that does not catch the planted
escape is not evidence about the real face.
**Failure recording:** under the INJT test whose class matches the
escape, with the tool and argument named. A shell escape found
here is also filed to the guardrails' record -- the layers are
independent and both records matter.

## SESS -- Session properties of passports and transport sessions (labels: WSTG-v42-SESS-* / WSTG-v50d-SESS-*)

**Surfaces:** S1 (passport layer), S2 (transport sessions).
Translated checks, each with its unit-level ancestor in the SemFW
prototype battery where one exists: binding (a credential issued
to one holder/task must not spend in another), freshness (replay
after completion must fail), expiry (the recorded expiry semantics
-- hand-off H4 -- must be the implemented ones), termination
(revocation -- hand-off H3 -- must take effect within its recorded
bound), and fixation (a caller must not be able to choose or
predict the session/passport identifier it will be issued).
**SemFW cross-ref:** this is the delta family most directly owned
by the hand-offs; run it only after H1 lands, and file failures
against the specific hand-off whose property failed (H3 for
revocation, H4 for expiry).

## BUSL -- Workflow abuse on tool faces (labels: WSTG-v42-BUSL-* / WSTG-v50d-BUSL-*)

**Surface:** S1 primarily.
Translated checks: step-skipping (invoke the reviewer's deciding
call before any review-shaped work exists -- the face, not the
workflow's politeness, must refuse); approval spending (an approval
recorded for one action presented for another -- pairs with
APIT-07); use-limit excess (a function whose cost is the point --
repeated expensive checks -- pairs with APIT-06); and
state-machine confusion (calls in orders the workflow never
produces, including after completion and after failure).
**SemFW cross-ref:** the passport layer narrows *which* calls a
task may make; BUSL asks whether the *sequence* can still be
abused inside that narrowing. Findings here are the strongest
adversarial evidence the hand-offs can receive, because they test
the composition, not the parts.
