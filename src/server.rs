//! The rmcp server: gunsmith's fifteen tools over [`crate::ops`],
//! plus two extension surfaces: the Events extension's poll-mode
//! methods (`events/list`, `events/poll`) over [`crate::events`],
//! and the Skills extension's delivery surface (`skills/list`,
//! `skills/get`, and the skill namespace's `resources/list` /
//! `resources/read`) over [`crate::snapshot`] — the stdio face
//! serves the same digest-checked snapshots as the remote
//! face (see [`crate::snapshot::serving_snapshot`]), never
//! the live tree.
//!
//! Born on the fleet's standardized pattern (D-113): rmcp owns
//! the envelope, the era guard (see `guard.rs`) owns the stdio
//! front door, and this type owns the tools. The handler pins
//! `supported_protocol_versions` to 2026-07-28, so
//! `server/discover` advertises exactly one version and the SDK
//! validates every request's `_meta` against it.
//!
//! The MCP Apps pilot (SEP-1865) rides this handler: the
//! capabilities advertise `io.modelcontextprotocol/ui`, and
//! `fleet_census` links the census-dashboard App resource
//! (see `app.rs`). Its text result is unchanged — the App is
//! an enhancement, never the only path to the census.
//!
//! Failure taxonomy (fleet-wide): params failures return as
//! protocol errors (`-32602`); domain failures return as
//! `isError` content carrying the stable `GUN-*` code as
//! compact JSON. Success payloads are pretty JSON text content.

use std::borrow::Cow;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, CustomRequest,
    CustomResult, ErrorCode, ExtensionCapabilities, Implementation, InitializeResult,
    ListResourcesResult, ListToolsResult, PaginatedRequestParams, ProtocolVersion,
    ReadResourceRequestParams, ReadResourceResult, ResourceContents, ServerCapabilities, Tool,
};
use rmcp::service::RequestContext;
use rmcp::{ErrorData, RoleServer, ServerHandler};
use serde_json::{Value, json};

use crate::Config;
use crate::app;
use crate::events;
use crate::ops;
use crate::skillserve;
use crate::snapshot::{Scope, Snapshot};

const INSTRUCTIONS: &str = "Gunsmith — the fleet skill/agent-card manager. It keeps the \
    /opt fleet's agent cards true against the live servers they describe: fleet_census \
    calls the roll (every member, install state, card state), card_verify diffs one \
    member's committed card against its live tools/list field by field, surface_index \
    renders a member's live tool surface as a token-budget name index (full schemas stay \
    on the member), surface_fetch returns one tool's full schema whole plus a display-only \
    simplified rendering, card_regenerate \
    rebuilds a card from the live surface (the one consequential write; the repo copy \
    is staged, never committed), skill_census and skill_verify cover the estate's \
    skills (format + the surfaces they name), adapt_verify runs the ADAPT-CHECK \
    spec (adapt-check/2) over one skill — provenance, licence against the record \
    of record, adaptation basis, study markers, attribution, validation note, \
    Bloch label, resolvable references, record reference — with named ADAPT-* \
    failures. The artifact_* tools carry the typed artefact registry \
    (artifact-registry/1, V1): artifact_register files a typed artefact \
    card (closed-world class table; unknown class or unlabelled card is \
    quarantined, never validated), artifact_card_verify recomputes a \
    card against current bytes, artifact_gate_status reads — and with \
    `submit`, records — the gate receipts the card's class requires \
    (a receipt counts only while its sealed, digest-bound evidence \
    record still verifies against current bytes), and \
    artifact_reconcile scans roots for unregistered output, which \
    blocks acceptance. Admission is derived, never stored. \
    The task_* tools are the V3 task/run gate over the same store: \
    task_contract_check validates a task-contract/1 declaration \
    (inputs registered at their declared digests, produced classes, \
    producer, output paths, gate IDs, resource bounds, review holds) \
    and stores it on a pass; task_run_check joins the finished \
    outputs to the stored contract — class, root, producer, bounds, \
    no unregistered emitted child (a sibling that appeared after \
    the contract was stored and is claimed by no card in either \
    registry), and admission under the receipt \
    machinery — and derives accepted | partial | blocked. A task is \
    never accepted on a lifecycle 'done'. \
    drift_report lists every \
    disagreement as one roll of failures. \
    census_export emits the whole census as one hash-identified snapshot document \
    (gunsmith-census-export/1: fleet census + card verdicts + surface budgets + \
    members' server.json documents verbatim + skill census + skill verify verdicts \
    + adapt verdicts for skills in gunsmith's Bloch scope (sfw + unlabelled) \
    + tool-overlap findings) — a general export of record, read-side only. The \
    fleet_census tool also carries an MCP Apps dashboard (the census \
    rendered as a ui:// App resource) for hosts that support \
    io.modelcontextprotocol/ui; the text census is complete without it. The \
    catalogue_* tools carry the \
    template-manager write path for the wannier catalogue: catalogue_status \
    reads entries, queue, and enrolment ledger; catalogue_queue queues a \
    supersession with the CELL-SHAPE gates it requires (payload-change and \
    source-update also require the adapt-check gate); catalogue_enrol lands \
    it once every required gate carries lane evidence (supersession only — \
    in-place edits are refused by construction). Gunsmith holds no member state; its sources \
    of record are the fleet manifest, the members' cards, and the members themselves. \
    It also serves the Events extension (io.modelcontextprotocol/events, SEP-3415) \
    in poll mode: events/list names fleet.census.changed and fleet.drift.transition, \
    and events/poll delivers them from a durable, cursor-resumable log. \
    It also serves the Skills extension (io.modelcontextprotocol/skills, SEP-2640): \
    skills/list and skills/get deliver the census's well-formed skills with their \
    complete frontmatter and a SHA-256 file manifest, and the files themselves \
    are readable as skill:// resources via resources/read.";

fn s() -> Value {
    json!({"type": "string"})
}

fn b() -> Value {
    json!({"type": "boolean"})
}

fn schema(props: &[(&str, Value)], required: &[&str]) -> serde_json::Map<String, Value> {
    let mut map = serde_json::Map::new();
    map.insert("type".to_string(), json!("object"));
    let mut properties = serde_json::Map::new();
    for (name, prop) in props {
        properties.insert((*name).to_string(), prop.clone());
    }
    map.insert("properties".to_string(), Value::Object(properties));
    if !required.is_empty() {
        map.insert(
            "required".to_string(),
            Value::Array(required.iter().map(|r| json!(r)).collect()),
        );
    }
    map.insert("additionalProperties".to_string(), json!(false));
    map
}

/// Structured outputs (conventions audit §2, adopted per-consumer
/// 2026-12-12): a tool declares an output schema — and its result
/// carries `structuredContent` — only when a machine consumer is
/// named for it. Gunsmith's named consumers are the fleet's own
/// verification pipelines, which parse the two verify tools'
/// payloads; every other tool stays text-only.
fn output_schema_for(name: &str) -> Option<serde_json::Map<String, Value>> {
    match name {
        "card_verify" => Some(card_verify_output_schema()),
        "skill_verify" => Some(skill_verify_output_schema()),
        _ => None,
    }
}

/// `card_verify` returns one of four branch shapes (live diff,
/// CLI surface, LSP surface, unverifiable): the schema fixes the stable core
/// (`member` + `verdict` are always present), types the fields
/// each branch emits, and stays open where the branches diverge.
fn card_verify_output_schema() -> serde_json::Map<String, Value> {
    let mut map = serde_json::Map::new();
    map.insert("type".to_string(), json!("object"));
    map.insert(
        "properties".to_string(),
        json!({
            "member": {"type": "string"},
            "verdict": {"type": "string", "enum": ["agree", "cli-surface", "lsp-surface", "disagree", "unverifiable"]},
            "reason": {"type": "string"},
            "card_reasons": {"type": "array", "items": {"type": "string"}},
            "interface": {"type": "string"},
            "command": {"type": "string"},
            "card_version": {"type": ["string", "null"]},
            "declared_tools": {"type": ["array", "null"], "items": {"type": "string"}},
            "probes": {"type": "array", "items": {"type": "object"}},
            "session": {"type": "string"},
            "transport": {"type": "string"},
            "live": {
                "type": "object",
                "properties": {
                    "server_name": {"type": "string"},
                    "server_version": {"type": "string"},
                    "protocol_version": {"type": "string"},
                    "tools": {"type": "array", "items": {"type": "string"}}
                },
                "required": ["server_name", "server_version", "protocol_version", "tools"],
                "additionalProperties": false
            },
            "diffs": {
                "type": "array",
                "items": {
                    "type": "object",
                    "properties": {
                        "field": {"type": "string"},
                        "card": {"type": ["string", "null"]},
                        "live": {"type": ["string", "null"]},
                        "verdict": {"type": "string"}
                    },
                    "required": ["field", "verdict"],
                    "additionalProperties": false
                }
            }
        }),
    );
    map.insert("required".to_string(), json!(["member", "verdict"]));
    map.insert("additionalProperties".to_string(), json!(true));
    map
}

/// `skill_verify` returns one fixed shape: the `skills::verify` core plus the
/// `evals`, `card`, and `card_files_truncated` enrichments `ops::skill_verify` adds.
fn skill_verify_output_schema() -> serde_json::Map<String, Value> {
    let mut map = serde_json::Map::new();
    map.insert("type".to_string(), json!("object"));
    map.insert(
        "properties".to_string(),
        json!({
            "skill": {"type": "string"},
            "path": {"type": "string"},
            "home": {"type": "string"},
            "format_ok": {"type": "boolean"},
            "issues": {"type": "array", "items": {"type": "string"}},
            "referenced_tools": {
                "type": "array",
                "items": {
                    "type": "object",
                    "properties": {
                        "tool": {"type": "string"},
                        "owners": {"type": "array", "items": {"type": "string"}}
                    },
                    "required": ["tool", "owners"],
                    "additionalProperties": false
                }
            },
            "unresolved_candidates": {"type": "array", "items": {"type": "string"}},
            "verdict": {"type": "string", "enum": ["malformed", "well-formed"]},
            "evals": {"type": ["object", "null"]},
            "card": {"type": "object"},
            "card_files_truncated": {"type": "boolean"}
        }),
    );
    map.insert(
        "required".to_string(),
        json!([
            "skill",
            "path",
            "home",
            "format_ok",
            "issues",
            "referenced_tools",
            "unresolved_candidates",
            "verdict",
            "evals",
            "card",
            "card_files_truncated"
        ]),
    );
    map.insert("additionalProperties".to_string(), json!(false));
    map
}

fn tool_definitions() -> Vec<Tool> {
    let specs: Vec<(&str, &str, serde_json::Map<String, Value>)> = vec![
        (
            "fleet_census",
            "Call the fleet roll: every member from the manifest + /opt layout, with install state (installed | dir-empty | no-dir), binary list, server.json facts, and file-level card state (present | stale-suspect | missing | malformed | disagreeing) with reasons. The roll is gunsmith's card census — the fleet-manifest roster plus card-bearing /opt installs — not the qompass.ai registry's membership list: the roll also carries card-holding servers the registry does not list, and registry membership itself is the registry snapshot's entries (registry/snapshot.json in the qompass.ai repo), never this roll.",
            schema(&[], &[]),
        ),
        (
            "fleet_member",
            "One member's full census detail on demand: the complete per-member object (roster source, manifest facts, bins, card facts with reasons, server.json facts) that fleet_census now summarizes index-first. Detail for one member is this call away; the census itself stays a routing view.",
            schema(&[("member", s())], &["member"]),
        ),
        (
            "card_verify",
            "Verify one member's committed agent card against its live surface: connect with the fleet session discipline (discover-first where required, era-guard -32022 read correctly, _meta inside params), take the live tools/list, and diff field by field (identity, versions, invocation, tool set both directions). A card declaring launch profiles (params.profiles) is verified against EVERY declared launch, each under its own invocation (args and environment). CLI members are reported by their CLI surface, never spoken to as servers.",
            schema(&[("member", s())], &["member"]),
        ),
        (
            "card_regenerate",
            "Rebuild one member's agent card from its LIVE surface (derivation clause): writes the /opt/<name>/specs/agent-card.json (previous kept as a dated .bak), re-stamps server.json where the member ships one, and stages the repo copy in the member's mirror WITHOUT committing. Returns the field-level diff it made. Optional `profiles` ([{name, args, env}]) names the member's launch profiles for a first profiled regeneration (env for env-selected launches); afterwards the card carries its profiles forward and each regeneration re-fetches every declared launch. Optional `source_commit` carries deploy provenance — the commit the deployed binary was built from, supplied by the build/deploy seat: it is verified against the member's mirror, stamps the card and server.json, and makes the repo copy at that commit the server.json stamp base. Without it the stamp falls back to the manifest's recorded commit, then the mirror's checkout HEAD; the result names the basis used.",
            schema(
                &[
                    ("member", s()),
                    (
                        "profiles",
                        json!({"type": "array", "items": {"type": "object"}}),
                    ),
                    ("source_commit", s()),
                ],
                &["member"],
            ),
        ),
        (
            "skill_census",
            "Census every skill in scope (the estate custom-skills corpus + fleet repos' skills/ dirs): name, home, path, and Agent Skills format verdict with issues.",
            schema(&[], &[]),
        ),
        (
            "skill_verify",
            "Verify one skill by name: Agent Skills format facts plus the surfaces it names — fleet tools it references (resolved to their owning members) and backticked tool-like tokens that resolve to nothing (candidate dead references).",
            schema(&[("skill", s())], &["skill"]),
        ),
        (
            "adapt_verify",
            "Run the ADAPT-CHECK spec (adapt-check/2) over one skill: the artefact-facing checks (AC-01 source-named … AC-10 record-reference, AC-11 dependency-manifest) with named ADAPT-* failures and an ADAPTED / NOT-YET / PARTIAL verdict. AC-09 resolves home- and root-absolute references against the seat (a dead absolute path fails); AC-10 requires the referenced record to verify under record-seal/1 and bind the artefact's current digest — a bare RECORD.md token is not evidence. `record` + `source_key` (given together) supply the evaluation record of record for the licence checks (AC-03/AC-05); a record in play that carries no licence line fails AC-03 rather than skipping it. `providers` ([{provider, profile?, tools}]) supplies live-list receipts: tool references in the artefact are bound against the named provider's list, and a reference into the wrong provider fails. Verdicts also ride census_export for skills in gunsmith's Bloch scope (sfw + unlabelled).",
            schema(
                &[
                    ("skill", s()),
                    ("record", s()),
                    ("source_key", s()),
                    (
                        "providers",
                        json!({"type": "array", "items": {"type": "object"}}),
                    ),
                ],
                &["skill"],
            ),
        ),
        (
            "artifact_register",
            "File one typed artefact card in the V1 registry (artifact-registry/1): id (lane-qualified), class (closed-world table — an unknown class registers QUARANTINED, never validated), version, root (content manifest computed over it), owner, origin, producer identity/revision, optional content_label (omitted = unclassified = quarantined; the other lane's label is refused), toolchain_path/toolchain binding, dependencies [{id, digest}], stage, review_holds, supersedes. Re-registering an id supersedes its card; receipts earned against old bytes go stale on their own.",
            schema(
                &[
                    ("id", s()),
                    ("class", s()),
                    ("version", s()),
                    ("root", s()),
                    ("owner", s()),
                    ("origin", s()),
                    ("producer_identity", s()),
                    ("producer_revision", s()),
                    ("content_label", s()),
                    ("toolchain_path", s()),
                    ("stage", s()),
                    (
                        "dependencies",
                        json!({"type": "array", "items": {"type": "object"}}),
                    ),
                    (
                        "review_holds",
                        json!({"type": "array", "items": {"type": "string"}}),
                    ),
                    (
                        "supersedes",
                        json!({"type": "array", "items": {"type": "string"}}),
                    ),
                ],
                &["id", "class", "root"],
            ),
        ),
        (
            "artifact_card_verify",
            "Recompute one registered artefact card against current bytes: class-known, lane-label, manifest-current and toolchain checks, each named, plus the derived admission status with its reasons.",
            schema(&[("id", s())], &["id"]),
        ),
        (
            "artifact_gate_status",
            "One artefact's required gates (from its class) with each gate's live receipt state: valid | missing | failed | stale | invalid — a receipt is valid only while the artefact bytes, the toolchain, and its sealed digest-bound evidence record all still match. With `submit`, record a receipt first: the submit value is ONE receipt object (not wrapped in a further \"submit\" key) with fields \"gate\" (string, one of the class's required gates), \"result\" (string, \"pass\" to count; any other value records a fail), \"manifest_digest\" (string, from the register response — for a record inside the artefact root, the record carries the response's \"binding_manifest_digest\"), \"toolchain_digest\" (string, the card's toolchain digest from the register response; a receipt under another toolchain does not count), \"record_path\" (string, a record-seal/1 record naming the artefact and carrying the digest), and for census-class gates \"examined\" (integer) / \"target_nonempty\" (boolean). Any other fields are stored and not read. A malformed submission is refused with the full envelope restated in the error, and nothing is stored.",
            schema(
                &[
                    ("id", s()),
                    ("submit", json!({"type": "object"})),
                ],
                &["id"],
            ),
        ),
        (
            "artifact_reconcile",
            "Discovery against the registry: scan `roots` (default: the parents of registered roots) for child directories no card claims — unregistered output blocks acceptance — and name registered roots that have gone missing. Returns per-artefact admission states and `blocked`.",
            schema(
                &[(
                    "roots",
                    json!({"type": "array", "items": {"type": "string"}}),
                )],
                &[],
            ),
        ),
        (
            "task_contract_check",
            "Validate one task contract (task-contract/1) against the V1 registry: spec and lane-qualified task_id; producer identity/revision declared; every declared input already registered at its declared digest; outputs declared with lane-qualified ids, roots, and closed-world classes; the contract's gate_ids covering every output class's required gates; positive resource_bounds (max_output_files / max_output_bytes per output); review_holds a list of names. A passing contract is stored in the registry store under its task id and returned with its contract_digest; a failing contract is stored nowhere. Receipts for the gates a contract names are still earned through artifact_gate_status — this check validates and files the declaration, it forges no evidence.",
            schema(
                &[("contract", json!({"type": "object"}))],
                &["contract"],
            ),
        ),
        (
            "task_run_check",
            "Join the finished state to the stored contract for `task_id`, live from current bytes: declared inputs still registered at their contract digests; every declared output registered with the contract's class, root and producer, inside the contract's resource bounds, with no unregistered emitted child beside its root (a sibling that appeared after the contract was stored and is claimed by no card in either registry), and ADMITTED under the V1 receipt machinery (receipts re-validated against current bytes, toolchain, and their sealed digest-bound evidence records). Verdict: accepted | partial (only review holds outstanding) | blocked (every deficit named per output). A lifecycle 'done' is not acceptance; a task whose outputs were never registered is blocked — the C2 uncited-done shape.",
            schema(&[("task_id", s())], &["task_id"]),
        ),
        (
            "extension_conformance_check",
            "V5 protocol and installed-surface conformance: spawn one target — a fleet member by card invocation, or an explicit command — and run the extension-conformance/1 checks (protocol kind, discover identity, protocol version, paginated tools/list against the card, tool schemas, launch profiles, config invocation, executable digest, card agreement, known-extension gate), plus the advertised extensions' lifecycles: SEP-2663 tasks in full (declared creation, unguessable ids, terminal poll with inline result/error, cancel behaviour, unknown ids, undeclared synchronous shape, session binding, resume where claimed), events poll, skills list/get, UI declaration, and a fixture-gated read-only no-write witness with a write positive control. An unknown advertised extension BLOCKS conformance. Verdict: conformant | non-conformant | partial | not-mcp. The check owns and kills only the processes it spawns; socket-invoked members are read through the live surface with process-owning legs skipped by name.",
            schema(
                &[
                    ("member", s()),
                    ("command", s()),
                    ("args", json!({"type": "array", "items": {"type": "string"}})),
                    ("env", json!({"type": "object"})),
                    ("cwd", s()),
                    ("card", json!({"type": "object"})),
                    ("server_json", json!({"type": "object"})),
                    ("fixture", json!({"type": "object"})),
                    ("timeout_ms", json!({"type": "integer"})),
                    ("poll_budget_ms", json!({"type": "integer"})),
                ],
                &[],
            ),
        ),
        (
            "surface_index",
            "The T3 manifest view over one member's LIVE tool surface: a compact name index (server, tool, one-line purpose, full-schema and display-schema token costs) plus the token-budget report (full tools/list total vs index total, measured with the named counter). The resident artefact for context budgets; full schemas are fetched whole via surface_fetch. A member serving zero tools renders an empty index with a note, never an omission.",
            schema(&[("member", s())], &["member"]),
        ),
        (
            "surface_fetch",
            "Fetch one named tool's schema from a member's live surface: `full` is the tool object exactly as the live surface carries it (the validation target, always), `display` is a simplified rendering for reading only ($ref elided with a marker, examples stripped, enums of 5+ values elided with a count, long descriptions truncated and marked). Fetching a tool the member does not serve is a typed refusal naming what is served.",
            schema(&[("member", s()), ("tool", s())], &["member", "tool"]),
        ),
        (
            "catalogue_status",
            "The template catalogue's read side: every wannier catalogue entry with its pinned ref, the update queue (each entry carrying the CELL-SHAPE §7 gates a landing must evidence — the gate-handoff shape lanes consume), the enrolment ledger's count and tail, and the writer-lock state.",
            schema(&[], &[]),
        ),
        (
            "catalogue_queue",
            "Queue a supersession for one catalogue entry (evaluate → queue; nothing in the catalogue tree changes). Kinds: pin-bump, payload-change, source-update, docs-pack, header-licence — each carries its required §7 gates; payload-change and source-update also carry the adapt-check gate. `evidence` names the census finding behind the update. A proposed_ref equal to the current ref is refused as an in-place edit (GUN-CAT-INPLACE).",
            schema(
                &[
                    ("cell", s()),
                    ("kind", s()),
                    ("evidence", s()),
                    ("summary", s()),
                    ("proposed_ref", s()),
                ],
                &["cell", "kind", "evidence"],
            ),
        ),
        (
            "catalogue_enrol",
            "Land a queued supersession: the catalogue entry's ref moves to `new_ref` as a ref-move commit in the wannier tree, with an enrolment-ledger entry. Requires evidence for every gate the queue entry names (GUN-CAT-GATE-EVIDENCE), a catalogue still at the queued base ref (GUN-CAT-STALE-BASE), and a new_ref carrying the cell's wannier.yml (GUN-CAT-REF-INVALID). Where the adapt-check gate is required, its evidence must be a sealed adapt-check run whose verdict is ADAPTED (GUN-CAT-ADAPT-FAILED). Gunsmith never runs a gate itself.",
            schema(
                &[
                    ("queue_id", s()),
                    ("new_ref", s()),
                    (
                        "gate_evidence",
                        json!({"type": "object", "additionalProperties": {"type": "string"}}),
                    ),
                ],
                &["queue_id", "new_ref", "gate_evidence"],
            ),
        ),
        (
            "card_workflow",
            "The interactive agent-card generation workflow (the cardgen core): actions catalog | templates | categories | guidance | start | set | show | review | finish over a shared draft file. Three entry paths — a completed template card of record, a category skeleton (the selector taxonomy), or a completely new card walked field by field with a toggleable guidance panel (estate best practices, the A2A standard, examples from named real cards). finish validates, renders, and validates the finished card before writing it. The card-studio App (ui://gunsmith/card-studio) renders the same workflow for hosts that support io.modelcontextprotocol/ui; this tool's text results are complete without it.",
            schema(
                &[
                    ("action", s()),
                    ("path", s()),
                    ("template", s()),
                    ("category", s()),
                    ("draft", s()),
                    ("field", s()),
                    ("value", s()),
                    ("out", s()),
                    ("date", s()),
                    (
                        "fields",
                        json!({"type": "object", "additionalProperties": {"type": "string"}}),
                    ),
                ],
                &["action"],
            ),
        ),
        (
            "census_export",
            "Emit the census as one snapshot document (format gunsmith-census-export/1): the snapshot envelope (generated_at, census tool + version, source_snapshot_id = sha256 over the canonical entries), the fleet census (gunsmith's card census, not the qompass.ai registry's membership list — membership is the registry snapshot's entries), per-member card_verify verdicts and surface_index budgets, each member's server.json of record verbatim, the skill census with per-skill verify verdicts, and pairwise tool-overlap findings (Jaccard over live tools/list names, threshold named in the document). Read-side only; a member that cannot be probed live is carried with its failure named, never dropped. `generated_at` may be pinned for a reproducible export.",
            schema(&[("generated_at", s())], &[]),
        ),
        (
            "xdg_conformance_check",
            "Run the XDG sandbox probe (xdg-standard/1 S5) against one member's installed binary: fresh HOME, scratch XDG bases, a trap CWD; enumerate every write and compare against the card's `paths` block. Receipt spec xdg-conformance/1; verdicts conformant / drifted / quarantined (CWD writer) / undeclared (no paths block — UNKNOWN, not a failure).",
            schema(&[("member", s())], &["member"]),
        ),
        (
            "skill_ingest",
            "Ingest a skill tree root into the skill-record store under a source key (hatch | primo-home), or the registry snapshot when `registry_snapshot` names it: creates or refreshes one record per skill, runs the eval leg, and refuses the other lane's content labels per skill, named, in code (Bloch lane law). Card regeneration is the export leg's act, never ingest's.",
            schema(
                &[("source_key", s()), ("root", s()), ("registry_snapshot", s())],
                &[],
            ),
        ),
        (
            "skill_reconcile",
            "The registry-of-record drift report: enumerate the three sources of record (hatch tree root, primo-home tree root, registry snapshot) and compare against the record store — in-source-not-in-store, in-store-not-in-source, SKILL.md hash drift per source pair, label disagreements (named, never silently resolved), and the registry-only repo-tree class.",
            schema(
                &[("hatch_root", s()), ("primo_root", s()), ("registry_snapshot", s())],
                &["hatch_root", "primo_root", "registry_snapshot"],
            ),
        ),
        (
            "skill_eval",
            "Run the D4 evals structural checker over one recorded skill's tree and record the outcome into its record (dataset presence, case and negative counts, estate minimum, sufficiency structure). Drives the eval-recorded transition when the minimum is met and the record is validated. Below-bar and absent outcomes are recorded states, not errors.",
            schema(&[("skill", s())], &["skill"]),
        ),
        (
            "skill_validate",
            "The validation pipeline for one recorded skill, in order: the Agent Skills format gate; card validation of the freshly generated estate-skill-card/2 against the Rust-side mirror of validate_card.py; the audit state recorded as-is; and an optional SkillSpector scan report (`scan_report`) recorded as evidence under the constant posture evidence-for-human-ruling — its score gates nothing. Drives the validated transition when format and card pass.",
            schema(
                &[("skill", s()), ("scan_report", json!({"type": "object"}))],
                &["skill"],
            ),
        ),
        (
            "skill_benchmark_record",
            "Record one runner report (pilot or Tier-3 shape) for a skill: the Wilson half-width is recomputed in code from the report's per-arm counts (the report's own arithmetic is never trusted), the run is stored, and the benchmark state follows the full sufficiency bar (>=10 cases, >=1 negative, >=10 paired, Wilson half-width <= 0.20). A report claiming `measured` below the bar is refused named; a below-bar run records `provisional`.",
            schema(
                &[("skill", s()), ("report", json!({"type": "object"}))],
                &["skill", "report"],
            ),
        ),
        (
            "skill_sign",
            "Sign one record's published directory form with the configured throwaway pilot chain (OpenSSF model-signing 1.1.1, certificate method, EC chain, via the flake-pinned dev shell of record). The anchor reads `pilot` unless the chain's root fingerprint is registered in the twin's config — no registration exists, so `estate-root` cannot be emitted. Sets the signature block except verified_date, which only a verify run stamps.",
            schema(&[("skill", s()), ("published_dir", s())], &["skill", "published_dir"]),
        ),
        (
            "skill_verify_signature",
            "Verify one record's published directory form against the configured anchor chain with the pinned model_signing verify leg, and restamp the record's verified_date only from this run's result.",
            schema(&[("skill", s()), ("published_dir", s())], &["skill", "published_dir"]),
        ),
        (
            "skill_export",
            "The registry build: regenerate every active record's estate-skill-card/2 from the record store (cards exist only as generated here, D5), assemble the published directory forms, and emit the registry index (qompass-skill-index/2), the skills snapshot, and the llms.txt state data into `export_dir` (default: the twin's data dir's skill-export). Publication is this act: a signed record in the export transitions to published.",
            schema(&[("export_dir", s())], &[]),
        ),
        (
            "skill_transition",
            "Move one record along the lifecycle chain (recorded -> validated -> eval-recorded -> benchmark-recorded -> signed -> published) with the transition's prerequisite enforced in code; superseded and revoked are reachable from any state and require a reason. Publication is refused here — it is an export act.",
            schema(
                &[("skill", s()), ("to", s()), ("reason", s())],
                &["skill", "to"],
            ),
        ),
        (
            "registry_verify",
            "The registry-verify gate set over an export dir: snapshot presence, index format, per-record card agreement, snapshot/index/feed counts — drift classes named (GUN-REGV-*); zero drift passes.",
            schema(&[("export_dir", s())], &[]),
        ),
        (
            "skill_access_bundles",
            "Emit the surface-access bundles for every surface entitled to this twin's registry (Claude Code, Codex, OpenCode, OpenShell, phlow, GrokBot-Azoth, local models) into the export dir's bundles/, generated from the record store. The Azoth bundle is SFW-only, and any record carrying a foreign content label refuses the bundle in code. Installation of the bundles is Lane C's act; this tool only generates them.",
            schema(&[("export_dir", s())], &[]),
        ),
        (
            "plugin_scaffold",
            "Scaffold a working plugin skeleton for one target (claude-code | codex | opencode | phlow) in the target format read firsthand from the live primo surfaces, register it as a plugin record in the store, and run its eval leg. Plugin records carry the same eval/validate/card/signature legs as skills, plus the estate.plugin card block.",
            schema(
                &[("target", s()), ("name", s()), ("out_dir", s())],
                &["target", "name", "out_dir"],
            ),
        ),
        (
            "drift_report",
            "Every disagreement as one list: card file-level disagreements and staleness, repo-standard tier gaps in member mirrors, malformed skills; with `live: true`, a live card_verify per installed MCP member is folded in.",
            schema(&[("live", b())], &[]),
        ),
    ];
    specs
        .into_iter()
        .map(|(name, description, input_schema)| {
            let mut tool = Tool::default();
            tool.name = name.into();
            tool.description = Some(description.into());
            tool.input_schema = Arc::new(input_schema);
            if name == "fleet_census" {
                tool.meta = Some(app::tool_ui_meta());
            }
            if name == "card_workflow" {
                tool.meta = Some(app::studio_tool_ui_meta());
            }
            if let Some(output_schema) = output_schema_for(name) {
                tool.output_schema = Some(Arc::new(output_schema));
            }
            tool
        })
        .collect()
}

pub struct GunsmithServer {
    cfg: Config,
    skills: SkillsState,
}

/// The stdio skills surface's serving state: the config the
/// snapshot resolution reads, an optional explicit snapshot
/// directory (`--skills-snapshot`), and the resolved snapshot
/// itself, resolved once per server. A resolution failure is
/// cached too: it refuses every skills method for the life of
/// the server rather than falling back to the live tree.
#[derive(Clone)]
struct SkillsState {
    cfg: Config,
    snapshot_dir: Option<PathBuf>,
    resolved: Arc<OnceLock<Result<Arc<Snapshot>, String>>>,
}

impl SkillsState {
    fn new(cfg: Config, snapshot_dir: Option<PathBuf>) -> SkillsState {
        SkillsState {
            cfg,
            snapshot_dir,
            resolved: Arc::new(OnceLock::new()),
        }
    }

    /// The snapshot the skills surface serves. The resolution
    /// is filesystem work (a verified load, or a build plus a
    /// verified load) and belongs in a blocking task.
    fn snapshot(&self) -> Result<Arc<Snapshot>, ErrorData> {
        self.resolved
            .get_or_init(|| {
                crate::snapshot::serving_snapshot(&self.cfg, self.snapshot_dir.as_deref())
                    .map(Arc::new)
                    .map_err(|e| e.message)
            })
            .clone()
            .map_err(|message| ErrorData::internal_error(message, None))
    }
}

impl GunsmithServer {
    pub fn new(cfg: Config) -> Self {
        GunsmithServer {
            skills: SkillsState::new(cfg.clone(), None),
            cfg,
        }
    }

    pub fn with_skills_snapshot_dir(cfg: Config, dir: PathBuf) -> Self {
        GunsmithServer {
            skills: SkillsState::new(cfg.clone(), Some(dir)),
            cfg,
        }
    }
}

fn dispatch(cfg: &Config, name: &str, args: &Value) -> ops::OpResult {
    match name {
        "fleet_census" => ops::fleet_census(cfg),
        "fleet_member" => ops::fleet_member(cfg, args),
        "card_verify" => ops::card_verify(cfg, args),
        "card_regenerate" => ops::card_regenerate(cfg, args),
        "skill_census" => ops::skill_census(cfg),
        "skill_verify" => ops::skill_verify(cfg, args),
        "adapt_verify" => ops::adapt_verify(cfg, args),
        "artifact_register" => ops::artifact_register(cfg, args),
        "artifact_card_verify" => ops::artifact_card_verify(cfg, args),
        "artifact_gate_status" => ops::artifact_gate_status(cfg, args),
        "artifact_reconcile" => ops::artifact_reconcile(cfg, args),
        "task_contract_check" => ops::task_contract_check(cfg, args),
        "task_run_check" => ops::task_run_check(cfg, args),
        "extension_conformance_check" => ops::extension_conformance_check(cfg, args),
        "drift_report" => ops::drift_report(cfg, args),
        "surface_index" => ops::surface_index(cfg, args),
        "surface_fetch" => ops::surface_fetch(cfg, args),
        "catalogue_status" => ops::catalogue_status(cfg),
        "catalogue_queue" => ops::catalogue_queue(cfg, args),
        "catalogue_enrol" => ops::catalogue_enrol(cfg, args),
        "census_export" => crate::export::census_export(cfg, args),
        "xdg_conformance_check" => ops::xdg_conformance_check(cfg, args),
        "card_workflow" => ops::card_workflow(cfg, args),
        "skill_ingest" => ops::skill_ingest(cfg, args),
        "skill_reconcile" => ops::skill_reconcile(cfg, args),
        "skill_eval" => ops::skill_eval(cfg, args),
        "skill_validate" => ops::skill_validate(cfg, args),
        "skill_benchmark_record" => ops::skill_benchmark_record(cfg, args),
        "skill_sign" => ops::skill_sign(cfg, args),
        "skill_verify_signature" => ops::skill_verify_signature(cfg, args),
        "skill_export" => ops::skill_export(cfg, args),
        "skill_transition" => ops::skill_transition(cfg, args),
        "registry_verify" => ops::registry_verify(cfg, args),
        "skill_access_bundles" => ops::skill_access_bundles(cfg, args),
        "plugin_scaffold" => ops::plugin_scaffold(cfg, args),
        _ => Err(ops::Failure {
            code: "GUN-PARAMS",
            message: format!("unknown tool: {name}"),
            is_params: true,
        }),
    }
}

impl ServerHandler for GunsmithServer {
    fn get_info(&self) -> InitializeResult {
        let mut server_info = Implementation::default();
        server_info.name = "gunsmith".to_string();
        server_info.version = env!("CARGO_PKG_VERSION").to_string();
        let mut info = InitializeResult::default();
        info.protocol_version = ProtocolVersion::V_2026_07_28;
        let mut capabilities = ServerCapabilities::builder()
            .enable_tools()
            .enable_resources()
            .build();
        let mut extensions = ExtensionCapabilities::new();
        extensions.insert(app::UI_EXTENSION_ID.to_string(), app::extension_settings());
        // The Events extension (SEP-3415), poll mode: advertised
        // with an empty settings object — support declared, no
        // list-change notifications (the event type set is static).
        extensions.insert(events::EXTENSION_ID.to_string(), serde_json::Map::new());
        // The Skills extension (SEP-2640): advertised with an
        // empty settings object — support declared, no optional
        // features (directoryRead stays off).
        extensions.insert(skillserve::EXTENSION_ID.to_string(), serde_json::Map::new());
        capabilities.extensions = Some(extensions);
        info.capabilities = capabilities;
        info.server_info = server_info;
        info.instructions = Some(INSTRUCTIONS.to_string());
        info
    }

    fn supported_protocol_versions(&self) -> Cow<'static, [ProtocolVersion]> {
        Cow::Borrowed(&[ProtocolVersion::V_2026_07_28])
    }

    /// The extensions' methods arrive as custom requests
    /// (rmcp has no typed shape for extension methods). Events
    /// is poll mode only: `events/stream` and `events/subscribe`
    /// are refused with the same method-not-found the SDK's
    /// default returns, which is the spec's fallback for modes
    /// a server does not offer.
    async fn on_custom_request(
        &self,
        request: CustomRequest,
        _context: RequestContext<RoleServer>,
    ) -> Result<CustomResult, ErrorData> {
        let method = request.method.clone();
        match method.as_str() {
            "events/list" | "events/poll" => {
                let cfg = self.cfg.clone();
                let params = request.params.unwrap_or(Value::Null);
                let is_list = method == "events/list";
                let outcome = tokio::task::spawn_blocking(move || {
                    if is_list {
                        events::list(&cfg, &params)
                    } else {
                        events::poll(&cfg, &params)
                    }
                })
                .await;
                match outcome {
                    Ok(Ok(payload)) => Ok(CustomResult::new(payload)),
                    Ok(Err(e)) => Err(ErrorData::new(ErrorCode(e.code), e.message, e.data)),
                    Err(join) => Err(ErrorData::internal_error(
                        format!("events task failed: {join}"),
                        None,
                    )),
                }
            }
            "skills/list" | "skills/get" => {
                let skills = self.skills.clone();
                let params = request.params.unwrap_or(Value::Null);
                let is_list = method == "skills/list";
                let outcome = tokio::task::spawn_blocking(move || {
                    let snapshot = skills.snapshot()?;
                    let served = if is_list {
                        snapshot.list(&params, &Scope::All)
                    } else {
                        snapshot.get(&params, &Scope::All)
                    };
                    served.map_err(|e| ErrorData::new(ErrorCode(e.code), e.message, e.data))
                })
                .await;
                match outcome {
                    Ok(Ok(payload)) => Ok(CustomResult::new(payload)),
                    Ok(Err(e)) => Err(e),
                    Err(join) => Err(ErrorData::internal_error(
                        format!("skills task failed: {join}"),
                        None,
                    )),
                }
            }
            _ => Err(ErrorData::new(ErrorCode::METHOD_NOT_FOUND, method, None)),
        }
    }

    async fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        Ok(ListToolsResult {
            tools: tool_definitions(),
            ..Default::default()
        })
    }

    /// Resources: the Apps pilot's census-dashboard App
    /// resource (SEP-1865) plus every file of every served
    /// skill (SEP-2640's resource mapping). The dashboard
    /// rides the first page; the skill files paginate under
    /// it on the skills cursor.
    async fn list_resources(
        &self,
        request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListResourcesResult, ErrorData> {
        let first_page = request.as_ref().and_then(|p| p.cursor.as_ref()).is_none();
        let params = match request.and_then(|p| p.cursor) {
            Some(cursor) => json!({"cursor": cursor}),
            None => json!({}),
        };
        let skills = self.skills.clone();
        let outcome = tokio::task::spawn_blocking(move || {
            let snapshot = skills
                .snapshot()
                .map_err(|e| crate::skillserve::SkillError {
                    code: -32603,
                    message: e.message.to_string(),
                    data: None,
                })?;
            snapshot.list_resources(&params, &Scope::All)
        })
        .await;
        match outcome {
            Ok(Ok((mut resources, next_cursor))) => {
                if first_page {
                    resources.insert(0, app::dashboard_resource());
                    resources.insert(1, app::studio_resource());
                }
                Ok(ListResourcesResult {
                    resources,
                    next_cursor,
                    ..Default::default()
                })
            }
            Ok(Err(e)) => Err(ErrorData::new(ErrorCode(e.code), e.message, e.data)),
            Err(join) => Err(ErrorData::internal_error(
                format!("resources task failed: {join}"),
                None,
            )),
        }
    }

    async fn read_resource(
        &self,
        request: ReadResourceRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<rmcp::model::ReadResourceResponse, ErrorData> {
        if request.uri.starts_with("skill://") {
            // Skill files (SEP-2640): bytes move via the
            // extension's namespace; unknown URIs are -32602.
            let skills = self.skills.clone();
            let uri = request.uri.clone();
            let outcome = tokio::task::spawn_blocking(move || {
                let snapshot = skills.snapshot().map_err(|e| crate::skillserve::SkillError {
                    code: -32603,
                    message: e.message.to_string(),
                    data: None,
                })?;
                snapshot.read(&uri, &Scope::All)
            })
            .await;
            return match outcome {
                Ok(Ok(contents)) => Ok(ReadResourceResult::new(vec![contents]).into()),
                Ok(Err(e)) => Err(ErrorData::new(ErrorCode(e.code), e.message, e.data)),
                Err(join) => Err(ErrorData::internal_error(
                    format!("read task failed: {join}"),
                    None,
                )),
            };
        }
        if request.uri != app::DASHBOARD_URI && request.uri != app::CARD_STUDIO_URI {
            return Err(ErrorData::invalid_params(
                format!("unknown resource: {}", request.uri),
                None,
            ));
        }
        let uri = request.uri.clone();
        let cfg = self.cfg.clone();
        let outcome = tokio::task::spawn_blocking(move || {
            if uri == app::CARD_STUDIO_URI {
                app::render_card_studio(&cfg)
            } else {
                app::render_dashboard(&cfg)
            }
        })
        .await;
        match outcome {
            Ok(Ok(html)) => {
                Ok(
                    ReadResourceResult::new(vec![ResourceContents::TextResourceContents {
                        uri: if request.uri == app::CARD_STUDIO_URI {
                            app::CARD_STUDIO_URI.to_string()
                        } else {
                            app::DASHBOARD_URI.to_string()
                        },
                        mime_type: Some(app::APP_MIME_TYPE.to_string()),
                        text: html,
                        meta: Some(app::resource_ui_meta()),
                    }])
                    .into(),
                )
            }
            Ok(Err(failure)) => Err(ErrorData::internal_error(failure.message, None)),
            Err(join) => Err(ErrorData::internal_error(
                format!("render task failed: {join}"),
                None,
            )),
        }
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let name = request.name.to_string();
        let structured = output_schema_for(&name).is_some();
        let arguments = Value::Object(request.arguments.unwrap_or_default());
        let cfg = self.cfg.clone();
        let outcome = tokio::task::spawn_blocking(move || dispatch(&cfg, &name, &arguments)).await;
        match outcome {
            Ok(Ok(payload)) => {
                let text = serde_json::to_string_pretty(&payload).unwrap_or_default();
                let mut result = CallToolResult::success(vec![ContentBlock::text(text)]);
                // Structured carriage only where the tool declares
                // an output schema (see `output_schema_for`): the
                // same payload rides as `structuredContent`; the
                // text block is unchanged.
                if structured {
                    result.structured_content = Some(payload);
                }
                Ok(result.into())
            }
            Ok(Err(failure)) if failure.is_params => {
                Err(ErrorData::invalid_params(failure.message, None))
            }
            Ok(Err(failure)) => Ok(CallToolResult::error(vec![ContentBlock::text(
                serde_json::to_string(&json!({
                    "error": {"code": failure.code, "message": failure.message}
                }))
                .unwrap_or_default(),
            )])
            .into()),
            Err(join) => Err(ErrorData::internal_error(
                format!("tool task failed: {join}"),
                None,
            )),
        }
    }
}
