//! toolclass — the per-tool risk classifier of record (RATINGS.md §4.8).
//!
//! Consumes a `gunsmith-census-export/1` document and emits a
//! `tool-classes/1` document: per-tool OWASP MCP Top 10 classes and
//! per-skill AST checks, each grounded in named census evidence.
//!
//! Discipline (DECISION-RULED `registry-ratings-evidence-rule`):
//! check-by-check evidence, never a composite grade. A class is
//! asserted only when a ruleset signal fires on the evidence the
//! export actually carries (tool name + purpose text; the AST census
//! fields of record). Missing evidence yields the honest partial
//! state — `unprobed`, `no-tool-surface`, `no-signal`,
//! `evidence-incomplete` — never a guessed class.
//!
//! The classifier is a pure function of its input: no clock, no
//! network, no filesystem. Two runs over the same export are
//! byte-identical (`checked_at` is the census snapshot's own
//! timestamp, copied, never minted).

pub mod ruleset;

use ruleset::{AST_CHECKS, AST03_EXECUTION_TOKENS, NOT_DERIVABLE_PER_TOOL, RULES, Rule};
use serde_json::{Map, Value, json};

pub const OUTPUT_FORMAT: &str = "tool-classes/1";
pub const INPUT_FORMAT: &str = "gunsmith-census-export/1";

/// Split text into lowercase alphanumeric tokens, breaking camelCase
/// humps (`getStoredKey` -> `get`, `stored`, `key`).
fn tokenize(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut prev_lower = false;
    for ch in text.chars() {
        if ch.is_alphanumeric() {
            if prev_lower && ch.is_uppercase() && !cur.is_empty() {
                out.push(std::mem::take(&mut cur));
            }
            prev_lower = ch.is_lowercase();
            cur.extend(ch.to_lowercase());
        } else {
            prev_lower = false;
            if !cur.is_empty() {
                out.push(std::mem::take(&mut cur));
            }
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

struct Match {
    via: &'static str,
    matched: String,
}

/// Collect every signal of `rule` that fires on one tool, in the rule's
/// own signal order (phrases, then purpose words, then name tokens) so
/// the evidence list is deterministic.
fn rule_matches(rule: &Rule, tool: &str, purpose: &str) -> Vec<Match> {
    let mut out = Vec::new();
    let purpose_lc = purpose.to_lowercase();
    for phrase in rule.phrases {
        if purpose_lc.contains(phrase) {
            out.push(Match {
                via: "purpose-phrase",
                matched: (*phrase).to_string(),
            });
        }
    }
    if !rule.words.is_empty() {
        let tokens = tokenize(purpose);
        for word in rule.words {
            if tokens.iter().any(|t| t == word) {
                out.push(Match {
                    via: "purpose-word",
                    matched: (*word).to_string(),
                });
            }
        }
    }
    if !rule.name_tokens.is_empty() {
        let tokens = tokenize(tool);
        for tok in rule.name_tokens {
            if tokens.iter().any(|t| t == tok) {
                out.push(Match {
                    via: "name-token",
                    matched: (*tok).to_string(),
                });
            }
        }
    }
    out
}

fn evidence_json(member: &str, tool: &str, field: &str, matches: &[Match]) -> Value {
    Value::Array(
        matches
            .iter()
            .map(|m| {
                json!({
                    "pointer": format!("entries[{member}].surface_index.index[{tool}].{field}"),
                    "via": m.via,
                    "matched": m.matched,
                })
            })
            .collect(),
    )
}

/// Classify one tool from its surface-index row. Returns the full
/// evidence entry and the registry projection entry.
fn classify_tool(member: &str, row: &Value) -> (Value, Value) {
    let tool = row.get("tool").and_then(Value::as_str).unwrap_or("");
    let purpose = row.get("purpose").and_then(Value::as_str).unwrap_or("");
    let mut classes: Vec<Value> = Vec::new();
    let mut projection_classes: Vec<Value> = Vec::new();
    for rule in RULES {
        let matches = rule_matches(rule, tool, purpose);
        if matches.is_empty() {
            continue;
        }
        // Name-token evidence points at the name field; purpose evidence
        // at the purpose field. Split so every pointer is exact.
        let name_matches: Vec<&Match> = matches.iter().filter(|m| m.via == "name-token").collect();
        let purpose_matches: Vec<&Match> =
            matches.iter().filter(|m| m.via != "name-token").collect();
        let mut evidence: Vec<Value> = Vec::new();
        if !purpose_matches.is_empty() {
            let owned: Vec<Match> = purpose_matches
                .iter()
                .map(|m| Match {
                    via: m.via,
                    matched: m.matched.clone(),
                })
                .collect();
            if let Value::Array(mut arr) = evidence_json(member, tool, "purpose", &owned) {
                evidence.append(&mut arr);
            }
        }
        if !name_matches.is_empty() {
            let owned: Vec<Match> = name_matches
                .iter()
                .map(|m| Match {
                    via: m.via,
                    matched: m.matched.clone(),
                })
                .collect();
            if let Value::Array(mut arr) = evidence_json(member, tool, "tool", &owned) {
                evidence.append(&mut arr);
            }
        }
        classes.push(json!({
            "class": rule.class,
            "title": rule.class_title,
            "basis": rule.capability,
            "rule": rule.id,
            "evidence": evidence,
        }));
        projection_classes.push(json!({
            "class": rule.class,
            "basis": rule.capability,
        }));
    }
    let state = if classes.is_empty() {
        "no-signal"
    } else {
        "classified"
    };
    let full = json!({
        "tool": tool,
        "state": state,
        "classes": classes,
    });
    let projection = json!({
        "tool": tool,
        "classes": projection_classes,
    });
    (full, projection)
}

fn classify_member(entry: &Value) -> Value {
    let member = entry.get("name").and_then(Value::as_str).unwrap_or("");
    let server_name = entry
        .get("server_json")
        .and_then(|s| s.get("name"))
        .and_then(Value::as_str)
        .map(Value::from)
        .unwrap_or(Value::Null);
    let surface = entry.get("surface_index");
    let probed = surface
        .and_then(|s| s.get("index"))
        .map(|i| i.is_array())
        .unwrap_or(false);
    if probed {
        let index = surface
            .and_then(|s| s.get("index"))
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let mut tools: Vec<Value> = Vec::new();
        let mut projection: Vec<Value> = Vec::new();
        for row in &index {
            let (full, proj) = classify_tool(member, row);
            tools.push(full);
            projection.push(proj);
        }
        return json!({
            "member": member,
            "server_name": server_name,
            "state": "classified",
            "tools": tools,
            "verification_tool_classes": Value::Array(projection),
        });
    }
    // Unprobed: carry the census's own reason verbatim; never guess.
    let err = entry.get("surface_error");
    let code = err
        .and_then(|e| e.get("code"))
        .and_then(Value::as_str)
        .unwrap_or("GUN-NO-SURFACE");
    let message = err
        .and_then(|e| e.get("message"))
        .and_then(Value::as_str)
        .unwrap_or("the export carries no surface for this member");
    let state = if code == "GUN-CLI" {
        "no-tool-surface"
    } else {
        "unprobed"
    };
    json!({
        "member": member,
        "server_name": server_name,
        "state": state,
        "reason": { "code": code, "message": message },
        "tools": [],
        "verification_tool_classes": {
            "state": state,
            "reason": format!("{code}: {message}"),
        },
    })
}

fn lookup_field<'a>(entry: &'a Value, fields: &[&'a str]) -> Option<(&'a str, &'a Value)> {
    for container in ["census", "verify"] {
        if let Some(obj) = entry.get(container) {
            for f in fields {
                if let Some(v) = obj.get(*f) {
                    return Some((f, v));
                }
            }
        }
    }
    None
}

fn classify_skill(entry: &Value) -> Value {
    let skill = entry.get("name").and_then(Value::as_str).unwrap_or("");
    let dir_name = entry
        .get("census")
        .and_then(|c| c.get("dir_name"))
        .and_then(Value::as_str)
        .unwrap_or(skill);
    let mut checks: Vec<Value> = Vec::new();
    let mut any_classified = false;
    let mut any_incomplete = false;
    for check in AST_CHECKS {
        match lookup_field(entry, check.fields) {
            None => {
                any_incomplete = true;
                checks.push(json!({
                    "class": check.class,
                    "title": check.class_title,
                    "state": "evidence-incomplete",
                    "missing": check.missing,
                }));
            }
            Some((field, value)) => {
                let pointer = format!("entries[{skill}].census.{field}");
                match check.class {
                    "AST03" => {
                        let declared: Vec<String> = match value {
                            Value::Array(items) => items
                                .iter()
                                .filter_map(|v| v.as_str().map(str::to_string))
                                .collect(),
                            Value::String(s) => vec![s.clone()],
                            _ => Vec::new(),
                        };
                        let hits: Vec<&String> = declared
                            .iter()
                            .filter(|d| {
                                tokenize(d)
                                    .iter()
                                    .any(|t| AST03_EXECUTION_TOKENS.contains(&t.as_str()))
                            })
                            .collect();
                        if hits.is_empty() {
                            checks.push(json!({
                                "class": check.class,
                                "title": check.class_title,
                                "state": "checked-no-signal",
                                "basis": format!("declared allowed-tools ({} entries) include no host-execution class", declared.len()),
                                "evidence": [{ "pointer": pointer, "matched": format!("{} declared tools", declared.len()) }],
                            }));
                        } else {
                            any_classified = true;
                            checks.push(json!({
                                "class": check.class,
                                "title": check.class_title,
                                "state": "classified",
                                "basis": format!("skill declares host-execution-class allowed-tools ({}), a breadth beyond a document-only function", hits.iter().map(|h| h.as_str()).collect::<Vec<_>>().join(", ")),
                                "evidence": [{ "pointer": pointer, "matched": hits.iter().map(|h| h.as_str()).collect::<Vec<_>>().join(", ") }],
                            }));
                        }
                    }
                    "AST05" => {
                        let refs: Vec<&Value> = value
                            .as_array()
                            .map(|a| a.iter().collect())
                            .unwrap_or_default();
                        if refs.is_empty() {
                            checks.push(json!({
                                "class": check.class,
                                "title": check.class_title,
                                "state": "checked-no-signal",
                                "basis": "body scan carries no runtime-fetched external instruction references",
                                "evidence": [{ "pointer": pointer, "matched": "0 external references" }],
                            }));
                        } else {
                            any_classified = true;
                            checks.push(json!({
                                "class": check.class,
                                "title": check.class_title,
                                "state": "classified",
                                "basis": format!("skill body carries {} runtime-fetched external instruction reference(s)", refs.len()),
                                "evidence": [{ "pointer": pointer, "matched": format!("{} external references", refs.len()) }],
                            }));
                        }
                    }
                    // AST07: the pinning fact itself is the evidence.
                    _ => {
                        any_classified = true;
                        checks.push(json!({
                            "class": check.class,
                            "title": check.class_title,
                            "state": "classified",
                            "basis": "skill content hash pinned in the census snapshot (the RATINGS.md §4.1 tree-hash fact)",
                            "evidence": [{ "pointer": pointer, "matched": value.as_str().unwrap_or("present") }],
                        }));
                    }
                }
            }
        }
    }
    let state = if any_classified {
        "classified"
    } else if any_incomplete {
        "evidence-incomplete"
    } else {
        "checked-no-signal"
    };
    json!({
        "skill": skill,
        "dir_name": dir_name,
        "state": state,
        "classes": checks,
    })
}

/// Classify a whole census export. Pure: the output is a function of
/// the input document and the ruleset version only.
pub fn classify_export(export: &Value) -> Result<Value, String> {
    let format = export.get("format").and_then(Value::as_str).unwrap_or("");
    if format != INPUT_FORMAT {
        return Err(format!(
            "input format is {format:?}, expected {INPUT_FORMAT:?}"
        ));
    }
    let snapshot = export.get("snapshot").cloned().unwrap_or(Value::Null);
    let entries = export
        .get("entries")
        .and_then(Value::as_array)
        .ok_or("export carries no entries[] array")?;

    let mut members: Vec<Value> = Vec::new();
    let mut skills: Vec<Value> = Vec::new();
    for entry in entries {
        match entry.get("kind").and_then(Value::as_str) {
            Some("skill") => skills.push(classify_skill(entry)),
            _ => members.push(classify_member(entry)),
        }
    }
    members.sort_by(|a, b| {
        a.get("member")
            .and_then(Value::as_str)
            .cmp(&b.get("member").and_then(Value::as_str))
    });
    skills.sort_by(|a, b| {
        a.get("skill")
            .and_then(Value::as_str)
            .cmp(&b.get("skill").and_then(Value::as_str))
    });

    let mut summary = Map::new();
    let count_state = |items: &[Value], state: &str| -> usize {
        items
            .iter()
            .filter(|i| i.get("state").and_then(Value::as_str) == Some(state))
            .count()
    };
    let tools_total: usize = members
        .iter()
        .map(|m| {
            m.get("tools")
                .and_then(Value::as_array)
                .map(|a| a.len())
                .unwrap_or(0)
        })
        .sum();
    let tools_classified: usize = members
        .iter()
        .flat_map(|m| {
            m.get("tools")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default()
        })
        .filter(|t| t.get("state").and_then(Value::as_str) == Some("classified"))
        .count();
    summary.insert("members_total".into(), json!(members.len()));
    summary.insert(
        "members_classified".into(),
        json!(count_state(&members, "classified")),
    );
    summary.insert(
        "members_unprobed".into(),
        json!(count_state(&members, "unprobed")),
    );
    summary.insert(
        "members_no_tool_surface".into(),
        json!(count_state(&members, "no-tool-surface")),
    );
    summary.insert("tools_total".into(), json!(tools_total));
    summary.insert("tools_classified".into(), json!(tools_classified));
    summary.insert(
        "tools_no_signal".into(),
        json!(tools_total - tools_classified),
    );
    summary.insert("skills_total".into(), json!(skills.len()));
    summary.insert(
        "skills_classified".into(),
        json!(count_state(&skills, "classified")),
    );
    summary.insert(
        "skills_evidence_incomplete".into(),
        json!(count_state(&skills, "evidence-incomplete")),
    );

    Ok(json!({
        "format": OUTPUT_FORMAT,
        "instrument": {
            "name": "toolclass",
            "version": env!("CARGO_PKG_VERSION"),
            "ruleset_version": ruleset::RULESET_VERSION,
            "spec": "RATINGS.md §4.8 (qompass-registry-design-20261209); DECISION-RULED registry-ratings-evidence-rule: check-by-check evidence, no composite grade",
            "taxonomy": {
                "mcp": ruleset::MCP_TAXONOMY,
                "skills": ruleset::AST_TAXONOMY,
            },
        },
        "source": {
            "format": format,
            "census_tool": snapshot.get("census_tool").cloned().unwrap_or(Value::Null),
            "census_version": snapshot.get("census_version").cloned().unwrap_or(Value::Null),
            "source_snapshot_id": snapshot.get("source_snapshot_id").cloned().unwrap_or(Value::Null),
            "checked_at": snapshot.get("generated_at").cloned().unwrap_or(Value::Null),
        },
        "ruleset": {
            "version": ruleset::RULESET_VERSION,
            "rules": RULES.iter().map(|r| json!({
                "id": r.id,
                "class": r.class,
                "title": r.class_title,
                "capability": r.capability,
                "phrases": r.phrases,
                "words": r.words,
                "name_tokens": r.name_tokens,
            })).collect::<Vec<_>>(),
            "not_derivable_per_tool": NOT_DERIVABLE_PER_TOOL.iter().map(|(c, t, why)| json!({
                "class": c, "title": t, "reason": why,
            })).collect::<Vec<_>>(),
            "ast_checks": AST_CHECKS.iter().map(|c| json!({
                "class": c.class,
                "title": c.class_title,
                "fields": c.fields,
                "missing_when_absent": c.missing,
            })).collect::<Vec<_>>(),
        },
        "members": members,
        "skills": skills,
        "summary": Value::Object(summary),
    }))
}

/// Inject the classifier's registry projection into a registry
/// snapshot document (the T1 generator's input): each entry whose
/// `slug` (or the last segment of `name`) matches a classified member
/// gains `verification.tool_classes`. Returns (document, matched,
/// unmatched-entry-names). Skill entries are not touched — the AST
/// facts ride the skill entry's ratings shape (RATINGS.md §4), a
/// generator-side placement, not this key.
pub fn merge_into_snapshot(
    snapshot: &Value,
    classes: &Value,
) -> Result<(Value, usize, Vec<String>), String> {
    let mut doc = snapshot.clone();
    let by_member: std::collections::BTreeMap<String, Value> = classes
        .get("members")
        .and_then(Value::as_array)
        .ok_or("classes document carries no members[]")?
        .iter()
        .filter_map(|m| {
            let name = m.get("member").and_then(Value::as_str)?.to_string();
            let proj = m.get("verification_tool_classes")?.clone();
            Some((name, proj))
        })
        .collect();
    let entries = doc
        .get_mut("entries")
        .and_then(Value::as_array_mut)
        .ok_or("snapshot carries no entries[] array")?;
    let mut matched = 0usize;
    let mut unmatched: Vec<String> = Vec::new();
    for entry in entries.iter_mut() {
        let key = entry
            .get("slug")
            .and_then(Value::as_str)
            .map(str::to_string)
            .or_else(|| {
                entry
                    .get("name")
                    .and_then(Value::as_str)
                    .map(|n| n.rsplit('/').next().unwrap_or(n).to_string())
            });
        let (Some(key), Some(obj)) = (key, entry.as_object_mut()) else {
            continue;
        };
        match by_member.get(&key) {
            Some(proj) => {
                let verification = obj.entry("verification").or_insert_with(|| json!({}));
                if let Some(vobj) = verification.as_object_mut() {
                    vobj.insert("tool_classes".into(), proj.clone());
                    matched += 1;
                } else {
                    unmatched.push(key);
                }
            }
            None => unmatched.push(key),
        }
    }
    Ok((doc, matched, unmatched))
}

/// Deterministic serialisation: `serde_json`'s default map is a
/// BTreeMap (keys sorted) and no wall-clock or random value enters the
/// document, so the same input always yields the same bytes.
pub fn to_bytes(doc: &Value) -> Vec<u8> {
    let mut s = serde_json::to_string_pretty(doc).expect("serialise tool-classes document");
    s.push('\n');
    s.into_bytes()
}
