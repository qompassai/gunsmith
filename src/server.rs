//! The rmcp server: gunsmith's thirteen tools over [`crate::ops`],
//! plus two extension surfaces: the Events extension's poll-mode
//! methods (`events/list`, `events/poll`) over [`crate::events`],
//! and the Skills extension's delivery surface (`skills/list`,
//! `skills/get`, and the skill namespace's `resources/list` /
//! `resources/read`) over [`crate::skillserve`].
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
use std::sync::Arc;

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

const INSTRUCTIONS: &str = "Gunsmith — the fleet skill/agent-card manager. It keeps the \
    /opt fleet's agent cards true against the live servers they describe: fleet_census \
    calls the roll (every member, install state, card state), card_verify diffs one \
    member's committed card against its live tools/list field by field, surface_index \
    renders a member's live tool surface as a token-budget name index (full schemas stay \
    on the member), surface_fetch returns one tool's full schema whole plus a display-only \
    simplified rendering, card_regenerate \
    rebuilds a card from the live surface (the one consequential write; the repo copy \
    is staged, never committed), skill_census and skill_verify cover the estate's \
    skills (format + the surfaces they name), drift_report lists every \
    disagreement as one roll of failures. \
    census_export emits the whole census as one hash-identified snapshot document \
    (gunsmith-census-export/1: fleet census + card verdicts + surface budgets + \
    members' server.json documents verbatim + skill census + skill verify verdicts \
    + tool-overlap findings) — a general export of record, read-side only. The \
    fleet_census tool also carries an MCP Apps dashboard (the census \
    rendered as a ui:// App resource) for hosts that support \
    io.modelcontextprotocol/ui; the text census is complete without it. The \
    catalogue_* tools carry the \
    template-manager write path for the wannier catalogue: catalogue_status \
    reads entries, queue, and enrolment ledger; catalogue_queue queues a \
    supersession with the CELL-SHAPE gates it requires; catalogue_enrol lands \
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

/// `card_verify` returns one of three branch shapes (live diff,
/// CLI surface, unverifiable): the schema fixes the stable core
/// (`member` + `verdict` are always present), types the fields
/// each branch emits, and stays open where the branches diverge.
fn card_verify_output_schema() -> serde_json::Map<String, Value> {
    let mut map = serde_json::Map::new();
    map.insert("type".to_string(), json!("object"));
    map.insert(
        "properties".to_string(),
        json!({
            "member": {"type": "string"},
            "verdict": {"type": "string", "enum": ["agree", "cli-surface", "disagree", "unverifiable"]},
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

/// `skill_verify` returns one fixed shape (see `skills::verify`).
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
            "verdict": {"type": "string", "enum": ["malformed", "well-formed"]}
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
            "verdict"
        ]),
    );
    map.insert("additionalProperties".to_string(), json!(false));
    map
}

fn tool_definitions() -> Vec<Tool> {
    let specs: Vec<(&str, &str, serde_json::Map<String, Value>)> = vec![
        (
            "fleet_census",
            "Call the fleet roll: every member from the manifest + /opt layout, with install state (installed | dir-empty | no-dir), binary list, server.json facts, and file-level card state (present | stale-suspect | missing | malformed | disagreeing) with reasons.",
            schema(&[], &[]),
        ),
        (
            "fleet_member",
            "One member's full census detail on demand: the complete per-member object (roster source, manifest facts, bins, card facts with reasons, server.json facts) that fleet_census now summarizes index-first. Detail for one member is this call away; the census itself stays a routing view.",
            schema(&[("member", s())], &["member"]),
        ),
        (
            "card_verify",
            "Verify one member's committed agent card against its live surface: connect with the fleet session discipline (discover-first where required, era-guard -32022 read correctly, _meta inside params), take the live tools/list, and diff field by field (identity, versions, invocation, tool set both directions). CLI members are reported by their CLI surface, never spoken to as servers.",
            schema(&[("member", s())], &["member"]),
        ),
        (
            "card_regenerate",
            "Rebuild one member's agent card from its LIVE surface (derivation clause): writes the /opt/<name>/specs/agent-card.json (previous kept as a dated .bak), re-stamps server.json where the member ships one, and stages the repo copy in the member's mirror WITHOUT committing. Returns the field-level diff it made.",
            schema(&[("member", s())], &["member"]),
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
            "Queue a supersession for one catalogue entry (evaluate → queue; nothing in the catalogue tree changes). Kinds: pin-bump, payload-change, source-update, docs-pack, header-licence — each carries its required §7 gates. `evidence` names the census finding behind the update. A proposed_ref equal to the current ref is refused as an in-place edit (GUN-CAT-INPLACE).",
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
            "Land a queued supersession: the catalogue entry's ref moves to `new_ref` as a ref-move commit in the wannier tree, with an enrolment-ledger entry. Requires evidence for every gate the queue entry names (GUN-CAT-GATE-EVIDENCE), a catalogue still at the queued base ref (GUN-CAT-STALE-BASE), and a new_ref carrying the cell's wannier.yml (GUN-CAT-REF-INVALID). Gunsmith never runs a gate itself.",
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
            "census_export",
            "Emit the census as one snapshot document (format gunsmith-census-export/1): the snapshot envelope (generated_at, census tool + version, source_snapshot_id = sha256 over the canonical entries), the fleet census, per-member card_verify verdicts and surface_index budgets, each member's server.json of record verbatim, the skill census with per-skill verify verdicts, and pairwise tool-overlap findings (Jaccard over live tools/list names, threshold named in the document). Read-side only; a member that cannot be probed live is carried with its failure named, never dropped. `generated_at` may be pinned for a reproducible export.",
            schema(&[("generated_at", s())], &[]),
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
            if let Some(output_schema) = output_schema_for(name) {
                tool.output_schema = Some(Arc::new(output_schema));
            }
            tool
        })
        .collect()
}

pub struct GunsmithServer {
    cfg: Config,
}

impl GunsmithServer {
    pub fn new(cfg: Config) -> Self {
        GunsmithServer { cfg }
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
        "drift_report" => ops::drift_report(cfg, args),
        "surface_index" => ops::surface_index(cfg, args),
        "surface_fetch" => ops::surface_fetch(cfg, args),
        "catalogue_status" => ops::catalogue_status(cfg),
        "catalogue_queue" => ops::catalogue_queue(cfg, args),
        "catalogue_enrol" => ops::catalogue_enrol(cfg, args),
        "census_export" => crate::export::census_export(cfg, args),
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
                let cfg = self.cfg.clone();
                let params = request.params.unwrap_or(Value::Null);
                let is_list = method == "skills/list";
                let outcome = tokio::task::spawn_blocking(move || {
                    if is_list {
                        skillserve::list(&cfg, &params)
                    } else {
                        skillserve::get(&cfg, &params)
                    }
                })
                .await;
                match outcome {
                    Ok(Ok(payload)) => Ok(CustomResult::new(payload)),
                    Ok(Err(e)) => Err(ErrorData::new(ErrorCode(e.code), e.message, e.data)),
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
        let cfg = self.cfg.clone();
        let outcome =
            tokio::task::spawn_blocking(move || skillserve::list_resources(&cfg, &params)).await;
        match outcome {
            Ok(Ok((mut resources, next_cursor))) => {
                if first_page {
                    resources.insert(0, app::dashboard_resource());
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
            let cfg = self.cfg.clone();
            let uri = request.uri.clone();
            let outcome = tokio::task::spawn_blocking(move || skillserve::read(&cfg, &uri)).await;
            return match outcome {
                Ok(Ok(contents)) => Ok(ReadResourceResult::new(vec![contents]).into()),
                Ok(Err(e)) => Err(ErrorData::new(ErrorCode(e.code), e.message, e.data)),
                Err(join) => Err(ErrorData::internal_error(
                    format!("read task failed: {join}"),
                    None,
                )),
            };
        }
        if request.uri != app::DASHBOARD_URI {
            return Err(ErrorData::invalid_params(
                format!("unknown resource: {}", request.uri),
                None,
            ));
        }
        let cfg = self.cfg.clone();
        let outcome = tokio::task::spawn_blocking(move || app::render_dashboard(&cfg)).await;
        match outcome {
            Ok(Ok(html)) => {
                Ok(
                    ReadResourceResult::new(vec![ResourceContents::TextResourceContents {
                        uri: app::DASHBOARD_URI.to_string(),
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
