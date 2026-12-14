//! cardgen — the interactive agent-card generation workflow.
//!
//! ONE shared generation core for the card workflows of
//! gunsmith and bespoke: this file is authored once (gunsmith
//! is the place of record) and vendored byte-identically into
//! bespoke; the record of the vendoring lane carries the
//! diff/sha256 proof so the copies cannot silently drift.
//!
//! Three entry paths, one destination:
//! 1. `template` — start from a completed fleet card of record
//!    (cardgen/templates.json) and substitute the new server's
//!    facts.
//! 2. `category` — start from a category skeleton
//!    (cardgen/skeletons.json, filed under the MCP category
//!    selector's taxonomy, vendored as cardgen/catalog.json)
//!    and fill it in.
//! 3. `blank` — a completely new card, walked FIELD BY FIELD
//!    (Owner spec amendment, 2026-12-12 07:03 PT): one field
//!    at a time, a text entry for that field, and beside it a
//!    guidance panel carrying (a) estate best practices,
//!    (b) the published A2A standard for the field, and
//!    (c) examples copied from named real fleet cards. The
//!    panel toggles on and off; toggling never discards
//!    entered text (draft state lives outside the panel).
//!
//! Guidance is a DATA artefact (cardgen/guidance.json),
//! versioned with the generator — never strings scattered
//! through UI code — so the CLI wizard, the MCP tool, and the
//! Apps GUI render the same guidance and it is corrected in
//! one place.
//!
//! A draft is a JSON file. Every surface (this module's CLI
//! wizard, the `card_workflow` MCP tool, the card-studio App)
//! reads and writes the same draft shape, so a card drafted
//! in one surface can be finished in another.
//!
//! Generated cards render in the fleet profile shape (the
//! same shape `card::build_card` emits) and must pass
//! [`validate_card`] — the structural/profile validation
//! carrying the §9-extended field set (provider.url,
//! documentationUrl, card-level url) — before any surface
//! will write them out.

use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};

use crate::Config;

/// The fleet MCP-over-stdio binding URI (fleet profile §1).
pub const MCP_BINDING_URI: &str = "https://qompass.ai/extensions/mcp-interface/v1";
/// The socket-activated binding URN (fleet profile, mesmer).
pub const SOCKET_BINDING_URI: &str = "urn:ntranch:mcp-interface:socket-activated:v1";
/// The extension description carried by every fleet card.
pub const EXTENSION_DESCRIPTION: &str = "This agent's interface is MCP over stdio, not A2A. The card is a capability manifest and discovery record, not an A2A endpoint declaration; no A2A endpoint exists for this agent. The params carry the invocation facts a client config generator needs to wire this server from the card alone.";
/// Generator stamp written into generated cards.
pub const GENERATOR: &str = "cardgen-workflow 1";

const TEMPLATES_JSON: &str = include_str!("../cardgen/templates.json");
const SKELETONS_JSON: &str = include_str!("../cardgen/skeletons.json");
const GUIDANCE_JSON: &str = include_str!("../cardgen/guidance.json");
const CATALOG_JSON: &str = include_str!("../cardgen/catalog.json");

/// Scalar fields the blank path walks, in card order. Skills
/// are walked as a group loop after these (guidance entries
/// `skills.*`); `capabilities` closes the walk.
pub const WALK_FIELDS: &[&str] = &[
    "name",
    "description",
    "version",
    "provider.organization",
    "provider.url",
    "documentationUrl",
    "url",
    "interface.command",
    "interface.protocolBinding",
    "interface.protocolVersion",
    "registryName",
    "defaultInputModes",
    "defaultOutputModes",
    "capabilities",
];

/// The skill subfields the walk prompts for, per group.
pub const SKILL_FIELDS: &[&str] = &[
    "skills.id",
    "skills.name",
    "skills.description",
    "skills.tags",
    "skills.examples",
];

fn parse(s: &str) -> Value {
    serde_json::from_str(s).unwrap_or_else(|_| json!({}))
}

/// The vendored category taxonomy (selector's catalog).
pub fn taxonomy() -> Value {
    parse(CATALOG_JSON)
}

/// Completed templates of record.
pub fn templates() -> Vec<Value> {
    parse(TEMPLATES_JSON)
        .get("templates")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

/// Category skeletons.
pub fn skeletons() -> Vec<Value> {
    parse(SKELETONS_JSON)
        .get("skeletons")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

/// The guidance artefact, whole.
pub fn guidance() -> Value {
    parse(GUIDANCE_JSON)
}

/// Guidance for one field, if the artefact carries it.
pub fn guidance_for(field: &str) -> Option<Value> {
    guidance()
        .get("fields")
        .and_then(Value::as_array)?
        .iter()
        .find(|f| f.get("field").and_then(Value::as_str) == Some(field))
        .cloned()
}

/// The catalogue every surface renders: paths, templates
/// (metadata only), categories with their skeletons, and the
/// guidance field list.
pub fn catalog() -> Value {
    let temps: Vec<Value> = templates()
        .iter()
        .map(|t| {
            json!({
                "id": t.get("id"),
                "name": t.get("name"),
                "source": t.get("source"),
            })
        })
        .collect();
    let skels: Vec<Value> = skeletons()
        .iter()
        .map(|sk| {
            json!({
                "category": sk.get("category"),
                "label": sk.get("label"),
                "subcategories": sk.get("subcategories"),
                "provenance": sk.get("provenance"),
                "skill_groups": sk.get("skill_groups"),
                "provider_organizations": sk.get("provider_organizations"),
            })
        })
        .collect();
    json!({
        "paths": [
            {"id": "template", "name": "Completed template",
             "description": "Start from a finished fleet card of record and substitute the new server's facts."},
            {"id": "category", "name": "New card by category",
             "description": "Pick a category; start from its templated skeleton and fill it in."},
            {"id": "blank", "name": "Completely new card",
             "description": "Field-by-field entry with a toggleable guidance panel (best practices, the A2A standard, real examples)."},
        ],
        "templates": temps,
        "categories": taxonomy().get("categories").cloned().unwrap_or(json!([])),
        "skeletons": skels,
        "walk_fields": WALK_FIELDS,
        "skill_fields": SKILL_FIELDS,
        "guidance_fields": guidance().get("fields").and_then(Value::as_array)
            .map(|fs| fs.iter().filter_map(|f| f.get("field").and_then(Value::as_str).map(str::to_string)).collect::<Vec<_>>())
            .unwrap_or_default(),
    })
}

// ----------------------------------------------------------------
// Drafts

fn s_field(fields: &Map<String, Value>, key: &str) -> String {
    fields
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string()
}

fn skill_from_json(sk: &Value) -> Value {
    json!({
        "id": sk.get("id").and_then(Value::as_str).unwrap_or(""),
        "name": sk.get("name").and_then(Value::as_str).unwrap_or(""),
        "description": sk.get("description").and_then(Value::as_str).unwrap_or(""),
        "tags": sk.get("tags").cloned().unwrap_or(json!(["mcp"])),
        "examples": sk.get("examples").cloned().unwrap_or(json!([])),
    })
}

fn base_draft(path: &str, source: &str) -> Value {
    json!({
        "kind": "cardgen-draft/1",
        "path": path,
        "source": source,
        "guidance_visible": true,
        "fields": {},
        "skills": [],
        "tools": [],
        "transport": "stdio",
    })
}

fn fields_from_card(card: &Value) -> Map<String, Value> {
    let mut f = Map::new();
    let get = |k: &str| card.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    f.insert("name".into(), json!(get("name")));
    f.insert("description".into(), json!(get("description")));
    f.insert("version".into(), json!(get("version")));
    f.insert(
        "provider.organization".into(),
        json!(
            card.pointer("/provider/organization")
                .and_then(Value::as_str)
                .unwrap_or("")
        ),
    );
    f.insert(
        "provider.url".into(),
        json!(
            card.pointer("/provider/url")
                .and_then(Value::as_str)
                .unwrap_or("")
        ),
    );
    f.insert("documentationUrl".into(), json!(get("documentationUrl")));
    let iface = card
        .get("supportedInterfaces")
        .and_then(Value::as_array)
        .and_then(|a| a.first())
        .cloned()
        .unwrap_or(json!({}));
    let command = iface
        .get("url")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    f.insert("url".into(), json!(get("url")));
    f.insert("interface.command".into(), json!(command));
    f.insert(
        "interface.protocolBinding".into(),
        json!(
            iface
                .get("protocolBinding")
                .and_then(Value::as_str)
                .unwrap_or(MCP_BINDING_URI)
        ),
    );
    f.insert(
        "interface.protocolVersion".into(),
        json!(
            iface
                .get("protocolVersion")
                .and_then(Value::as_str)
                .unwrap_or("1.0")
        ),
    );
    let params = card
        .pointer("/capabilities/extensions/0/params")
        .cloned()
        .unwrap_or(json!({}));
    f.insert(
        "registryName".into(),
        json!(
            params
                .get("registryName")
                .and_then(Value::as_str)
                .unwrap_or("")
        ),
    );
    let modes = |k: &str| -> String {
        card.get(k)
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .unwrap_or_else(|| "application/json".to_string())
    };
    f.insert("defaultInputModes".into(), json!(modes("defaultInputModes")));
    f.insert(
        "defaultOutputModes".into(),
        json!(modes("defaultOutputModes")),
    );
    f
}

/// Path 1: a draft seeded from a completed template card.
pub fn draft_from_template(template_id: &str) -> Result<Value, String> {
    let t = templates()
        .into_iter()
        .find(|t| t.get("id").and_then(Value::as_str) == Some(template_id))
        .ok_or_else(|| format!("unknown template: {template_id}"))?;
    let card = t
        .get("card")
        .cloned()
        .ok_or_else(|| format!("template {template_id} carries no card"))?;
    let mut d = base_draft("template", template_id);
    d["fields"] = Value::Object(fields_from_card(&card));
    d["skills"] = Value::Array(
        card.get("skills")
            .and_then(Value::as_array)
            .map(|a| a.iter().map(skill_from_json).collect())
            .unwrap_or_default(),
    );
    let params = card
        .pointer("/capabilities/extensions/0/params")
        .cloned()
        .unwrap_or(json!({}));
    d["tools"] = params.get("tools").cloned().unwrap_or(json!([]));
    d["transport"] = params
        .pointer("/invocation/transport")
        .cloned()
        .unwrap_or(json!("stdio"));
    Ok(d)
}

/// Path 2: a draft seeded from a category skeleton.
pub fn draft_from_category(category: &str) -> Result<Value, String> {
    let sk = skeletons()
        .into_iter()
        .find(|sk| sk.get("category").and_then(Value::as_str) == Some(category))
        .ok_or_else(|| format!("unknown category: {category}"))?;
    let mut d = base_draft("category", category);
    let mut f = Map::new();
    let org = sk
        .get("provider_organizations")
        .and_then(Value::as_array)
        .and_then(|a| a.first())
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    f.insert("provider.organization".into(), json!(org));
    f.insert(
        "provider.url".into(),
        json!(if org == "Nice Thoughts Ranch" {
            "https://github.com/NTRanch"
        } else {
            "https://qompass.ai"
        }),
    );
    f.insert("interface.protocolBinding".into(), json!(MCP_BINDING_URI));
    f.insert("interface.protocolVersion".into(), json!("1.0"));
    f.insert("defaultInputModes".into(), json!("application/json"));
    f.insert("defaultOutputModes".into(), json!("application/json"));
    d["fields"] = Value::Object(f);
    d["skills"] = Value::Array(
        sk.get("skill_groups")
            .and_then(Value::as_array)
            .map(|gs| {
                gs.iter()
                    .map(|g| {
                        json!({
                            "id": g.get("id").cloned().unwrap_or(json!("")),
                            "name": g.get("name").cloned().unwrap_or(json!("")),
                            "description": g.get("description_template").cloned().unwrap_or(json!("")),
                            "tags": g.get("tags").cloned().unwrap_or(json!(["mcp"])),
                            "examples": g.get("examples").cloned().unwrap_or(json!([])),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default(),
    );
    Ok(d)
}

/// Path 3: a completely new card — empty fields, one empty
/// skill group, guidance panel visible by default.
pub fn draft_blank() -> Value {
    let mut d = base_draft("blank", "");
    let mut f = Map::new();
    f.insert("interface.protocolBinding".into(), json!(MCP_BINDING_URI));
    f.insert("interface.protocolVersion".into(), json!("1.0"));
    d["fields"] = Value::Object(f);
    d["skills"] = json!([{
        "id": "", "name": "", "description": "",
        "tags": ["mcp"], "examples": [],
    }]);
    d
}

/// Set one field on a draft. `field` is a WALK_FIELDS entry,
/// `skills.<n>.<sub>` for skill subfields (sub in
/// id|name|description|tags|examples; tags/examples are
/// comma/newline-split into arrays), or `guidance_visible`.
pub fn set_field(draft: &mut Value, field: &str, value: &str) -> Result<(), String> {
    if field == "guidance_visible" {
        draft["guidance_visible"] = json!(value == "on" || value == "true");
        return Ok(());
    }
    if let Some(rest) = field.strip_prefix("skills.") {
        let mut parts = rest.splitn(2, '.');
        let idx: usize = parts
            .next()
            .and_then(|p| p.parse().ok())
            .ok_or_else(|| format!("bad skill index in field: {field}"))?;
        let sub = parts.next().ok_or_else(|| format!("bad skill field: {field}"))?;
        let skills = draft
            .get_mut("skills")
            .and_then(Value::as_array_mut)
            .ok_or("draft carries no skills array")?;
        while skills.len() <= idx {
            skills.push(json!({"id":"","name":"","description":"","tags":["mcp"],"examples":[]}));
        }
        match sub {
            "tags" => {
                skills[idx]["tags"] = json!(
                    value
                        .split(',')
                        .map(|t| t.trim().to_string())
                        .filter(|t| !t.is_empty())
                        .collect::<Vec<_>>()
                );
            }
            "examples" => {
                skills[idx]["examples"] = json!(
                    value
                        .lines()
                        .map(|t| t.trim().to_string())
                        .filter(|t| !t.is_empty())
                        .collect::<Vec<_>>()
                );
            }
            "id" | "name" | "description" => {
                skills[idx][sub] = json!(value);
            }
            _ => return Err(format!("unknown skill subfield: {sub}")),
        }
        return Ok(());
    }
    if !WALK_FIELDS.contains(&field) && field != "registryName" {
        return Err(format!("unknown field: {field}"));
    }
    let fields = draft
        .get_mut("fields")
        .and_then(Value::as_object_mut)
        .ok_or("draft carries no fields object")?;
    fields.insert(field.to_string(), json!(value));
    Ok(())
}

// ----------------------------------------------------------------
// Validation + rendering

fn split_modes(s: &str) -> Vec<String> {
    let v: Vec<String> = s
        .split(',')
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty())
        .collect();
    if v.is_empty() {
        vec!["application/json".to_string()]
    } else {
        v
    }
}

/// Structural problems with a draft (empty = ready to render).
pub fn validate_draft(draft: &Value) -> Vec<String> {
    let mut problems = Vec::new();
    let empty = Map::new();
    let fields = draft
        .get("fields")
        .and_then(Value::as_object)
        .unwrap_or(&empty);
    for req in [
        "name",
        "description",
        "version",
        "provider.organization",
        "provider.url",
        "documentationUrl",
        "interface.command",
        "registryName",
    ] {
        if s_field(fields, req).trim().is_empty() {
            problems.push(format!("missing required field: {req}"));
        }
    }
    let binding = s_field(fields, "interface.protocolBinding");
    if binding != MCP_BINDING_URI && binding != SOCKET_BINDING_URI {
        problems.push(format!(
            "interface.protocolBinding is not a fleet binding: {binding}"
        ));
    }
    let pv = s_field(fields, "interface.protocolVersion");
    let pv_ok = {
        let mut it = pv.split('.');
        matches!((it.next(), it.next(), it.next()),
            (Some(a), Some(b), None) if !a.is_empty() && b.chars().all(|c| c.is_ascii_digit()))
    };
    if !pv_ok {
        problems.push(format!(
            "interface.protocolVersion must be Major.Minor, got: {pv}"
        ));
    }
    let skills = draft
        .get("skills")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    if skills.is_empty() {
        problems.push("card carries no skills".to_string());
    }
    for (i, sk) in skills.iter().enumerate() {
        for sub in ["id", "name", "description"] {
            if sk.get(sub).and_then(Value::as_str).unwrap_or("").trim().is_empty() {
                problems.push(format!("skills.{i}.{sub} is empty"));
            }
        }
        let tags = sk.get("tags").and_then(Value::as_array);
        if tags.map(|t| t.is_empty()).unwrap_or(true) {
            problems.push(format!("skills.{i}.tags is empty"));
        }
    }
    problems
}

/// Render a draft to a finished card. Fails with the problem
/// list when the draft is incomplete.
pub fn render_card(draft: &Value, date: &str) -> Result<Value, Vec<String>> {
    let problems = validate_draft(draft);
    if !problems.is_empty() {
        return Err(problems);
    }
    let empty = Map::new();
    let fields = draft
        .get("fields")
        .and_then(Value::as_object)
        .unwrap_or(&empty);
    let g = |k: &str| s_field(fields, k);
    let command = g("interface.command");
    let url = {
        let u = g("url");
        if u.is_empty() { command.clone() } else { u }
    };
    let binding = g("interface.protocolBinding");
    let transport = draft
        .get("transport")
        .and_then(Value::as_str)
        .unwrap_or("stdio")
        .to_string();
    let mut invocation = json!({
        "args": [],
        "command": command,
        "protocolEra": "2026-07-28",
        "transport": transport,
    });
    if transport == "socket-activated"
        && let Some(sock) = draft.get("socket").and_then(Value::as_str)
    {
        invocation["socket"] = json!(sock);
    }
    let skills: Vec<Value> = draft
        .get("skills")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .map(|sk| {
                    let mut out = json!({
                        "id": sk.get("id").cloned().unwrap_or(json!("")),
                        "name": sk.get("name").cloned().unwrap_or(json!("")),
                        "description": sk.get("description").cloned().unwrap_or(json!("")),
                        "tags": sk.get("tags").cloned().unwrap_or(json!(["mcp"])),
                    });
                    let ex = sk.get("examples").and_then(Value::as_array);
                    if let Some(ex) = ex
                        && !ex.is_empty()
                    {
                        out["examples"] = json!(ex);
                    }
                    out
                })
                .collect()
        })
        .unwrap_or_default();
    Ok(json!({
        "name": g("name"),
        "description": g("description"),
        "version": g("version"),
        "provider": {
            "organization": g("provider.organization"),
            "url": g("provider.url"),
        },
        "documentationUrl": g("documentationUrl"),
        "url": url,
        "capabilities": {
            "extensions": [{
                "uri": binding,
                "required": false,
                "description": EXTENSION_DESCRIPTION,
                "params": {
                    "implementation": "rmcp",
                    "interface": "mcp",
                    "invocation": invocation,
                    "registryName": g("registryName"),
                    "tools": draft.get("tools").cloned().unwrap_or(json!([])),
                    "generatedFrom": {
                        "generator": GENERATOR,
                        "date": date,
                        "sourceCommit": "",
                    },
                },
            }],
            "pushNotifications": false,
            "streaming": false,
        },
        "defaultInputModes": split_modes(&g("defaultInputModes")),
        "defaultOutputModes": split_modes(&g("defaultOutputModes")),
        "skills": skills,
        "supportedInterfaces": [{
            "url": command,
            "protocolBinding": binding,
            "protocolVersion": g("interface.protocolVersion"),
        }],
    }))
}

/// The structural/profile validation a finished card must
/// pass — the fleet profile checks (agent-cards skill
/// §Validation 3) carrying the §9-extended field set
/// (provider.url, documentationUrl, card-level url present).
/// Empty result = pass.
pub fn validate_card(card: &Value) -> Vec<String> {
    let mut problems = Vec::new();
    for req in [
        "name",
        "description",
        "version",
        "provider",
        "documentationUrl",
        "url",
        "capabilities",
        "defaultInputModes",
        "defaultOutputModes",
        "skills",
        "supportedInterfaces",
    ] {
        if card.get(req).is_none() {
            problems.push(format!("missing top-level field: {req}"));
        }
    }
    if card.get("stateTransitionHistory").is_some()
        || card
            .get("capabilities")
            .and_then(|c| c.get("stateTransitionHistory"))
            .is_some()
    {
        problems.push("stateTransitionHistory present (not an A2A v1.0 field)".into());
    }
    let provider = card.get("provider").cloned().unwrap_or(json!({}));
    for sub in ["organization", "url"] {
        if provider
            .get(sub)
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .is_empty()
        {
            problems.push(format!("provider.{sub} missing or empty"));
        }
    }
    let ifaces = card
        .get("supportedInterfaces")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    if ifaces.len() != 1 {
        problems.push(format!(
            "supportedInterfaces must carry exactly one entry, found {}",
            ifaces.len()
        ));
    }
    let skills = card
        .get("skills")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    if skills.is_empty() {
        problems.push("skills is empty".into());
    }
    for (i, sk) in skills.iter().enumerate() {
        for sub in ["id", "name", "description", "tags"] {
            if sk.get(sub).is_none() {
                problems.push(format!("skills.{i} missing {sub}"));
            }
        }
    }
    // Join invariant (card side): interface url == invocation
    // command, registryName present.
    let params = card
        .pointer("/capabilities/extensions/0/params")
        .cloned()
        .unwrap_or(json!({}));
    let cmd = params
        .pointer("/invocation/command")
        .and_then(Value::as_str)
        .unwrap_or("");
    let iface_url = ifaces
        .first()
        .and_then(|i| i.get("url"))
        .and_then(Value::as_str)
        .unwrap_or("");
    if !cmd.is_empty() && cmd != iface_url {
        problems.push(format!(
            "join invariant: interface url ({iface_url}) != invocation.command ({cmd})"
        ));
    }
    if params
        .get("registryName")
        .and_then(Value::as_str)
        .unwrap_or("")
        .is_empty()
    {
        problems.push("extension params.registryName missing".into());
    }
    problems
}

// ----------------------------------------------------------------
// Draft persistence — the shared state every surface uses.

/// The drafts directory under the server's data dir.
pub fn drafts_dir(cfg: &Config) -> PathBuf {
    cfg.data_dir.join("cardgen-drafts")
}

/// Resolve a draft argument: an explicit path wins; otherwise
/// `<data_dir>/cardgen-drafts/<id>.json`.
pub fn draft_path(cfg: &Config, id_or_path: &str) -> PathBuf {
    if id_or_path.contains('/') || id_or_path.ends_with(".json") {
        PathBuf::from(id_or_path)
    } else {
        drafts_dir(cfg).join(format!("{id_or_path}.json"))
    }
}

pub fn save_draft(cfg: &Config, id_or_path: &str, draft: &Value) -> Result<PathBuf, String> {
    let path = draft_path(cfg, id_or_path);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("mkdir {}: {e}", parent.display()))?;
    }
    let text = serde_json::to_string_pretty(draft).map_err(|e| e.to_string())?;
    std::fs::write(&path, text).map_err(|e| format!("write {}: {e}", path.display()))?;
    Ok(path)
}

pub fn load_draft(cfg: &Config, id_or_path: &str) -> Result<Value, String> {
    let path = draft_path(cfg, id_or_path);
    let text =
        std::fs::read_to_string(&path).map_err(|e| format!("read {}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("parse {}: {e}", path.display()))
}

// ----------------------------------------------------------------
// The workflow op — one action dispatch behind the MCP tool
// and the CLI's non-interactive actions.

fn arg_str(args: &Value, key: &str) -> String {
    args.get(key).and_then(Value::as_str).unwrap_or("").to_string()
}

/// Actions: catalog | templates | categories | guidance
/// (field) | start (path + template/category + draft) | set
/// (draft + field + value) | show (draft) | review (draft) |
/// finish (draft + out? + date?) — finish validates, renders,
/// validates the card, and writes it when `out` is given.
pub fn workflow(cfg: &Config, args: &Value) -> Result<Value, String> {
    let action = arg_str(args, "action");
    match action.as_str() {
        "catalog" => Ok(catalog()),
        "templates" => Ok(json!({"templates": catalog()["templates"]})),
        "categories" => Ok(json!({
            "categories": taxonomy().get("categories").cloned().unwrap_or(json!([])),
            "skeletons": catalog()["skeletons"],
        })),
        "guidance" => {
            let field = arg_str(args, "field");
            if field.is_empty() {
                Ok(guidance())
            } else {
                guidance_for(&field).ok_or_else(|| format!("no guidance for field: {field}"))
            }
        }
        "start" => {
            let path = arg_str(args, "path");
            let mut draft = match path.as_str() {
                "template" => draft_from_template(&arg_str(args, "template"))?,
                "category" => draft_from_category(&arg_str(args, "category"))?,
                "blank" => draft_blank(),
                other => return Err(format!("unknown path: {other}")),
            };
            if let Some(fields) = args.get("fields").and_then(Value::as_object) {
                for (k, v) in fields {
                    if let Some(s) = v.as_str() {
                        set_field(&mut draft, k, s)?;
                    }
                }
            }
            let id = {
                let given = arg_str(args, "draft");
                if given.is_empty() {
                    format!(
                        "draft-{}",
                        std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .map(|d| d.as_millis())
                            .unwrap_or(0)
                    )
                } else {
                    given
                }
            };
            let written = save_draft(cfg, &id, &draft)?;
            Ok(json!({"draft": id, "path": written.display().to_string(), "draft_state": draft}))
        }
        "set" => {
            let id = arg_str(args, "draft");
            let mut draft = load_draft(cfg, &id)?;
            set_field(&mut draft, &arg_str(args, "field"), &arg_str(args, "value"))?;
            let written = save_draft(cfg, &id, &draft)?;
            Ok(json!({"draft": id, "path": written.display().to_string(), "draft_state": draft}))
        }
        "show" => {
            let id = arg_str(args, "draft");
            Ok(json!({"draft": id, "draft_state": load_draft(cfg, &id)?}))
        }
        "review" => {
            let id = arg_str(args, "draft");
            let draft = load_draft(cfg, &id)?;
            Ok(json!({
                "draft": id,
                "problems": validate_draft(&draft),
                "draft_state": draft,
            }))
        }
        "finish" => {
            let id = arg_str(args, "draft");
            let draft = load_draft(cfg, &id)?;
            let date = {
                let d = arg_str(args, "date");
                if d.is_empty() { "2026-12-12".to_string() } else { d }
            };
            let card = render_card(&draft, &date).map_err(|ps| ps.join("; "))?;
            let problems = validate_card(&card);
            if !problems.is_empty() {
                return Err(format!(
                    "generated card fails validation: {}",
                    problems.join("; ")
                ));
            }
            let mut out = json!({"draft": id, "card": card, "valid": true});
            let out_path = arg_str(args, "out");
            if !out_path.is_empty() {
                let text = serde_json::to_string_pretty(&card).map_err(|e| e.to_string())?;
                std::fs::write(&out_path, text)
                    .map_err(|e| format!("write {out_path}: {e}"))?;
                out["written"] = json!(out_path);
            }
            Ok(out)
        }
        other => Err(format!("unknown card_workflow action: {other}")),
    }
}

// ----------------------------------------------------------------
// The interactive wizard — the TUI surface: a terminal flow
// over stdin/stdout (the repos' CLI idiom), scriptable by
// construction. Prompts read lines; `!guide` at any prompt
// toggles the guidance panel WITHOUT consuming the answer
// (the pending field is re-prompted; everything already
// entered lives in the draft, untouched by the toggle).

fn print_guidance(out: &mut dyn Write, field: &str) {
    if let Some(g) = guidance_for(field) {
        let _ = writeln!(out, "  -- guidance: {field} --");
        let _ = writeln!(
            out,
            "  best practice: {}",
            g.get("practice").and_then(Value::as_str).unwrap_or("")
        );
        let _ = writeln!(
            out,
            "  standard (A2A): {}",
            g.get("standard").and_then(Value::as_str).unwrap_or("")
        );
        if let Some(examples) = g.get("examples").and_then(Value::as_array) {
            for e in examples {
                let _ = writeln!(
                    out,
                    "  example ({}): {}",
                    e.get("source").and_then(Value::as_str).unwrap_or("?"),
                    e.get("value")
                        .map(|v| v.to_string())
                        .unwrap_or_default()
                );
            }
        }
        if let Some(note) = g.get("examples_note").and_then(Value::as_str) {
            let _ = writeln!(out, "  examples: {note}");
        }
    }
}

/// Prompt for one field; returns the entered line (empty =
/// keep the draft's current value). A `!guide` line returns
/// the toggle sentinel instead of an answer.
fn prompt_field(
    input: &mut dyn BufRead,
    out: &mut dyn Write,
    draft: &Value,
    field: &str,
    current: &str,
) -> Result<String, String> {
    if draft
        .get("guidance_visible")
        .and_then(Value::as_bool)
        .unwrap_or(true)
    {
        print_guidance(out, field);
    }
    let _ = write!(out, "{field} [{current}]: ");
    let _ = out.flush();
    let mut line = String::new();
    input
        .read_line(&mut line)
        .map_err(|e| format!("read: {e}"))?;
    let line = line.trim().to_string();
    if line == "!guide" {
        return Ok("\u{1}guide".to_string());
    }
    Ok(line)
}

/// Run the wizard. `start_path` is template|category|blank;
/// `start_arg` the template id or category id. Reads answers
/// from `input`, writes prompts to `out`, saves the draft to
/// `draft_ref` after every field, and on `done` at review
/// writes the card to `out_path`. Returns the finish report.
#[allow(clippy::too_many_arguments)] // the wizard parameters are its CLI surface contract
pub fn run_wizard(
    cfg: &Config,
    start_path: &str,
    start_arg: &str,
    draft_ref: &str,
    out_path: &Path,
    date: &str,
    input: &mut dyn BufRead,
    out: &mut dyn Write,
) -> Result<Value, String> {
    let mut draft = match start_path {
        "template" => draft_from_template(start_arg)?,
        "category" => draft_from_category(start_arg)?,
        _ => draft_blank(),
    };
    fn read_answer(
        input: &mut dyn BufRead,
        out: &mut dyn Write,
        draft: &mut Value,
        field: &str,
        current: &str,
    ) -> Result<String, String> {
        loop {
            let a = prompt_field(input, out, draft, field, current)?;
            if a == "\u{1}guide" {
                let now = draft
                    .get("guidance_visible")
                    .and_then(Value::as_bool)
                    .unwrap_or(true);
                draft["guidance_visible"] = json!(!now);
                let _ = writeln!(out, "guidance {}", if now { "off" } else { "on" });
                continue;
            }
            return Ok(a);
        }
    }

    // Field walk (every path walks the same fields; template
    // and category paths carry seeded values as defaults —
    // Enter keeps the seeded value).
    let fields_snapshot: Vec<String> = WALK_FIELDS.iter().map(|s| s.to_string()).collect();
    for field in &fields_snapshot {
        if field == "capabilities" {
            continue; // rendered from the entered facts, not typed
        }
        let current = draft
            .get("fields")
            .and_then(|f| f.get(field))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let answer = read_answer(input, out, &mut draft, field, &current)?;
        if !answer.is_empty() {
            set_field(&mut draft, field, &answer)?;
        }
        save_draft(cfg, draft_ref, &draft)?;
    }
    // Skills loop: walk each seeded group, then offer more.
    let mut idx = 0usize;
    loop {
        let existing = draft
            .get("skills")
            .and_then(Value::as_array)
            .map(|a| a.len())
            .unwrap_or(0);
        if idx >= existing {
            let _ = write!(out, "add a skill group? [y/N]: ");
            let _ = out.flush();
            let mut line = String::new();
            input.read_line(&mut line).map_err(|e| e.to_string())?;
            if line.trim() != "y" {
                break;
            }
        }
        for sub in SKILL_FIELDS {
            let short = sub.trim_start_matches("skills.");
            let key = format!("skills.{idx}.{short}");
            let current = draft
                .get("skills")
                .and_then(Value::as_array)
                .and_then(|a| a.get(idx))
                .map(|sk| match *sub {
                    "skills.tags" | "skills.examples" => sk
                        .get(short)
                        .and_then(Value::as_array)
                        .map(|a| {
                            a.iter()
                                .filter_map(Value::as_str)
                                .collect::<Vec<_>>()
                                .join(", ")
                        })
                        .unwrap_or_default(),
                    _ => sk
                        .get(short)
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string(),
                })
                .unwrap_or_default();
            let answer = read_answer(input, out, &mut draft, sub, &current)?;
            if !answer.is_empty() {
                set_field(&mut draft, &key, &answer)?;
            }
            save_draft(cfg, draft_ref, &draft)?;
        }
        idx += 1;
    }
    // Review pass: `edit <field>`, `!guide`, `done`.
    loop {
        let problems = validate_draft(&draft);
        let _ = writeln!(out, "review: {} problem(s)", problems.len());
        for p in &problems {
            let _ = writeln!(out, "  - {p}");
        }
        let _ = write!(out, "review [done | edit <field> | !guide]: ");
        let _ = out.flush();
        let mut line = String::new();
        input.read_line(&mut line).map_err(|e| e.to_string())?;
        let line = line.trim().to_string();
        if line == "!guide" {
            let now = draft
                .get("guidance_visible")
                .and_then(Value::as_bool)
                .unwrap_or(true);
            draft["guidance_visible"] = json!(!now);
            save_draft(cfg, draft_ref, &draft)?;
            continue;
        }
        if let Some(field) = line.strip_prefix("edit ") {
            let field = field.trim().to_string();
            let current = draft
                .get("fields")
                .and_then(|f| f.get(&field))
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let answer = read_answer(input, out, &mut draft, &field, &current)?;
            if !answer.is_empty() {
                set_field(&mut draft, &field, &answer)?;
            }
            save_draft(cfg, draft_ref, &draft)?;
            continue;
        }
        if line == "done" {
            break;
        }
        if line.is_empty() && problems.is_empty() {
            break;
        }
    }
    let card = render_card(&draft, date).map_err(|ps| ps.join("; "))?;
    let problems = validate_card(&card);
    if !problems.is_empty() {
        return Err(format!(
            "generated card fails validation: {}",
            problems.join("; ")
        ));
    }
    let text = serde_json::to_string_pretty(&card).map_err(|e| e.to_string())?;
    std::fs::write(out_path, text).map_err(|e| format!("write {}: {e}", out_path.display()))?;
    Ok(json!({
        "written": out_path.display().to_string(),
        "draft": draft_ref,
        "valid": true,
        "card": card,
    }))
}
