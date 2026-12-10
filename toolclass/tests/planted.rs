//! Planted-case self-test: the classifier must follow evidence, not
//! names. Cases: a shell-executing tool (must classify MCP05), a
//! credential-returning tool (MCP01), a privilege-granting tool
//! (MCP02), a benign validator (must NOT classify), a bounded-checks
//! tool whose purpose explicitly negates arbitrary execution (must
//! NOT classify), an unprobed member and a CLI member (honest partial
//! states, zero guessed classes), and a skill whose AST evidence the
//! export does not carry (evidence-incomplete, never guessed).

use serde_json::{Value, json};

fn planted() -> Value {
    let raw = include_str!("../fixtures/planted-export.json");
    let export: Value = serde_json::from_str(raw).expect("fixture parses");
    toolclass::classify_export(&export).expect("fixture classifies")
}

fn member<'a>(doc: &'a Value, name: &str) -> &'a Value {
    doc["members"]
        .as_array()
        .expect("members array")
        .iter()
        .find(|m| m["member"] == name)
        .unwrap_or_else(|| panic!("member {name} present"))
}

fn tool<'a>(member: &'a Value, name: &str) -> &'a Value {
    member["tools"]
        .as_array()
        .expect("tools array")
        .iter()
        .find(|t| t["tool"] == name)
        .unwrap_or_else(|| panic!("tool {name} present"))
}

fn classes_of(tool: &Value) -> Vec<&str> {
    tool["classes"]
        .as_array()
        .expect("classes array")
        .iter()
        .map(|c| c["class"].as_str().expect("class id"))
        .collect()
}

#[test]
fn shell_tool_classifies_mcp05_with_evidence() {
    let doc = planted();
    let t = tool(member(&doc, "planted"), "run_shell_command");
    assert_eq!(t["state"], "classified");
    assert_eq!(classes_of(t), vec!["MCP05:2025"]);
    let ev = &t["classes"][0]["evidence"];
    assert!(
        ev.is_array() && !ev.as_array().unwrap().is_empty(),
        "evidence recorded"
    );
    assert!(
        ev.to_string()
            .contains("surface_index.index[run_shell_command].purpose"),
        "evidence pointer names the census field"
    );
    assert_eq!(t["classes"][0]["rule"], "R-EXEC");
    assert!(
        !t["classes"][0]["basis"].as_str().unwrap().is_empty(),
        "basis line present"
    );
}

#[test]
fn credential_tool_classifies_mcp01() {
    let doc = planted();
    let t = tool(member(&doc, "planted"), "get_stored_api_key");
    assert_eq!(classes_of(t), vec!["MCP01:2025"]);
}

#[test]
fn privilege_tool_classifies_mcp02() {
    let doc = planted();
    let t = tool(member(&doc, "planted"), "assign_workspace_role");
    assert_eq!(classes_of(t), vec!["MCP02:2025"]);
}

#[test]
fn benign_validator_does_not_classify() {
    let doc = planted();
    let t = tool(member(&doc, "planted"), "validate_document");
    assert_eq!(t["state"], "no-signal");
    assert!(classes_of(t).is_empty());
}

#[test]
fn bounded_checks_negation_does_not_classify() {
    // The purpose states the bound ("never arbitrary argv"); the
    // classifier follows that evidence, not the word "run".
    let doc = planted();
    let t = tool(member(&doc, "planted"), "run_named_checks");
    assert_eq!(t["state"], "no-signal");
    assert!(classes_of(t).is_empty());
}

#[test]
fn unprobed_member_is_honest_partial_state() {
    let doc = planted();
    let m = member(&doc, "planted-unprobed");
    assert_eq!(m["state"], "unprobed");
    assert_eq!(m["reason"]["code"], "GUN-LIVE-FAILED");
    assert!(m["tools"].as_array().unwrap().is_empty());
    assert_eq!(m["verification_tool_classes"]["state"], "unprobed");
}

#[test]
fn cli_member_is_no_tool_surface() {
    let doc = planted();
    let m = member(&doc, "planted-cli");
    assert_eq!(m["state"], "no-tool-surface");
    assert_eq!(m["verification_tool_classes"]["state"], "no-tool-surface");
}

#[test]
fn skill_ast_checks_report_missing_evidence() {
    let doc = planted();
    let s = &doc["skills"][0];
    assert_eq!(s["skill"], "planted-skill");
    assert_eq!(s["state"], "evidence-incomplete");
    for check in s["classes"].as_array().unwrap() {
        assert_eq!(check["state"], "evidence-incomplete");
        assert!(check["missing"].as_str().is_some_and(|m| !m.is_empty()));
    }
    let ids: Vec<&str> = s["classes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["class"].as_str().unwrap())
        .collect();
    assert_eq!(ids, vec!["AST03", "AST05", "AST07"]);
}

#[test]
fn every_classification_carries_evidence_and_basis() {
    let doc = planted();
    for m in doc["members"].as_array().unwrap() {
        for t in m["tools"].as_array().unwrap() {
            for c in t["classes"].as_array().unwrap() {
                assert!(
                    c["evidence"].as_array().is_some_and(|e| !e.is_empty()),
                    "class {} on {} carries evidence",
                    c["class"],
                    t["tool"]
                );
                assert!(c["basis"].as_str().is_some_and(|b| !b.is_empty()));
            }
        }
    }
}

#[test]
fn deterministic_bytes() {
    let raw = include_str!("../fixtures/planted-export.json");
    let export: Value = serde_json::from_str(raw).unwrap();
    let a = toolclass::to_bytes(&toolclass::classify_export(&export).unwrap());
    let b = toolclass::to_bytes(&toolclass::classify_export(&export).unwrap());
    assert_eq!(a, b, "two runs over the same export are byte-identical");
}

#[test]
fn merge_injects_projection_and_posts_negatives() {
    let doc = planted();
    let snapshot = json!({
        "format": "gunsmith-census-export/1",
        "entries": [
            { "name": "ai.qompass/planted", "slug": "planted",
              "verification": { "card_verdict": "agree" } },
            { "name": "ai.qompass/planted-unprobed", "slug": "planted-unprobed",
              "verification": { "card_verdict": null } },
            { "name": "ai.qompass/not-in-census", "slug": "not-in-census",
              "verification": {} }
        ]
    });
    let (merged, matched, unmatched) =
        toolclass::merge_into_snapshot(&snapshot, &doc).expect("merge");
    assert_eq!(matched, 2);
    assert_eq!(unmatched, vec!["not-in-census".to_string()]);
    let tc = &merged["entries"][0]["verification"]["tool_classes"];
    let arr = tc.as_array().expect("projection is a per-tool array");
    assert_eq!(arr.len(), 5);
    // A tool with no implicated class posts an empty class list — a
    // dated negative, not an absence (RATINGS.md §4.3's rule).
    let validator = arr
        .iter()
        .find(|t| t["tool"] == "validate_document")
        .unwrap();
    assert!(validator["classes"].as_array().unwrap().is_empty());
    // The unprobed member posts its state, not a fabricated surface.
    assert_eq!(
        merged["entries"][1]["verification"]["tool_classes"]["state"],
        "unprobed"
    );
}

#[test]
fn wrong_format_is_refused() {
    let bad = json!({ "format": "something-else/9", "entries": [] });
    assert!(toolclass::classify_export(&bad).is_err());
}
