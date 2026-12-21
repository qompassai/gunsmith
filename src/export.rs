//! The census export (registry design T0, DESIGN.md §2.3, §4.1,
//! §6): one hash-identified snapshot document carrying the §2
//! join inputs — fleet census, per-member `card_verify`
//! verdicts, `surface_index` budgets, each member's
//! `server.json` of record **verbatim**, the skill census, and
//! per-skill `skill_verify` verdicts — plus the ADAPT-CHECK
//! verdicts (`adapt`) for skills in gunsmith's Bloch scope,
//! and the ADDENDUM A4
//! near-duplicate / overlap findings over live tool surfaces.
//!
//! This is a general gunsmith capability, not a registry feed
//! (DECISION-RULED `registry-census-second-consumer`): one
//! export of record any consumer may read. Gunsmith stays
//! read-side — the export writes nothing, anywhere.
//!
//! Every field traces to a census/verify surface or a member's
//! `server.json` of record; there are no hand-gathered fields.
//! A member whose live surface cannot be probed is carried with
//! its failure named (`verdict: "error"`, `surface_error`), never
//! dropped — the export is a census, not a brochure.
//!
//! Identity and determinism: `source_snapshot_id` is
//! `sha256:<hex>` over the canonical JSON of `{entries,
//! overlap_findings}` — everything the snapshot asserts, minus
//! the envelope itself. Given the same census state and the
//! same `generated_at`, two exports are byte-identical; the
//! `source_snapshot_id` is identical even across differing
//! `generated_at` values, because the timestamp is envelope,
//! not content.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};

use crate::Config;
use crate::adapt;
use crate::card;
use crate::fleet;
use crate::hash;
use crate::ops::{self, Failure, OpResult};
use crate::skills;

/// The export format of record.
pub const EXPORT_FORMAT: &str = "gunsmith-census-export/1";

/// A4 overlap threshold of record: pairs at or above this
/// Jaccard similarity over live tool names are findings.
pub const OVERLAP_JACCARD_THRESHOLD: f64 = 0.5;

/// Bound on exported entries (members + skills), named so a
/// runaway census fails typed instead of emitting without limit.
pub const EXPORT_ENTRIES_MAX: usize = 100_000;

/// census_export — the whole census as one snapshot document.
/// `generated_at` (RFC 3339) may be supplied for reproducible
/// exports; otherwise the current UTC time is stamped.
pub fn census_export(cfg: &Config, args: &Value) -> OpResult {
    let generated_at = args
        .get("generated_at")
        .and_then(Value::as_str)
        .map(str::to_string)
        .unwrap_or_else(crate::now_utc);
    build_export(cfg, &generated_at)
}

fn build_export(cfg: &Config, generated_at: &str) -> OpResult {
    // The two census sections are the public ops' own outputs,
    // carried whole — the export joins them, it does not
    // re-derive a parallel census.
    let fleet_section = ops::fleet_census(cfg)?;
    let skill_section = ops::skill_census(cfg)?;

    let facts = fleet::discover(cfg);
    let mut entries: Vec<Value> = Vec::new();
    let mut live_tools: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for member in &facts.members {
        entries.push(member_entry(member, &mut live_tools));
    }

    let universe = skills::tool_universe(cfg);
    for facts in &skills::census(cfg) {
        // Adapt verdicts ride the export for skills in this
        // twin's Bloch scope (sfw — `adapt::LABEL_SCOPE`) and
        // for unlabelled skills: an unlabelled skill fails
        // AC-08 in both twins, which is correct — labelling
        // precedes routing. nsfw-labelled skills carry no
        // adapt block here; bespoke reports them, and the
        // snapshot's `adapt_scope` names the scope so the
        // absence is interpretable, never silent. No record
        // of record rides the export (it is lane-carried
        // input): AC-03 SKIPs by name, AC-05 falls back to
        // the stated licence.
        let ctx = adapt::AdaptContext {
            home: cfg.home.clone(),
            providers: Vec::new(),
        };
        let adapt_verdict = adapt::verify_facts_ctx(facts, &cfg.skills_roots, None, &ctx);
        let adapt_block = match adapt_verdict.bloch_label.as_deref() {
            Some(adapt::LABEL_SCOPE) | None => adapt_verdict.json,
            Some(_) => Value::Null,
        };
        let dir = facts.path.parent().map(|p| p.to_path_buf());
        let evals = dir
            .as_ref()
            .map(|d| crate::evals::check_evals(d, &facts.name))
            .unwrap_or(Value::Null);
        // The card rides the hashed content, so nothing about
        // this run may leak into it (the export's determinism
        // contract: the timestamp is envelope, not content) —
        // generation-neutral served_from, epoch audit date.
        let (card, card_truncated) = crate::skillcard::build_card(
            facts,
            "gunsmith-census-export",
            crate::skillcard::AUDIT_DATE_EPOCH,
            None,
        );
        entries.push(json!({
            "kind": "skill",
            "name": facts.name,
            "census": {
                "name": facts.name,
                "dir_name": facts.dir_name,
                "home": facts.home,
                "path": facts.path.display().to_string(),
                "format_ok": facts.frontmatter_ok,
                "issues": facts.issues,
                "description_len": facts.description_len,
            },
            "verify": skills::verify_with_universe(facts, &universe),
            "adapt": adapt_block,
            "evals": evals,
            "card": card,
            "card_files_truncated": card_truncated,
        }));
    }
    if entries.len() > EXPORT_ENTRIES_MAX {
        return Err(Failure::domain(
            "GUN-EXPORT-TOO-LARGE",
            format!(
                "census export would carry {} entries (bound {EXPORT_ENTRIES_MAX})",
                entries.len()
            ),
        ));
    }

    let overlap = overlap_findings(&live_tools);
    let overlap_pair_count = overlap["pairs"].as_array().map_or(0, Vec::len);
    let core = json!({"entries": entries, "overlap_findings": overlap});
    let source_snapshot_id = format!(
        "sha256:{}",
        hash::sha256_hex(hash::canonical_json(&core).as_bytes())
    );
    Ok(json!({
        "format": EXPORT_FORMAT,
        "snapshot": {
            "generated_at": generated_at,
            "census_tool": "gunsmith",
            "census_version": env!("CARGO_PKG_VERSION"),
            "adapt_scope": adapt::LABEL_SCOPE,
            "source_snapshot_id": source_snapshot_id,
        },
        "fleet_census": fleet_section,
        "skill_census": skill_section,
        "entries": core["entries"],
        "overlap_findings": core["overlap_findings"],
        "summary": {
            "member_count": facts.members.len(),
            "skill_count": skill_section["skill_count"],
            "live_surface_count": live_tools.len(),
            "overlap_pair_count": overlap_pair_count,
        },
    }))
}

/// One member's export entry: its census detail, its
/// `server.json` of record verbatim (or null), its card verdict,
/// and its surface budget. The budget and the A4 tool sets
/// derive from the member's primary (default-launch) surface;
/// the verdict derives from that surface and — for a card
/// declaring launch profiles — from every declared launch,
/// exactly as `card_verify` judges it.
fn member_entry(
    member: &fleet::Member,
    live_tools: &mut BTreeMap<String, BTreeSet<String>>,
) -> Value {
    let mut surface_index = Value::Null;
    let mut surface_error = Value::Null;
    let card_verify = if member.card.value.is_none() {
        json!({
            "member": member.name,
            "verdict": "unverifiable",
            "reason": format!("card state is {}", member.card.state),
            "card_reasons": member.card.reasons,
        })
    } else if member.card.interface.as_deref() == Some("cli") {
        surface_error = json!({
            "code": "GUN-CLI",
            "message": "CLI member; it serves no MCP tool surface to index",
        });
        ops::cli_surface_report(member)
    } else if member.card.declared_interface.as_deref() == Some("lsp") {
        surface_error = json!({
            "code": "GUN-LSP",
            "message": "LSP member; it serves no MCP tool surface to index",
        });
        ops::lsp_surface_report(member)
    } else {
        match ops::fetch_live(member) {
            Ok(live) => {
                live_tools.insert(
                    member.name.clone(),
                    live.tools.iter().map(|t| t.name.clone()).collect(),
                );
                match ops::verify_diffs_for(member, &live) {
                    Ok(diffs) => {
                        let agree = card::agrees(&diffs);
                        let mut view = crate::view::member_view(&live);
                        view["member"] = json!(member.name);
                        surface_index = view;
                        json!({
                            "member": member.name,
                            "verdict": if agree { "agree" } else { "disagree" },
                            "session": live.session,
                            "transport": live.transport,
                            "live": {
                                "server_name": live.server_name,
                                "server_version": live.server_version,
                                "protocol_version": live.protocol_version,
                                "tools": live.tools.iter().map(|t| &t.name).collect::<Vec<_>>(),
                            },
                            "diffs": diffs.iter().map(|d| d.to_json()).collect::<Vec<_>>(),
                        })
                    }
                    Err(failure) => {
                        surface_error = json!({
                            "code": failure.code,
                            "message": failure.message,
                        });
                        json!({
                            "member": member.name,
                            "verdict": "error",
                            "error": {"code": failure.code, "message": failure.message},
                        })
                    }
                }
            }
            Err(failure) => {
                surface_error = json!({
                    "code": failure.code,
                    "message": failure.message,
                });
                json!({
                    "member": member.name,
                    "verdict": "error",
                    "error": {"code": failure.code, "message": failure.message},
                })
            }
        }
    };
    if surface_index.is_null() && surface_error.is_null() {
        surface_error = json!({
            "code": "GUN-NO-CARD",
            "message": "no live surface was probed; see card_verify",
        });
    }
    json!({
        "kind": "mcp-member",
        "name": member.name,
        "census": ops::member_json(member),
        "server_json": member.server_json,
        "card_verify": card_verify,
        "surface_index": surface_index,
        "surface_error": surface_error,
    })
}

/// A4: pairwise Jaccard similarity over live `tools/list` names.
/// Findings only — both members stay listed; consolidation is a
/// fleet act, not a catalogue act. Pairs are emitted in name
/// order, each pair's shared tools sorted: deterministic.
fn overlap_findings(live_tools: &BTreeMap<String, BTreeSet<String>>) -> Value {
    let names: Vec<&String> = live_tools
        .iter()
        .filter(|(_, tools)| !tools.is_empty())
        .map(|(name, _)| name)
        .collect();
    let mut pairs: Vec<Value> = Vec::new();
    for i in 0..names.len() {
        for j in (i + 1)..names.len() {
            let (a, b) = (names[i], names[j]);
            let shared: Vec<&String> = live_tools[a].intersection(&live_tools[b]).collect();
            let union_count = live_tools[a].union(&live_tools[b]).count();
            if union_count == 0 {
                continue;
            }
            let jaccard = shared.len() as f64 / union_count as f64;
            if jaccard >= OVERLAP_JACCARD_THRESHOLD {
                pairs.push(json!({
                    "members": [a, b],
                    "shared_tools": shared,
                    "intersection_count": shared.len(),
                    "union_count": union_count,
                    "jaccard": jaccard,
                }));
            }
        }
    }
    json!({
        "method": "pairwise Jaccard similarity over live tools/list tool names (ADDENDUM A4)",
        "threshold": OVERLAP_JACCARD_THRESHOLD,
        "pairs": pairs,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlap_names_identical_surfaces_only() {
        let mut live: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        live.insert(
            "a".into(),
            ["x", "y"].iter().map(|s| s.to_string()).collect(),
        );
        live.insert(
            "b".into(),
            ["x", "y"].iter().map(|s| s.to_string()).collect(),
        );
        live.insert("c".into(), ["z"].iter().map(|s| s.to_string()).collect());
        live.insert("empty".into(), BTreeSet::new());
        let findings = overlap_findings(&live);
        let pairs = findings["pairs"].as_array().unwrap();
        assert_eq!(pairs.len(), 1);
        assert_eq!(pairs[0]["members"], json!(["a", "b"]));
        assert_eq!(pairs[0]["jaccard"], 1.0);
    }

    #[test]
    fn overlap_threshold_is_named_in_the_findings() {
        let findings = overlap_findings(&BTreeMap::new());
        assert_eq!(findings["threshold"], OVERLAP_JACCARD_THRESHOLD);
        assert_eq!(findings["pairs"].as_array().unwrap().len(), 0);
    }
}
