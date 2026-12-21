//! The T3 manifest view (T-D DESIGN.md): a token-budget view
//! over a member's live tool surface — a compact name index up
//! front, full schemas fetched on demand, and a display-only
//! simplified schema for reading.
//!
//! Discipline carried from the design:
//! - The full schema persists and is fetched whole; the index
//!   and the display schema are *views*, never the validation
//!   target, never written back anywhere (§1, §4).
//! - The display transform is deterministic: same live surface
//!   in, same display schema out, byte-identical (§4) — that is
//!   what makes the committed view diffable at release (§5).
//! - Token figures are measurements of the live surface taken
//!   with the named counter (§3): est. tokens = ceil(chars / 4)
//!   over the compact JSON serialization — the CCR study's
//!   estimator (STUDY.md, Method), so view figures compare
//!   directly with the study's before-table.
//! - Bloch separation (§8): this module renders only the
//!   surface it is handed; gunsmith's census covers the SFW
//!   fleet only, so no NSFW-side entry can appear here.

use serde_json::{Map, Value, json};

use crate::client::LiveSurface;

/// The token counter of record for every figure this module
/// emits (CCR STUDY.md, Method): est. tokens = ceil(chars / 4).
pub const TOKEN_COUNTER: &str =
    "est. tokens = ceil(chars / 4) over compact JSON (CCR study estimator)";

/// Display simplification bound (§4): descriptions longer than
/// this are truncated and marked. The bound is named so a
/// reader can tell a truncated description from a short one.
pub const DISPLAY_DESCRIPTION_MAX: usize = 160;

/// Enum lists at or above this length are elided in the display
/// schema, with the count kept (§4).
pub const DISPLAY_ENUM_MIN_ELIDE: usize = 5;

/// Estimate the token cost of a JSON value under the counter of
/// record: serialize compact, count chars, ceil(chars / 4).
pub fn est_tokens(value: &Value) -> usize {
    let text = serde_json::to_string(value).unwrap_or_default();
    text.chars().count().div_ceil(4)
}

/// The one-line purpose for an index entry: the first line of
/// the tool's description, cut at the first sentence end when
/// one falls inside the display bound. Deterministic.
pub fn one_line_purpose(description: &str) -> String {
    let first_line = description.lines().next().unwrap_or("").trim();
    if first_line.chars().count() <= DISPLAY_DESCRIPTION_MAX {
        return first_line.to_string();
    }
    let head: String = first_line.chars().take(DISPLAY_DESCRIPTION_MAX).collect();
    match head.rfind(". ") {
        Some(idx) => head[..=idx].to_string(),
        None => format!("{head}…"),
    }
}

/// One index entry for one tool (§3 output 1): server, tool
/// name, one-line purpose, full-schema token cost,
/// display-schema token cost.
pub fn index_entry(server: &str, tool: &crate::client::ToolSurface) -> Value {
    json!({
        "server": server,
        "tool": tool.name,
        "purpose": one_line_purpose(&tool.description),
        "full_tokens": est_tokens(&tool.raw),
        "display_tokens": est_tokens(&display_schema(&tool.raw)),
    })
}

/// The name index over one member's whole live surface, plus
/// the token-budget report (§3 outputs 1 + 4): full tools/list
/// total vs name-index total, measured at generation time.
pub fn member_view(live: &LiveSurface) -> Value {
    let server = if live.server_name.is_empty() {
        live.invoked_command.clone()
    } else {
        live.server_name.clone()
    };
    let full_list = json!({
        "tools": live.tools.iter().map(|t| t.raw.clone()).collect::<Vec<_>>(),
    });
    let entries: Vec<Value> = live.tools.iter().map(|t| index_entry(&server, t)).collect();
    let index = json!({"tools": entries});
    let mut view = json!({
        "server": server,
        "server_version": live.server_version,
        "protocol_version": live.protocol_version,
        "session": live.session,
        "transport": live.transport,
        "tool_count": live.tools.len(),
        "counter": TOKEN_COUNTER,
        "budget": {
            "full_list_tokens": est_tokens(&full_list),
            "index_tokens": est_tokens(&index),
        },
        "index": index["tools"].clone(),
    });
    if live.tools.is_empty() {
        // A member that answers with an empty surface is listed
        // as probed-with-zero-tools (the design's "never silently
        // omitted" rule), with the cause stated — not dropped.
        view["note"] = json!(
            "live tools/list answered with zero tools; the member was probed and serves an empty surface"
        );
    }
    view
}

/// The display schema for one tool (§4): a simplified rendering
/// of the full schema, for reading only.
///
/// Rules (deterministic; same input → same output bytes):
/// - `$ref` values are replaced by the marker `"<elided:$ref>"`
///   (the indirection is elided, its presence kept visible);
/// - `examples` keys are removed;
/// - enum lists of >= [`DISPLAY_ENUM_MIN_ELIDE`] values are
///   replaced by `{"$elidedEnumCount": n}`;
/// - string `description` values longer than
///   [`DISPLAY_DESCRIPTION_MAX`] chars are truncated to the
///   bound and suffixed with `" …[truncated]"`.
pub fn display_schema(full: &Value) -> Value {
    match full {
        Value::Object(map) => {
            let mut out = Map::new();
            for (key, value) in map {
                if key == "examples" {
                    continue;
                }
                if key == "$ref" {
                    out.insert(key.clone(), json!("<elided:$ref>"));
                    continue;
                }
                if key == "enum"
                    && let Some(marker) = elide_enum(value)
                {
                    out.insert(key.clone(), marker);
                    continue;
                }
                if key == "description"
                    && let Some(text) = value.as_str()
                {
                    out.insert(key.clone(), json!(truncate_description(text)));
                    continue;
                }
                out.insert(key.clone(), display_schema(value));
            }
            Value::Object(out)
        }
        Value::Array(items) => Value::Array(items.iter().map(display_schema).collect()),
        other => other.clone(),
    }
}

fn truncate_description(text: &str) -> String {
    if text.chars().count() <= DISPLAY_DESCRIPTION_MAX {
        return text.to_string();
    }
    let head: String = text.chars().take(DISPLAY_DESCRIPTION_MAX).collect();
    format!("{head} …[truncated]")
}

/// Apply the enum elision to a schema node: called by
/// [`display_schema`] through the object walk — an `enum` key
/// whose array is long enough is replaced by its count marker.
pub fn elide_enum(value: &Value) -> Option<Value> {
    let items = value.as_array()?;
    if items.len() >= DISPLAY_ENUM_MIN_ELIDE {
        Some(json!({"$elidedEnumCount": items.len()}))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tool(name: &str, description: &str, schema: Value) -> crate::client::ToolSurface {
        crate::client::ToolSurface {
            name: name.to_string(),
            description: description.to_string(),
            raw: json!({
                "name": name,
                "description": description,
                "inputSchema": schema,
            }),
        }
    }

    #[test]
    fn counter_is_ceil_chars_over_four() {
        assert_eq!(est_tokens(&json!({"a": 1})), 2); // {"a":1} = 7 chars
        assert_eq!(est_tokens(&Value::Null), 1); // "null" = 4 chars
    }

    #[test]
    fn display_strips_refs_examples_and_long_enums() {
        let full = json!({
            "type": "object",
            "properties": {
                "mode": {"type": "string", "enum": ["a", "b", "c", "d", "e", "f"]},
                "sub": {"$ref": "#/$defs/Thing"},
            },
            "examples": [{"mode": "a"}],
        });
        let display = display_schema(&full);
        assert!(display.get("examples").is_none());
        assert_eq!(display["properties"]["sub"]["$ref"], "<elided:$ref>");
        // Six values >= the elision bound: replaced by a count.
        assert_eq!(
            display["properties"]["mode"]["enum"],
            json!({"$elidedEnumCount": 6})
        );
    }

    #[test]
    fn display_truncates_long_descriptions_with_marker() {
        let long = "x".repeat(DISPLAY_DESCRIPTION_MAX + 40);
        let full = json!({"description": long});
        let display = display_schema(&full);
        let text = display["description"].as_str().unwrap();
        assert!(text.ends_with("…[truncated]"), "{text}");
        assert!(text.chars().count() <= DISPLAY_DESCRIPTION_MAX + " …[truncated]".chars().count());
    }

    #[test]
    fn display_is_deterministic() {
        let t = tool(
            "alpha",
            "Does alpha things. And more.",
            json!({"type": "object", "properties": {"x": {"$ref": "#/y"}}}),
        );
        let a = display_schema(&t.raw);
        let b = display_schema(&t.raw);
        assert_eq!(
            serde_json::to_string(&a).unwrap(),
            serde_json::to_string(&b).unwrap()
        );
    }

    #[test]
    fn member_view_of_empty_surface_carries_the_note() {
        let live = LiveSurface {
            server_name: "empty".to_string(),
            server_version: "0".to_string(),
            protocol_version: "2026-07-28".to_string(),
            session: "discover".to_string(),
            transport: "stdio".to_string(),
            invoked_command: "empty".to_string(),
            invoked_args: vec![],
            invoked_env: std::collections::BTreeMap::new(),
            socket_path: None,
            tools: vec![],
        };
        let view = member_view(&live);
        assert_eq!(view["tool_count"], 0);
        assert!(view["note"].as_str().unwrap().contains("zero tools"));
    }
}
