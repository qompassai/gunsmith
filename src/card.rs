//! Agent-card law: what a card declares, how a live surface is
//! diffed against it field by field, and how a card is rebuilt
//! from the live surface (the repo standard's derivation
//! clause, mechanised).
//!
//! A card declares its tool surface two ways in the fleet's
//! profile: an explicit `params.tools` array (mesmer's shape),
//! or tool names grouped in `skills[]` descriptions as trailing
//! parenthetical lists (the docs-pass shape). Both are read;
//! regeneration writes the explicit array and rebuilds the
//! groupings so the two can never drift apart again.
//!
//! A server with several launch shapes (fathom: one binary,
//! many `--profile` launches) declares them under
//! `params.profiles`: one entry per launch, each with its own
//! invocation args and the exact tool set that launch serves.
//! On such a card the declared surface is the union of the
//! profile sets, `params.tools` mirrors that union, and
//! verification enumerates every declared launch and diffs its
//! own set — no launch's tools are taken on another launch's
//! word, and the default launch cannot understate the server.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};

use crate::client::LiveSurface;
use crate::fleet::Member;

pub const MCP_EXTENSION_URI: &str = "https://qompass.ai/extensions/mcp-interface/v1";
pub const CLI_EXTENSION_URI: &str = "https://qompass.ai/extensions/cli-interface/v1";
const EXTENSION_DESCRIPTION: &str = "This agent's interface is MCP over stdio, not A2A. \
The card is a capability manifest and discovery record, not an A2A endpoint declaration; \
no A2A endpoint exists for this agent. The params carry the invocation facts a client \
config generator needs to wire this server from the card alone.";

/// The extension params object of a card (the fleet profile
/// carries exactly one extension entry).
pub fn extension_params(card: &Value) -> Option<&serde_json::Map<String, Value>> {
    card.get("capabilities")?
        .get("extensions")?
        .as_array()?
        .first()?
        .get("params")?
        .as_object()
}

/// The tool names a card declares: the union of its launch
/// profiles' sets when it declares profiles, else the explicit
/// `params.tools` when present, else the parenthetical groups
/// in skill descriptions.
pub fn declared_tools(card: &Value) -> BTreeSet<String> {
    let profiles = declared_profiles(card);
    if !profiles.is_empty() {
        let mut out = BTreeSet::new();
        for p in &profiles {
            out.extend(p.tools.iter().cloned());
        }
        return out;
    }
    let mut out = BTreeSet::new();
    if let Some(tools) = extension_params(card)
        .and_then(|p| p.get("tools"))
        .and_then(Value::as_array)
    {
        for t in tools {
            if let Some(s) = t.as_str() {
                out.insert(s.to_string());
            }
        }
        if !out.is_empty() {
            return out;
        }
    }
    if let Some(skills) = card.get("skills").and_then(Value::as_array) {
        for skill in skills {
            if let Some(desc) = skill.get("description").and_then(Value::as_str) {
                for name in parenthetical_tools(desc) {
                    out.insert(name);
                }
            }
        }
    }
    out
}

/// One launch profile a card declares under `params.profiles`:
/// a name, the invocation args of that launch, and the exact
/// tool set the launch serves.
#[derive(Debug, Clone, PartialEq)]
pub struct ProfileDecl {
    pub name: String,
    pub args: Vec<String>,
    pub tools: BTreeSet<String>,
}

/// The launch profiles a card declares (`params.profiles`), in
/// declaration order. Empty for single-launch cards. Entries
/// without a name are not declarations and are skipped.
pub fn declared_profiles(card: &Value) -> Vec<ProfileDecl> {
    let mut out = Vec::new();
    let Some(profiles) = extension_params(card)
        .and_then(|p| p.get("profiles"))
        .and_then(Value::as_array)
    else {
        return out;
    };
    for entry in profiles {
        let name = entry
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        if name.is_empty() {
            continue;
        }
        let args = entry
            .get("invocation")
            .and_then(|i| i.get("args"))
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default();
        let tools = entry
            .get("tools")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default();
        out.push(ProfileDecl { name, args, tools });
    }
    out
}

/// Tool groups as declared by a card: skill id → its tools
/// (from the description parentheticals).
pub fn declared_groups(card: &Value) -> Vec<(String, String, String, BTreeSet<String>)> {
    let mut groups = Vec::new();
    if let Some(skills) = card.get("skills").and_then(Value::as_array) {
        for skill in skills {
            let id = skill
                .get("id")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let name = skill
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let desc = skill
                .get("description")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let tools = parenthetical_tools(&desc).into_iter().collect();
            groups.push((id, name, desc, tools));
        }
    }
    groups
}

/// Extract tool names from trailing parenthetical lists in a
/// skill description: "… (tool_a, tool_b)." → {tool_a, tool_b}.
fn parenthetical_tools(desc: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = desc;
    while let Some(open) = rest.find('(') {
        let Some(close) = rest[open..].find(')') else {
            break;
        };
        let inner = &rest[open + 1..open + close];
        let candidates: Vec<&str> = inner.split(',').map(str::trim).collect();
        if !candidates.is_empty()
            && candidates
                .iter()
                .all(|c| is_tool_name(c.trim_end_matches('.')))
        {
            for c in candidates {
                out.push(c.trim_end_matches('.').to_string());
            }
        }
        rest = &rest[open + close + 1..];
    }
    out
}

fn is_tool_name(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 80
        && s.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        && s.chars().next().is_some_and(|c| c.is_ascii_lowercase())
}

/// One field of a verify diff.
#[derive(Debug, Clone)]
pub struct FieldDiff {
    pub field: String,
    pub card: Option<String>,
    pub live: Option<String>,
    /// match | disagree | card-only | live-only
    pub verdict: String,
}

impl FieldDiff {
    pub fn to_json(&self) -> Value {
        json!({
            "field": self.field,
            "card": self.card,
            "live": self.live,
            "verdict": self.verdict,
        })
    }
}

fn diff(field: &str, card: Option<String>, live: Option<String>) -> FieldDiff {
    let verdict = match (&card, &live) {
        (Some(c), Some(l)) if c == l => "match",
        (Some(_), Some(_)) => "disagree",
        (Some(_), None) => "card-only",
        (None, Some(_)) => "live-only",
        (None, None) => "match",
    };
    FieldDiff {
        field: field.to_string(),
        card,
        live,
        verdict: verdict.to_string(),
    }
}

/// Diff a member's committed card against its live surface,
/// field by field. Pure: the caller fetches the surface.
pub fn verify(member: &Member, live: &LiveSurface) -> Vec<FieldDiff> {
    let mut out = Vec::new();
    let Some(card) = member.card.value.as_ref() else {
        return out;
    };
    let params = extension_params(card);
    // Server identity. Card names are display titles ("Meister")
    // where serverInfo names are machine names ("meister"): the
    // comparison is case-insensitive, the reported values are
    // the originals.
    let card_name = card.get("name").and_then(Value::as_str).map(str::to_string);
    let live_name = if live.server_name.is_empty() {
        None
    } else {
        Some(live.server_name.clone())
    };
    let name_verdict = match (&card_name, &live_name) {
        (Some(c), Some(l)) if c.eq_ignore_ascii_case(l) => "match",
        (Some(_), Some(_)) => "disagree",
        (Some(_), None) => "card-only",
        (None, Some(_)) => "live-only",
        (None, None) => "match",
    };
    out.push(FieldDiff {
        field: "server.name".to_string(),
        card: card_name,
        live: live_name,
        verdict: name_verdict.to_string(),
    });
    // Version: card vs live serverInfo, and card vs server.json.
    let live_version = if live.server_version.is_empty() {
        None
    } else {
        Some(live.server_version.clone())
    };
    out.push(diff(
        "version (card vs live)",
        card.get("version")
            .and_then(Value::as_str)
            .map(str::to_string),
        live_version.clone(),
    ));
    if let Some(sj) = &member.server_json {
        out.push(diff(
            "version (card vs server.json)",
            card.get("version")
                .and_then(Value::as_str)
                .map(str::to_string),
            sj.get("version")
                .and_then(Value::as_str)
                .map(str::to_string),
        ));
        out.push(diff(
            "registryName (card vs server.json)",
            params
                .and_then(|p| p.get("registryName"))
                .and_then(Value::as_str)
                .map(str::to_string),
            sj.get("name").and_then(Value::as_str).map(str::to_string),
        ));
    }
    // Invocation command must be the binary actually spawned.
    out.push(diff(
        "invocation.command",
        params
            .and_then(|p| p.get("invocation"))
            .and_then(|i| i.get("command"))
            .and_then(Value::as_str)
            .map(str::to_string),
        Some(live.invoked_command.clone()),
    ));
    out.push(diff(
        "invocation.protocolEra",
        params
            .and_then(|p| p.get("invocation"))
            .and_then(|i| i.get("protocolEra"))
            .and_then(Value::as_str)
            .map(str::to_string),
        Some(live.protocol_version.clone()),
    ));
    // Tool surface: set diff in both directions.
    let declared = declared_tools(card);
    let live_tools: BTreeSet<String> = live.tools.iter().map(|t| t.name.clone()).collect();
    for t in live_tools.difference(&declared) {
        out.push(FieldDiff {
            field: format!("tool {t}"),
            card: None,
            live: Some("served".to_string()),
            verdict: "live-only".to_string(),
        });
    }
    for t in declared.difference(&live_tools) {
        out.push(FieldDiff {
            field: format!("tool {t}"),
            card: Some("declared".to_string()),
            live: None,
            verdict: "card-only".to_string(),
        });
    }
    if declared == live_tools {
        out.push(FieldDiff {
            field: "tools (set)".to_string(),
            card: Some(format!("{} tools", declared.len())),
            live: Some(format!("{} tools", live_tools.len())),
            verdict: "match".to_string(),
        });
    }
    out
}

/// Diff a profiled card against the live surfaces of every
/// launch it declares. `primary` is the surface fetched under
/// the card's top-level invocation; identity, version, and
/// invocation fields are judged against it through the same
/// field law as a single-launch card ([`verify`], with the card
/// projected onto the primary profile's declared set). Every
/// other declared profile is set-diffed against its own launch.
/// The card's explicit `params.tools` array, when present, must
/// equal the union of the profile sets, so the summary array
/// and the per-launch declarations cannot drift apart.
pub fn verify_profiles(
    member: &Member,
    primary: &LiveSurface,
    profiles: &[(ProfileDecl, LiveSurface)],
) -> Vec<FieldDiff> {
    let mut out = Vec::new();
    let Some(card) = member.card.value.as_ref() else {
        return out;
    };
    let primary_idx = profiles
        .iter()
        .position(|(d, _)| d.args == primary.invoked_args);
    if primary_idx.is_none() && !profiles.is_empty() {
        out.push(FieldDiff {
            field: "profiles (card invocation covered)".to_string(),
            card: Some(format!(
                "profiles: {}",
                profiles
                    .iter()
                    .map(|(d, _)| d.name.clone())
                    .collect::<Vec<_>>()
                    .join(", ")
            )),
            live: Some(format!(
                "invocation args: {}",
                primary.invoked_args.join(" ")
            )),
            verdict: "disagree".to_string(),
        });
    }
    let skip = primary_idx.or_else(|| (!profiles.is_empty()).then_some(0));
    // Project the card onto the primary profile's declared set
    // and run the single-launch field law over it.
    if let Some(&i) = skip.as_ref() {
        let decl = &profiles[i].0;
        let mut projected = member.clone();
        if let Some(value) = projected.card.value.as_mut()
            && let Some(params) = value
                .pointer_mut("/capabilities/extensions/0/params")
                .and_then(Value::as_object_mut)
        {
            params.insert(
                "tools".to_string(),
                Value::Array(decl.tools.iter().map(|t| json!(t)).collect()),
            );
            params.remove("profiles");
        }
        let mut diffs = verify(&projected, primary);
        for d in &mut diffs {
            if d.field.starts_with("tool ") || d.field == "tools (set)" {
                d.field = format!("{} [profile {}]", d.field, decl.name);
            }
        }
        out.extend(diffs);
    }
    // Every other declared profile against its own launch.
    for (i, (decl, live)) in profiles.iter().enumerate() {
        if Some(i) == skip {
            continue;
        }
        let live_tools: BTreeSet<String> = live.tools.iter().map(|t| t.name.clone()).collect();
        for t in live_tools.difference(&decl.tools) {
            out.push(FieldDiff {
                field: format!("tool {t} [profile {}]", decl.name),
                card: None,
                live: Some("served".to_string()),
                verdict: "live-only".to_string(),
            });
        }
        for t in decl.tools.difference(&live_tools) {
            out.push(FieldDiff {
                field: format!("tool {t} [profile {}]", decl.name),
                card: Some("declared".to_string()),
                live: None,
                verdict: "card-only".to_string(),
            });
        }
        if decl.tools == live_tools {
            out.push(FieldDiff {
                field: format!("tools (set) [profile {}]", decl.name),
                card: Some(format!("{} tools", decl.tools.len())),
                live: Some(format!("{} tools", live_tools.len())),
                verdict: "match".to_string(),
            });
        }
    }
    // The summary array, when the card carries one, must equal
    // the union of the declared profile sets.
    if let Some(arr) = extension_params(card)
        .and_then(|p| p.get("tools"))
        .and_then(Value::as_array)
    {
        let listed: BTreeSet<String> = arr
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_string)
            .collect();
        let union: BTreeSet<String> = profiles
            .iter()
            .flat_map(|(d, _)| d.tools.iter().cloned())
            .collect();
        out.push(FieldDiff {
            field: "tools (params.tools vs profiles union)".to_string(),
            card: Some(format!("{} tools", listed.len())),
            live: Some(format!("{} tools", union.len())),
            verdict: if listed == union {
                "match".to_string()
            } else {
                "disagree".to_string()
            },
        });
    }
    out
}

/// Whether a verify diff set counts as agreement: no `disagree`,
/// no `live-only`/`card-only` on tool fields, invocation and
/// versions matching. (Name case/format differences are
/// reported but the server.name field compares loosely — see
/// the normalisation in [`verify`]'s caller if needed.)
pub fn agrees(diffs: &[FieldDiff]) -> bool {
    diffs.iter().all(|d| d.verdict == "match")
}

/// One launch profile's live surface, handed to [`build_card`]
/// by a profiled regeneration: the profile's name, the args its
/// launch was fetched under, and that launch's surface.
pub struct ProfileSurface {
    pub name: String,
    pub args: Vec<String>,
    pub surface: LiveSurface,
}

/// Skill groupings for a profiled card: one group per launch
/// profile, holding the tools that profile serves beyond every
/// profile before it (the profiles partition the union; a
/// profile that adds nothing — a `full` launch after its packs
/// — gets no group). Prose is donated by the existing group
/// named for the profile (`<name>-pack`), else, for the first
/// group, by the existing group its delta overlaps most; the
/// trailing parenthetical always carries the group's current
/// tools, re-derived from the live surface.
fn profile_skills(member: &Member, existing: &Value, profiles: &[ProfileSurface]) -> Vec<Value> {
    let groups = declared_groups(existing);
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut skills = Vec::new();
    for (i, prof) in profiles.iter().enumerate() {
        let mine: BTreeSet<String> = prof.surface.tools.iter().map(|t| t.name.clone()).collect();
        let delta: Vec<String> = mine.difference(&seen).cloned().collect();
        seen.extend(mine.iter().cloned());
        if delta.is_empty() {
            continue;
        }
        let delta_set: BTreeSet<String> = delta.iter().cloned().collect();
        let donor = groups
            .iter()
            .find(|(id, _, _, _)| id == &prof.name || id == &format!("{}-pack", prof.name))
            .or_else(|| {
                if i == 0 {
                    // The core group: an existing group wholly
                    // inside the delta (the old core group,
                    // whose tools the first launch still
                    // serves), else the largest overlap.
                    groups
                        .iter()
                        .filter(|(_, _, _, tools)| tools.is_subset(&delta_set))
                        .max_by_key(|(_, _, _, tools)| tools.len())
                        .or_else(|| {
                            groups.iter().max_by_key(|(_, _, _, tools)| {
                                tools.intersection(&delta_set).count()
                            })
                        })
                } else {
                    None
                }
            });
        let (id, name, prose) = match donor {
            Some((id, name, desc, _)) => {
                let prose = desc.split('(').next().unwrap_or("").trim().to_string();
                (id.clone(), name.clone(), prose)
            }
            None => {
                let id = if i == 0 {
                    format!("{}-core", member.name)
                } else {
                    format!("{}-pack", prof.name)
                };
                let name = if i == 0 {
                    "Core profile".to_string()
                } else {
                    format!("{} pack", prof.name)
                };
                let prose = if i == 0 {
                    "Served by every launch; a default launch serves exactly these tools"
                        .to_string()
                } else {
                    format!(
                        "Launch profile {} serves these tools beyond the launches before it",
                        prof.name
                    )
                };
                (id, name, prose)
            }
        };
        skills.push(json!({
            "id": id,
            "name": name,
            "description": format!("{} ({}).", prose.trim_end_matches('.'), delta.join(", ")),
            "tags": ["mcp"],
        }));
    }
    skills
}

/// The top-level description of a profiled card. Donated card
/// prose is NOT carried: it was written for an earlier census
/// and states that census's counts (fathom's donated prose
/// still claimed a 208-tool catalog over a 273-tool binary).
/// The profiled description states only what the live surfaces
/// just measured, over the member's server.json description.
fn profile_description(
    member: &Member,
    live: &LiveSurface,
    profiles: &[ProfileSurface],
    union: &BTreeSet<String>,
    name: &str,
) -> String {
    let base = member
        .server_json
        .as_ref()
        .and_then(|sj| sj.get("description"))
        .and_then(Value::as_str)
        .map(str::to_string)
        .unwrap_or_else(|| format!("{name} — fleet member (card regenerated by gunsmith)."));
    let others: Vec<&str> = profiles
        .iter()
        .filter(|p| p.args != live.invoked_args)
        .map(|p| p.name.as_str())
        .collect();
    format!(
        "{base} Serving is profile-scoped: the default launch serves {} tools; \
         the other declared launches ({}) serve their own profile surfaces; together \
         the declared profiles cover the complete {}-tool catalog. Every launch \
         profile is declared under params.profiles with its own invocation and tool \
         set; each skill below declares one profile group's tools.",
        live.tools.len(),
        others.join(", "),
        union.len(),
    )
}

/// Rebuild a member's card from its live surface. The existing
/// card (when present) donates its prose — description,
/// provider, documentationUrl, skill groupings for surviving
/// tools; every machine-checked field is regenerated and the
/// result is stamped per the repo standard §5. When `profiles`
/// carries the member's launch profiles (each fetched live),
/// the card declares them all: `params.tools` is their union,
/// `params.profiles` their per-launch sets, and the groupings
/// and description are rebuilt from the measured surfaces.
pub fn build_card(
    member: &Member,
    live: &LiveSurface,
    profiles: Option<&[ProfileSurface]>,
    source_commit: &str,
    date: &str,
    generator: &str,
) -> Value {
    let existing = member.card.value.clone().unwrap_or_else(|| json!({}));
    let profiled: &[ProfileSurface] = match profiles {
        Some(p) if !p.is_empty() => p,
        _ => &[],
    };
    let live_tools: BTreeSet<String> = if profiled.is_empty() {
        live.tools.iter().map(|t| t.name.clone()).collect()
    } else {
        profiled
            .iter()
            .flat_map(|p| p.surface.tools.iter().map(|t| t.name.clone()))
            .collect()
    };
    let mut tool_desc: BTreeMap<String, String> = live
        .tools
        .iter()
        .map(|t| (t.name.clone(), t.description.clone()))
        .collect();
    for p in profiled {
        for t in &p.surface.tools {
            tool_desc
                .entry(t.name.clone())
                .or_insert_with(|| t.description.clone());
        }
    }

    // Skill groupings: keep the existing groups for surviving
    // tools; ungrouped live tools collect into one named group.
    // A profiled card groups by launch profile instead.
    let mut skills: Vec<Value> = Vec::new();
    if !profiled.is_empty() {
        skills.extend(profile_skills(member, &existing, profiled));
    }
    if profiled.is_empty() {
        let mut grouped: BTreeSet<String> = BTreeSet::new();
        for (id, name, desc, tools) in declared_groups(&existing) {
            let surviving: Vec<String> = tools.intersection(&live_tools).cloned().collect();
            if surviving.is_empty() {
                continue;
            }
            for t in &surviving {
                grouped.insert(t.clone());
            }
            let prose = desc.split('(').next().unwrap_or("").trim().to_string();
            let prose = if prose.is_empty() {
                format!("Tools: {}", surviving.join(", "))
            } else {
                format!(
                    "{} ({}).",
                    prose.trim_end_matches('.'),
                    surviving.join(", ")
                )
            };
            skills.push(json!({
                "id": id,
                "name": name,
                "description": prose,
                "tags": ["mcp"],
            }));
        }
        let ungrouped: Vec<String> = live_tools.difference(&grouped).cloned().collect();
        if !ungrouped.is_empty() {
            let desc = ungrouped
                .iter()
                .map(|t| {
                    let d = tool_desc.get(t).cloned().unwrap_or_default();
                    let first = d.split('.').next().unwrap_or("").trim();
                    if first.is_empty() {
                        t.clone()
                    } else {
                        format!("{t}: {first}")
                    }
                })
                .collect::<Vec<_>>()
                .join("; ");
            skills.push(json!({
                "id": format!("{}-surface", member.name),
                "name": format!("{} surface", member.name),
                "description": format!("{} ({}).", desc, ungrouped.join(", ")),
                "tags": ["mcp"],
            }));
        }
        if skills.is_empty() {
            // A server with live tools but no prior grouping: one
            // group per tool keeps the card honest and complete.
            for t in &live_tools {
                let d = tool_desc.get(t).cloned().unwrap_or_default();
                skills.push(json!({
                    "id": t,
                    "name": t,
                    "description": format!("{} ({}).", d.split('.').next().unwrap_or(t), t),
                    "tags": ["mcp"],
                }));
            }
        }
    }

    let version = if !live.server_version.is_empty() {
        live.server_version.clone()
    } else {
        member
            .server_json
            .as_ref()
            .and_then(|sj| sj.get("version"))
            .and_then(Value::as_str)
            .unwrap_or("0.0.0")
            .to_string()
    };
    let registry_name = member
        .server_json
        .as_ref()
        .and_then(|sj| sj.get("name"))
        .and_then(Value::as_str)
        .map(str::to_string)
        .or_else(|| {
            extension_params(&existing)
                .and_then(|p| p.get("registryName"))
                .and_then(Value::as_str)
                .map(str::to_string)
        });
    let mut params = json!({
        "implementation": "rmcp",
        "interface": "mcp",
        "invocation": {
            "args": live.invoked_args,
            "command": live.invoked_command,
            "protocolEra": live.protocol_version,
            "transport": live.transport,
        },
        "tools": live_tools.iter().collect::<Vec<_>>(),
        "generatedFrom": {
            "sourceCommit": source_commit,
            "date": date,
            "generator": generator,
        },
    });
    if !profiled.is_empty() {
        params["profiles"] = Value::Array(
            profiled
                .iter()
                .map(|p| {
                    json!({
                        "name": p.name,
                        "invocation": {
                            "args": p.args,
                            "command": p.surface.invoked_command,
                            "protocolEra": p.surface.protocol_version,
                            "transport": p.surface.transport,
                        },
                        "tools": p
                            .surface
                            .tools
                            .iter()
                            .map(|t| t.name.clone())
                            .collect::<Vec<_>>(),
                    })
                })
                .collect(),
        );
    }
    if let Some(rn) = &registry_name {
        params["registryName"] = json!(rn);
    }
    if live.transport == "socket-activated"
        && let Some(sock) = &live.socket_path
    {
        params["invocation"]["socket"] = json!(sock);
    }
    // Every other key in the existing params is hand-authored
    // (an a2a block, a profiles list): carry it over unchanged.
    if let (Some(old), Some(new)) = (extension_params(&existing), params.as_object_mut()) {
        for (key, value) in old {
            new.entry(key.as_str()).or_insert_with(|| value.clone());
        }
    }
    let name = existing
        .get("name")
        .and_then(Value::as_str)
        .map(str::to_string)
        .unwrap_or_else(|| {
            let mut n = live.server_name.clone();
            if let Some(first) = n.get_mut(0..1) {
                first.make_ascii_uppercase();
            }
            n
        });
    let description = existing
        .get("description")
        .and_then(Value::as_str)
        .map(str::to_string)
        .or_else(|| {
            member
                .server_json
                .as_ref()
                .and_then(|sj| sj.get("description"))
                .and_then(Value::as_str)
                .map(str::to_string)
        })
        .unwrap_or_else(|| format!("{name} — fleet member (card regenerated by gunsmith)."));
    let description = if !profiled.is_empty() {
        profile_description(member, live, profiled, &live_tools, &name)
    } else {
        description
    };
    let mut card = json!({
        "name": name,
        "description": description,
        "version": version,
        "capabilities": {
            "extensions": [{
                "uri": MCP_EXTENSION_URI,
                "required": false,
                "description": EXTENSION_DESCRIPTION,
                "params": params,
            }],
            "pushNotifications": false,
            "streaming": false,
        },
        "defaultInputModes": ["application/json"],
        "defaultOutputModes": ["application/json"],
        "skills": skills,
        "supportedInterfaces": [{
            "url": live.invoked_command,
            "protocolBinding": MCP_EXTENSION_URI,
            "protocolVersion": "1.0",
        }],
    });
    if let Some(provider) = existing.get("provider") {
        card["provider"] = provider.clone();
    }
    if let Some(doc) = existing.get("documentationUrl") {
        card["documentationUrl"] = doc.clone();
    }
    card
}

/// Stamp (or re-stamp) a server.json with the generated-from
/// provenance object (repo standard §5). Version follows the
/// live surface when known.
pub fn stamp_server_json(
    existing: &Value,
    live: &LiveSurface,
    registry_name: &str,
    source_commit: &str,
    date: &str,
    generator: &str,
) -> Value {
    let mut out = existing.clone();
    if !live.server_version.is_empty() {
        out["version"] = json!(live.server_version);
    }
    let key = format!("{registry_name}/generated-from");
    let stamp = json!({
        "sourceCommit": source_commit,
        "date": date,
        "generator": generator,
    });
    let meta = out
        .as_object_mut()
        .expect("server.json is an object")
        .entry("_meta".to_string())
        .or_insert_with(|| json!({}));
    let meta = meta.as_object_mut().expect("_meta is an object");
    let provided = meta
        .entry("io.modelcontextprotocol.registry/publisher-provided".to_string())
        .or_insert_with(|| json!({}));
    if let Some(obj) = provided.as_object_mut() {
        obj.insert(key, stamp);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn declared_tools_from_parentheticals() {
        let card = json!({
            "skills": [
                {"id": "a", "name": "A", "description": "Do things (alpha_one, alpha_two)."},
                {"id": "b", "name": "B", "description": "Other (beta_one)."},
                {"id": "c", "name": "C", "description": "No tools here (just prose, really)."}
            ]
        });
        let tools = declared_tools(&card);
        assert!(tools.contains("alpha_one"));
        assert!(tools.contains("alpha_two"));
        assert!(tools.contains("beta_one"));
        assert_eq!(tools.len(), 3);
    }

    #[test]
    fn declared_tools_prefers_explicit_array() {
        let card = json!({
            "capabilities": {"extensions": [{"params": {"tools": ["x_one", "x_two"]}}]},
            "skills": [{"id": "a", "name": "A", "description": "Prose (ignored_tool)."}]
        });
        let tools = declared_tools(&card);
        assert_eq!(tools.len(), 2);
        assert!(tools.contains("x_one"));
    }

    fn fixture_member(card: Value) -> Member {
        Member {
            name: "fathom".to_string(),
            roster_source: "manifest".to_string(),
            manifest_commit: None,
            manifest_note: None,
            opt_dir: std::path::PathBuf::from("/opt/fathom"),
            install_state: crate::fleet::InstallState::Installed,
            bins: vec!["fathom".to_string()],
            card: crate::fleet::CardFacts {
                path: None,
                state: "present".to_string(),
                reasons: vec![],
                value: Some(card),
                interface: Some("mcp".to_string()),
            },
            server_json: Some(json!({
                "name": "ai.qompass/fathom",
                "version": "0.2.0",
                "description": "Fixture server."
            })),
            server_json_path: None,
            root: None,
            colocated: Vec::new(),
            specs_dir: std::path::PathBuf::from("/opt/fathom/specs"),
        }
    }

    fn fixture_surface(args: &[&str], tools: &[&str]) -> LiveSurface {
        LiveSurface {
            server_name: "fathom".to_string(),
            server_version: "0.2.0".to_string(),
            protocol_version: "2026-07-28".to_string(),
            session: "discover".to_string(),
            transport: "stdio".to_string(),
            invoked_command: "/opt/fathom/bin/fathom".to_string(),
            invoked_args: args.iter().map(|s| s.to_string()).collect(),
            socket_path: None,
            tools: tools
                .iter()
                .map(|t| crate::client::ToolSurface {
                    name: t.to_string(),
                    description: format!("{t} does things."),
                    raw: json!({}),
                })
                .collect(),
        }
    }

    fn profiled_card() -> Value {
        json!({
            "name": "Fathom",
            "version": "0.2.0",
            "capabilities": {"extensions": [{"params": {
                "registryName": "ai.qompass/fathom",
                "invocation": {"command": "/opt/fathom/bin/fathom", "args": ["serve"], "protocolEra": "2026-07-28", "transport": "stdio"},
                "tools": ["alpha_one", "beta_one", "core_one"],
                "profiles": [
                    {"name": "core", "invocation": {"command": "/opt/fathom/bin/fathom", "args": ["serve"], "protocolEra": "2026-07-28", "transport": "stdio"}, "tools": ["core_one"]},
                    {"name": "extra", "invocation": {"command": "/opt/fathom/bin/fathom", "args": ["--profile", "extra", "serve"], "protocolEra": "2026-07-28", "transport": "stdio"}, "tools": ["alpha_one", "beta_one", "core_one"]}
                ]
            }}]},
            "skills": []
        })
    }

    #[test]
    fn declared_tools_unions_profiles() {
        let tools = declared_tools(&profiled_card());
        assert_eq!(tools.len(), 3);
        assert!(tools.contains("alpha_one"));
        assert!(tools.contains("core_one"));
        // The profiles govern even when the summary array lies:
        // verify_profiles flags that drift separately.
        let mut lying = profiled_card();
        lying["capabilities"]["extensions"][0]["params"]["tools"] = json!(["zzz_tool"]);
        assert_eq!(declared_tools(&lying).len(), 3);
    }

    #[test]
    fn declared_profiles_parses_and_skips_nameless() {
        let decls = declared_profiles(&profiled_card());
        assert_eq!(decls.len(), 2);
        assert_eq!(decls[0].name, "core");
        assert_eq!(decls[1].args, vec!["--profile", "extra", "serve"]);
        let mut card = profiled_card();
        card["capabilities"]["extensions"][0]["params"]["profiles"]
            .as_array_mut()
            .unwrap()
            .push(json!({"invocation": {"args": []}, "tools": ["ghost_tool"]}));
        assert_eq!(declared_profiles(&card).len(), 2);
    }

    #[test]
    fn verify_profiles_agrees_when_every_launch_matches() {
        let card = profiled_card();
        let decls = declared_profiles(&card);
        let member = fixture_member(card);
        let primary = fixture_surface(&["serve"], &["core_one"]);
        let extra = fixture_surface(
            &["--profile", "extra", "serve"],
            &["alpha_one", "beta_one", "core_one"],
        );
        let profiles = vec![
            (decls[0].clone(), primary.clone()),
            (decls[1].clone(), extra),
        ];
        let diffs = verify_profiles(&member, &primary, &profiles);
        assert!(agrees(&diffs), "{diffs:?}");
        let sets = diffs
            .iter()
            .filter(|d| d.field.starts_with("tools (set)"))
            .count();
        assert_eq!(sets, 2, "{diffs:?}");
    }

    #[test]
    fn verify_profiles_flags_pack_drift_both_ways() {
        let card = profiled_card();
        let decls = declared_profiles(&card);
        let member = fixture_member(card);
        let primary = fixture_surface(&["serve"], &["core_one"]);
        // The extra launch serves an undeclared tool.
        let extra = fixture_surface(
            &["--profile", "extra", "serve"],
            &["alpha_one", "beta_one", "core_one", "sneaky_tool"],
        );
        let profiles = vec![
            (decls[0].clone(), primary.clone()),
            (decls[1].clone(), extra),
        ];
        let diffs = verify_profiles(&member, &primary, &profiles);
        assert!(!agrees(&diffs));
        assert!(
            diffs
                .iter()
                .any(|d| d.field == "tool sneaky_tool [profile extra]" && d.verdict == "live-only")
        );
        // And the mirror image: a declared tool the launch
        // does not serve.
        let extra = fixture_surface(&["--profile", "extra", "serve"], &["alpha_one", "core_one"]);
        let profiles = vec![
            (decls[0].clone(), primary.clone()),
            (decls[1].clone(), extra),
        ];
        let diffs = verify_profiles(&member, &primary, &profiles);
        assert!(!agrees(&diffs));
        assert!(
            diffs
                .iter()
                .any(|d| d.field == "tool beta_one [profile extra]" && d.verdict == "card-only")
        );
    }

    #[test]
    fn verify_profiles_flags_union_mismatch() {
        let mut card = profiled_card();
        card["capabilities"]["extensions"][0]["params"]["tools"] = json!(["core_one"]);
        let decls = declared_profiles(&card);
        let member = fixture_member(card);
        let primary = fixture_surface(&["serve"], &["core_one"]);
        let extra = fixture_surface(
            &["--profile", "extra", "serve"],
            &["alpha_one", "beta_one", "core_one"],
        );
        let profiles = vec![
            (decls[0].clone(), primary.clone()),
            (decls[1].clone(), extra),
        ];
        let diffs = verify_profiles(&member, &primary, &profiles);
        assert!(!agrees(&diffs));
        assert!(diffs.iter().any(
            |d| d.field == "tools (params.tools vs profiles union)" && d.verdict == "disagree"
        ));
    }

    #[test]
    fn verify_profiles_flags_uncovered_invocation() {
        let card = profiled_card();
        let decls = declared_profiles(&card);
        let member = fixture_member(card);
        // The card's own invocation (bare serve) is declared by
        // no profile: only the extra profile is checked.
        let primary = fixture_surface(&["serve"], &["core_one"]);
        let extra = fixture_surface(
            &["--profile", "extra", "serve"],
            &["alpha_one", "beta_one", "core_one"],
        );
        let profiles = vec![(decls[1].clone(), extra)];
        let diffs = verify_profiles(&member, &primary, &profiles);
        assert!(!agrees(&diffs));
        assert!(diffs
            .iter()
            .any(|d| d.field == "profiles (card invocation covered)" && d.verdict == "disagree"));
    }

    #[test]
    fn build_card_writes_profiles_union_and_partition() {
        let member = fixture_member(json!({
            "name": "Fathom",
            "description": "Stale prose (claims 208 tools).",
            "skills": [
                {"id": "core-spine", "name": "Core evidence spine (default profile: core)", "description": "Served by every launch; a default launch (core_one)."},
                {"id": "extra-pack", "name": "Extra pack (profile: core + extra)", "description": "Launch pack extra adds things (alpha_one, beta_one, core_one)."}
            ]
        }));
        let primary = fixture_surface(&["serve"], &["core_one"]);
        let extra = fixture_surface(
            &["--profile", "extra", "serve"],
            &["alpha_one", "beta_one", "core_one"],
        );
        let profiles = vec![
            ProfileSurface {
                name: "core".to_string(),
                args: vec!["serve".to_string()],
                surface: primary.clone(),
            },
            ProfileSurface {
                name: "extra".to_string(),
                args: vec![
                    "--profile".to_string(),
                    "extra".to_string(),
                    "serve".to_string(),
                ],
                surface: extra,
            },
        ];
        let card = build_card(
            &member,
            &primary,
            Some(&profiles),
            "abc123",
            "2026-12-12",
            "gunsmith test",
        );
        let declared = declared_tools(&card);
        assert_eq!(declared.len(), 3);
        let params = extension_params(&card).unwrap();
        let profs = params.get("profiles").and_then(Value::as_array).unwrap();
        assert_eq!(profs.len(), 2);
        assert_eq!(
            profs[1]
                .get("tools")
                .and_then(Value::as_array)
                .unwrap()
                .len(),
            3
        );
        // Groupings partition the union: core group holds only
        // core_one, the extra group the two it adds.
        let groups = declared_groups(&card);
        let total: usize = groups.iter().map(|(_, _, _, t)| t.len()).sum();
        assert_eq!(total, 3);
        assert!(
            groups
                .iter()
                .any(|(id, _, _, t)| id == "core-spine" && t.len() == 1)
        );
        assert!(
            groups
                .iter()
                .any(|(id, _, _, t)| id == "extra-pack" && t.len() == 2)
        );
        // The description is rebuilt from the measured surfaces,
        // not donated from the stale prose.
        let desc = card.get("description").and_then(Value::as_str).unwrap();
        assert!(desc.contains("complete 3-tool catalog"), "{desc}");
        assert!(!desc.contains("208"), "{desc}");
    }
}
