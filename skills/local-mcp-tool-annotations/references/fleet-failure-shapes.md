# Fleet failure shapes — annotation defects found by the rollout

Source of record: the 2026-12-11 fleet capability-doc rollout
(`~/workspace/mcp-capability-docs-rollout-20261211/RECORD.md`) —
every fleet MCP server probed live (or source-derived, labelled)
and profiled tool by tool in its `docs/capabilities.md` §3. These
are the shapes that recurred; an audit checks for each by name
before profiling tool by tool.

## Shape 1 — No annotations at all (defaults invert reality)

The server sets no hints; spec defaults (readOnly F, destructive T,
idempotent F, openWorld T) present every pure read as a destructive
open-world write, indistinguishable from the server's most
dangerous write.

Instances: lupin (6 tools), gunsmith (13), phaedrus (8), boudoir
(10 — nine pure reads vs the sole write template_enrol), netorare
(13 — finetune_run, a real GPU job, indistinguishable from
job_list), qonfig (6 — config_apply, which deletes directory trees
and can execute shell entries, indistinguishable from
config_parse), broadside (broadside_deploy, an `rsync --delete` to
production, indistinguishable from broadside_status), theodolite
(17), eigenstyle (6 — ingest_sample, which can fetch an arbitrary
URL, and recompute_fingerprint, a fingerprint overwrite, hidden
among pure reads), ardor (138).

## Shape 2 — Blanket write profile marks deletes/overwrites non-destructive

One helper profile for all writes; the destructive members inherit
destructiveHint F.

Instance of record: bloch — `write()` = F/F/F/F correct for five
of seven writes; editrecord_remove (deletes a stored record) and
editrecord_replace (overwrites a record's subjects, answer,
provenance, label) both carried F. Cure: a third profile
(destructive-write F/T/·/F); replace also takes idempotent T
(same replacement reconverges, creation stamp preserved), remove
keeps idempotent F (repeat → named refusal `editrecord_not_found`).

Also: fathom (default profile) — delete_reconstruction_proof
deletes while annotated destructive F; spina transcode and
meister meister_emit (fixed-filename overwrites) annotated
destructive F, recommended F→T.

## Shape 3 — Annotated read-only, but the handler writes

The most dangerous shape: clients that auto-approve read-only
tools wave a state-changing call through.

Instances: slipway_verify (appends a receipt every call; a failed
verify's receipt marks a hash ineligible for signing — on the
certification gate itself); blender-gate scene_spec_export
(atomically overwrites a project-tree .json via write_atomic, no
session, no write lock); duenna classify_batch (stores every batch
record as the session's last_batch snapshot, contradicting the
server's own "stateless" header); fathom — two default-profile
tools annotated readOnly T whose own descriptions say they
store/write.

Inverse instance: blender-gate lock_status, a pure read, annotated
as a write — same root cause (class-derived annotation, Shape 6).

## Shape 4 — Posture formula degenerates

Hints computed by formula from a tool's class/posture; a missing
class collapses a rule to a constant.

Instance: torogao-session — with no export posture in the
registry, the formula's idempotent rule degenerates to always-T;
the server's one mutation path, session_apply_op, shipped as
idempotent T + destructive F (recommended F/T/F/F), and
play_control's idempotent T was also wrong.

## Shape 5 — Partial annotation (unset hints fall to hostile defaults)

Instances: lumen — 31/32 tools incomplete (11 with no hints, 20
with only readOnly+openWorld; only hf_dataset_upload complete and
correct); tackle — destructiveHint declared on only 3 of 12
writes, so 4 additive-only writes inherit default T and are
misdescribed as destructive (its idempotentHint T on all 12
writes, by contrast, is mechanism-backed by its idempotency store
— the positive control for earning T); fathom — idempotentHint
never set on any of 272 tools (two annotation objects across the
whole catalog); pratique — openWorldHint unset on all 3 tools
(default T misdescribes a closed single-pack gate; recommended F),
and both check tools carry idempotentHint T while every call
appends timestamped audit records (recommended F: the verdict is
pure, the audit trail is not).

## Shape 6 — Class-derived annotation cannot cross classes

Hints derived from a tool's declared family/class; a tool that
both reads one domain and writes another is misannotated in one
direction or the other. Instance: blender-gate (Shapes 3's
instances both trace here — annotation derivation in
`src/tools.rs` from tool class).

## The clean cohort (positive controls)

Servers whose every annotation was handler-verified correct in the
rollout — evidence the method converges when applied: torori (19:
12 READ / 5 WRITE / 2 WRITE_IDEMPOTENT), neemu (15), ache (16,
incl. a reasoned openWorld split), qxet (7), bacchetta (12),
twilight (12), mesmer (15), spina (7, one cure), itchpack (3),
sinfonia (7 via a single exact read helper), buccaneer (7 under
one correct blanket profile T/F/T/T), actor-mcp (7, T/F/T/F —
fleet-cleanest), ghost (21, one cure recommended:
ghost_dkim_keygen destructive T→F, refuses to overwrite).
