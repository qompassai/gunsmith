//! The skill-record store and the NVIDIA-workflow verbs
//! (twin registry-of-record commission, DESIGN §§2–8): one
//! record per skill, kept in this twin's state dir beside its
//! artefact registry, and the workflow that moves a record
//! through its lifecycle — ingest, reconcile, eval, benchmark,
//! validate, sign, export, transitions, access bundles, and
//! the plugin artefact class.
//!
//! Lane law (§1) is enforced here, in code: this twin's store
//! carries only its own content label (`CONTENT_LABEL`); an
//! ingest that meets the other side's label refuses the skill
//! by name, and the Azoth access bundle refuses any record
//! whose label is not this twin's.
//!
//! Benchmark honesty (§§4–5.2): a benchmark state of
//! `measured` is issuable only by [`record_benchmark`]'s
//! in-code sufficiency arithmetic (≥10 cases, ≥1 negative,
//! ≥10 paired cases, Wilson half-width ≤ 0.20 computed from
//! the run's per-arm counts). [`apply_benchmark_state`]
//! refuses a `measured` marking below that bar with a named
//! error — the refusal is a unit-tested behaviour, not a
//! convention.
//!
//! Signing (§6): the verbs run the flake-pinned
//! `model_signing` 1.1.1 `certificate` method through the
//! configured dev shell. The `estate-root` anchor is issuable
//! only when the signing chain's root fingerprint is
//! registered in this twin's signing config; no registration
//! exists in this commission, so no code path here can emit
//! it (unit-tested). `verified_date` is stamped only by a
//! verify run, never by the sign act.
//!
//! Bounds: at most `RECORDS_MAX` records per store, at most
//! `ISSUES_MAX` issues per report, subprocess legs bounded by
//! `SIGN_TIMEOUT_SECS` via the system `timeout` command.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{Value, json};

use crate::hash::sha256_hex;
use crate::{evals, skillcard, skills};

/// This twin's Bloch lane-law content label (the twin
/// difference line: the peer twin carries its own).
pub const CONTENT_LABEL: &str = "sfw";
/// The registry index format this twin's export emits.
pub const INDEX_FORMAT: &str = "qompass-skill-index/2";
/// The constant SkillSpector posture (DESIGN §2): scan
/// results are evidence for a human ruling, never a gate.
pub const SKILLSPECTOR_POSTURE: &str = "evidence-for-human-ruling";
/// Hard bound on records in one store.
pub const RECORDS_MAX: usize = 8192;
/// Hard bound on skills enumerated from one source root.
pub const SOURCE_SKILLS_MAX: usize = 8192;
/// Cap on issues / drift entries carried in one report.
pub const ISSUES_MAX: usize = 512;
/// Full-sufficiency bar (DESIGN §4): minimum cases.
pub const SUFFICIENCY_CASES_MIN: u64 = 10;
/// Full-sufficiency bar: minimum paired cases.
pub const SUFFICIENCY_PAIRED_MIN: u64 = 10;
/// Full-sufficiency bar: maximum Wilson half-width.
pub const WILSON_HALF_WIDTH_MAX: f64 = 0.20;
/// The z value of the 95% Wilson interval.
pub const WILSON_Z: f64 = 1.96;
/// Bound, in seconds, on one signing-tool subprocess leg.
pub const SIGN_TIMEOUT_SECS: u64 = 180;
/// Lifecycle states in chain order (DESIGN §4).
pub const LIFECYCLE_CHAIN: [&str; 6] = [
    "recorded",
    "validated",
    "eval-recorded",
    "benchmark-recorded",
    "signed",
    "published",
];
/// Plugin targets (DESIGN §8).
pub const PLUGIN_TARGETS: [&str; 4] = ["claude-code", "codex", "opencode", "phlow"];
/// Surfaces entitled to this twin's registry (DESIGN §7).
pub const SURFACES: [&str; 7] = [
    "claude-code",
    "codex",
    "opencode",
    "openshell",
    "phlow",
    "azoth",
    "local-models",
];

/// A named workflow failure. `code` is the stable `GUN-*`
/// code the surfaces carry; `message` names the condition.
#[derive(Debug)]
pub struct SkillError {
    pub code: &'static str,
    pub message: String,
}

impl SkillError {
    fn new(code: &'static str, message: String) -> SkillError {
        SkillError { code, message }
    }
}

type SkillResult<T> = Result<T, SkillError>;

fn io_err(what: &str, e: std::io::Error) -> SkillError {
    SkillError::new("GUN-SKILL-IO", format!("{what}: {e}"))
}

/// The store file's path inside the twin's state dir.
pub fn store_path(store_dir: &Path) -> PathBuf {
    store_dir.join("skill-records.json")
}

/// The signing config's path inside the twin's state dir.
pub fn signing_config_path(store_dir: &Path) -> PathBuf {
    store_dir.join("skill-signing.json")
}

/// Load the record store; an absent file is an empty store.
pub fn load_store(store_dir: &Path) -> SkillResult<Value> {
    let path = store_path(store_dir);
    if !path.is_file() {
        return Ok(json!({
            "spec": "skill-record-store/1",
            "twin": "gunsmith",
            "content_label": CONTENT_LABEL,
            "records": [],
        }));
    }
    let bytes = std::fs::read(&path).map_err(|e| io_err("read skill record store", e))?;
    let doc: Value = serde_json::from_slice(&bytes).map_err(|e| {
        SkillError::new(
            "GUN-SKILL-STORE",
            format!("skill record store does not parse: {e}"),
        )
    })?;
    if doc.get("records").and_then(Value::as_array).is_none() {
        return Err(SkillError::new(
            "GUN-SKILL-STORE",
            "skill record store carries no `records` array".to_string(),
        ));
    }
    Ok(doc)
}

/// Save the record store atomically (temp file + rename in
/// the same directory), records sorted by name so the store
/// bytes are a deterministic function of its content.
pub fn save_store(store_dir: &Path, store: &mut Value) -> SkillResult<()> {
    if let Some(records) = store.get_mut("records").and_then(Value::as_array_mut) {
        records.sort_by(|a, b| {
            a.get("name")
                .and_then(Value::as_str)
                .unwrap_or("")
                .cmp(b.get("name").and_then(Value::as_str).unwrap_or(""))
        });
        if records.len() > RECORDS_MAX {
            return Err(SkillError::new(
                "GUN-SKILL-STORE",
                format!("record count exceeds the bound {RECORDS_MAX}"),
            ));
        }
    }
    std::fs::create_dir_all(store_dir).map_err(|e| io_err("create store dir", e))?;
    let text = serde_json::to_string_pretty(store)
        .map_err(|e| SkillError::new("GUN-SKILL-STORE", format!("serialise store: {e}")))?;
    let tmp = store_dir.join("skill-records.json.tmp");
    std::fs::write(&tmp, format!("{text}\n")).map_err(|e| io_err("write store tmp", e))?;
    std::fs::rename(&tmp, store_path(store_dir)).map_err(|e| io_err("rename store", e))?;
    Ok(())
}

fn records_mut(store: &mut Value) -> &mut Vec<Value> {
    store
        .get_mut("records")
        .and_then(Value::as_array_mut)
        .expect("load_store guarantees a records array")
}

fn find_record<'a>(store: &'a Value, name: &str) -> Option<&'a Value> {
    store
        .get("records")
        .and_then(Value::as_array)?
        .iter()
        .find(|r| r.get("name").and_then(Value::as_str) == Some(name))
}

fn find_record_mut<'a>(store: &'a mut Value, name: &str) -> Option<&'a mut Value> {
    store
        .get_mut("records")
        .and_then(Value::as_array_mut)?
        .iter_mut()
        .find(|r| r.get("name").and_then(Value::as_str) == Some(name))
}

/// A blank record in the DESIGN §2 shape, at `recorded`.
pub fn blank_record(name: &str, class: &str, origin: &str, date: &str) -> Value {
    json!({
        "name": name,
        "content_label": CONTENT_LABEL,
        "class": class,
        "sources": {},
        "provenance": {
            "origin": origin,
            "first_recorded": date,
            "last_reconciled": date,
        },
        "card": Value::Null,
        "eval": {
            "dataset": "absent",
            "cases": 0,
            "negatives": 0,
            "estate_minimum_met": false,
            "sufficiency_structure_met": false,
            "last_checked": Value::Null,
        },
        "benchmark": {"state": "none", "runs": []},
        "validation": {
            "format": "not-run",
            "format_issues": [],
            "card": "not-run",
            "card_problems": [],
            "audit": "unaudited",
            "skillspector": {
                "state": "not-run",
                "score": Value::Null,
                "findings_by_severity": {},
                "report_ref": Value::Null,
                "posture": SKILLSPECTOR_POSTURE,
            },
        },
        "signature": {
            "oms": "absent",
            "method": Value::Null,
            "signer": Value::Null,
            "anchor": Value::Null,
            "signed_snapshot": Value::Null,
            "verified_date": Value::Null,
        },
        "lifecycle": {
            "state": "recorded",
            "log": [{
                "from": Value::Null, "to": "recorded",
                "date": date, "actor": "skill-ingest", "reason": "first recorded",
            }],
        },
    })
}

/// The `content_label` a SKILL.md declares, read from its
/// frontmatter (the label sits under `metadata:` in estate
/// frontmatter, so any line whose trimmed form starts with
/// the key counts). `None` = the tree declares no label.
pub fn declared_label(skill_md_text: &str) -> Option<String> {
    let (fm, _body) = skills::split_frontmatter(skill_md_text)?;
    for line in fm.lines() {
        if let Some(value) = line.trim().strip_prefix("content_label:") {
            let value = value.trim().trim_matches(|c| c == '"' || c == '\'');
            if !value.is_empty() {
                return Some(value.to_string());
            }
        }
    }
    None
}

/// One enumerated skill tree: name, dir, SKILL.md digest,
/// declared label (if any).
#[derive(Debug, Clone)]
pub struct TreeSkill {
    pub name: String,
    pub dir: PathBuf,
    pub skill_md_sha256: String,
    pub label: Option<String>,
}

/// Enumerate a source root's skill trees (immediate
/// subdirectories carrying SKILL.md), sorted by name.
/// A root that cannot be read enumerates empty; callers
/// that must distinguish that case check the root first
/// (reconcile records it `unreadable`).
pub fn enumerate_tree_root(root: &Path) -> Vec<TreeSkill> {
    let mut out: Vec<TreeSkill> = Vec::new();
    let Ok(read) = std::fs::read_dir(root) else {
        return out;
    };
    let mut dirs: Vec<PathBuf> = read.flatten().map(|d| d.path()).collect();
    dirs.sort();
    for dir in dirs {
        if out.len() >= SOURCE_SKILLS_MAX {
            break;
        }
        let skill_md = dir.join("SKILL.md");
        if !skill_md.is_file() {
            continue;
        }
        let Ok(bytes) = std::fs::read(&skill_md) else {
            continue;
        };
        let name = dir
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        let label = declared_label(&String::from_utf8_lossy(&bytes));
        out.push(TreeSkill {
            name,
            dir,
            skill_md_sha256: sha256_hex(&bytes),
            label,
        });
    }
    out
}

/// The tree a workflow leg should read for a record: the
/// primo-home source where present, else hatch, else the
/// record's own local path (plugins).
pub fn best_tree(record: &Value) -> Option<PathBuf> {
    for key in ["primo-home", "hatch", "local"] {
        if let Some(path) = record
            .get("sources")
            .and_then(|s| s.get(key))
            .and_then(|s| s.get("path"))
            .and_then(Value::as_str)
        {
            return Some(PathBuf::from(path));
        }
    }
    None
}

/// Run the eval leg over a record's best tree and store the
/// outcome (DESIGN §5.1). Below-bar and absent outcomes are
/// recorded states, not errors. Returns the eval report.
pub fn eval_record(store: &mut Value, name: &str, date: &str) -> SkillResult<Value> {
    let record = find_record(store, name).cloned().ok_or_else(|| {
        SkillError::new("GUN-SKILL-NO-SUCH", format!("no skill record named {name}"))
    })?;
    let report = match best_tree(&record) {
        Some(dir) => evals::check_evals(&dir, name),
        None => json!({
            "skill": name, "present": false, "valid": false,
            "issues": ["no readable source tree in the record"],
            "case_count": 0, "negative_count": 0,
            "estate_minimum_met": false, "sufficiency_structure_met": false,
        }),
    };
    let record = find_record_mut(store, name).expect("record checked above");
    record["eval"] = json!({
        "dataset": if report["present"] == json!(true) { "present" } else { "absent" },
        "cases": report["case_count"],
        "negatives": report["negative_count"],
        "estate_minimum_met": report["estate_minimum_met"],
        "sufficiency_structure_met": report["sufficiency_structure_met"],
        "last_checked": date,
        "issues": report["issues"],
    });
    Ok(report)
}

/// Lane-law check: a declared label that is not this twin's
/// is refused, naming the skill and the label seen.
fn check_label(name: &str, label: Option<&str>) -> SkillResult<()> {
    if let Some(label) = label
        && label != CONTENT_LABEL
    {
        return Err(SkillError::new(
            "GUN-SKILL-LANE",
            format!(
                "skill {name} declares content_label {label}; this twin's store \
                 carries only {CONTENT_LABEL} (Bloch lane law)"
            ),
        ));
    }
    Ok(())
}

/// Ingest one skill tree into the store under `source_key`
/// (DESIGN §3): create or refresh the record, run the eval
/// leg, leave card regeneration to the export leg. A tree
/// whose SKILL.md hash changed since the last reconcile
/// holds the record at `recorded` until the bar is re-met
/// (DESIGN §4: the bar withholds, it does not delete).
pub fn ingest_tree(
    store: &mut Value,
    source_key: &str,
    tree: &TreeSkill,
    date: &str,
    gate: &crate::skillscan::Gate,
    compat_gate: &crate::skillcompat::Gate,
) -> SkillResult<Value> {
    check_label(&tree.name, tree.label.as_deref())?;
    let existed = find_record(store, &tree.name).is_some();
    // skillscan gate (see `skillscan`): BLOCK refuses the enrol;
    // an unavailable checker fails closed for a NEW skill and is
    // recorded, not hidden, for an already-enrolled one. Gate::Off
    // is the explicit no-gate value: no scan, no stamp.
    let gate_off = matches!(gate, crate::skillscan::Gate::Off);
    let scan = if gate_off {
        None
    } else {
        match gate.scan(&tree.dir) {
            Ok(scan) if scan.verdict == crate::skillscan::Verdict::Block => {
                return Err(SkillError::new(
                    "GUN-SKILLSCAN-BLOCK",
                    format!(
                        "skillscan BLOCK for {}: score {} findings {}",
                        tree.name, scan.report["score"], scan.report["findings"]
                    ),
                ));
            }
            Ok(scan) => Some(scan),
            Err(detail) if !existed => {
                return Err(SkillError::new(
                    "GUN-SKILLSCAN-UNAVAILABLE",
                    format!(
                        "skillscan unavailable; refusing new enrolment of {}: {detail}",
                        tree.name
                    ),
                ));
            }
            Err(detail) => {
                // Already enrolled: the stamp below records
                // `unavailable` on the record; proceed.
                eprintln!("skillscan: {detail}");
                None
            }
        }
    };

    // skillcompat gate (see `skillcompat`): INCOMPATIBLE for
    // any listed agent refuses the enrol unless a recorded
    // disposition covers every blocking (agent, rule) pair;
    // an unavailable checker fails closed for a NEW skill and
    // is recorded, not hidden, for an already-enrolled one.
    // Gate::Off is the explicit no-gate value: no check, no
    // stamp.
    let compat_off = matches!(compat_gate, crate::skillcompat::Gate::Off);
    let compat = if compat_off {
        None
    } else {
        match compat_gate.check(&tree.dir, &tree.name) {
            Ok(check) if check.blocked() => {
                let pairs: Vec<String> = check
                    .hard
                    .iter()
                    .map(|(agent, rule)| format!("{agent}:{rule}"))
                    .collect();
                return Err(SkillError::new(
                    "GUN-SKILLCOMPAT-BLOCK",
                    format!(
                        "skillcompat INCOMPATIBLE for {}: {}",
                        tree.name,
                        pairs.join(", ")
                    ),
                ));
            }
            Ok(check) => Some(check),
            Err(detail) if !existed => {
                return Err(SkillError::new(
                    "GUN-SKILLCOMPAT-UNAVAILABLE",
                    format!(
                        "skillcompat unavailable; refusing new enrolment of {}: {detail}",
                        tree.name
                    ),
                ));
            }
            Err(detail) => {
                // Already enrolled: the stamp below records
                // `unavailable` on the record; proceed.
                eprintln!("skillcompat: {detail}");
                None
            }
        }
    };
    if !existed {
        let origin = format!("source:{source_key}");
        let record = blank_record(&tree.name, "skill", &origin, date);
        records_mut(store).push(record);
    }
    let mut changed = false;
    {
        let record = find_record_mut(store, &tree.name).expect("record exists");
        let prior = record
            .get("sources")
            .and_then(|s| s.get(source_key))
            .and_then(|s| s.get("skill_md_sha256"))
            .and_then(Value::as_str)
            .map(str::to_string);
        if prior.as_deref() != Some(tree.skill_md_sha256.as_str()) {
            changed = prior.is_some();
        }
        record["sources"][source_key] = json!({
            "present": true,
            "skill_md_sha256": tree.skill_md_sha256,
            "path": tree.dir.display().to_string(),
            "declared_label": tree.label,
        });
        if !gate_off {
            record["skillscan"] = match &scan {
                Some(scan) => json!({
                    "verdict": match scan.verdict {
                        crate::skillscan::Verdict::Clean => "CLEAN",
                        crate::skillscan::Verdict::Findings => "FINDINGS",
                        crate::skillscan::Verdict::Block => "BLOCK",
                    },
                    "score": scan.report["score"],
                    "findings": scan.report["findings"],
                }),
                None => json!({"verdict": "unavailable"}),
            };
        }

        if !compat_off {
            record["skillcompat"] = match &compat {
                Some(check) => json!({
                    "verdict": match check.verdict {
                        crate::skillcompat::Verdict::Compatible => "COMPATIBLE",
                        crate::skillcompat::Verdict::Warnings => {
                            "COMPATIBLE-WITH-WARNINGS"
                        }
                        crate::skillcompat::Verdict::Incompatible => "INCOMPATIBLE",
                    },
                    "hard": check
                        .hard
                        .iter()
                        .map(|(a, r)| json!({"agent": a, "rule": r}))
                        .collect::<Vec<_>>(),
                    "warnings": check.warnings,
                    "covered_by_disposition": check.covered,
                }),
                None => json!({"verdict": "unavailable"}),
            };
        }
        // Advisory slice-assessment stamp (SkillSlicer step
        // 3B, see `skillscan`): the deterministic gates above
        // have already decided this enrol; the stamp is
        // additive evidence only. It runs only when an assess
        // model is configured and the checker answers
        // `assess`; any failure stamps nothing, and no level
        // can change this enrol's outcome.
        if !gate_off {
            let assess_cfg = crate::skillscan::Gate::assess_config();
            if let Some(stamp) = gate.stamp_advisory(
                &tree.dir,
                assess_cfg.as_ref(),
                &crate::skillscan::Gate::data_dir(),
                &tree.name,
            ) {
                record["slice-assessment"] = stamp;
            }
        }
        record["provenance"]["last_reconciled"] = json!(date);
        if changed {
            let state = record["lifecycle"]["state"]
                .as_str()
                .unwrap_or("")
                .to_string();
            if state != "recorded" && state != "superseded" && state != "revoked" {
                record["lifecycle"]["log"].as_array_mut().expect("log array").push(json!({
                    "from": state, "to": "recorded", "date": date,
                    "actor": "skill-ingest",
                    "reason": "SKILL.md hash changed since last reconcile; held at recorded until the bar is re-met (D2)",
                }));
                record["lifecycle"]["state"] = json!("recorded");
            }
        }
    }
    let report = eval_record(store, &tree.name, date)?;
    Ok(json!({
        "skill": tree.name,
        "created": !existed,
        "hash_changed": changed,
        "eval": report,
    }))
}

/// Ingest a whole source root of skill trees. Per-skill
/// lane refusals are collected in the report, never fatal
/// to the root; a root that does not exist is an error.
pub fn ingest_root(
    store: &mut Value,
    source_key: &str,
    root: &Path,
    date: &str,
    gate: &crate::skillscan::Gate,
    compat_gate: &crate::skillcompat::Gate,
) -> SkillResult<Value> {
    if !root.is_dir() {
        return Err(SkillError::new(
            "GUN-SKILL-SOURCE",
            format!("source root {} is not a readable directory", root.display()),
        ));
    }
    let trees = enumerate_tree_root(root);
    let mut ingested: Vec<Value> = Vec::new();
    let mut refused: Vec<Value> = Vec::new();
    for tree in &trees {
        match ingest_tree(store, source_key, tree, date, gate, compat_gate) {
            Ok(report) => ingested.push(report),
            Err(e) => refused.push(json!({
                "skill": tree.name, "code": e.code, "message": e.message,
            })),
        }
    }
    Ok(json!({
        "source": source_key,
        "root": root.display().to_string(),
        "enumerated": trees.len(),
        "ingested": ingested.len(),
        "refused": refused,
    }))
}

/// Ingest the registry source: a registry repo's
/// `skills-snapshot.json` (the twin's registry data).
/// Entries join the store as `registry` sources; entries
/// whose home is a repo tree (`repo:<member>`) carry
/// provenance `registry-repo-tree` (DESIGN §3).
pub fn ingest_registry_snapshot(
    store: &mut Value,
    snapshot_path: &Path,
    date: &str,
) -> SkillResult<Value> {
    let bytes = std::fs::read(snapshot_path).map_err(|e| io_err("read registry snapshot", e))?;
    let doc: Value = serde_json::from_slice(&bytes).map_err(|e| {
        SkillError::new(
            "GUN-SKILL-SOURCE",
            format!("registry snapshot does not parse: {e}"),
        )
    })?;
    let entries = doc
        .get("entries")
        .and_then(Value::as_array)
        .ok_or_else(|| {
            SkillError::new(
                "GUN-SKILL-SOURCE",
                "registry snapshot carries no `entries` array".to_string(),
            )
        })?;
    let mut ingested = 0usize;
    let mut refused: Vec<Value> = Vec::new();
    for entry in entries {
        let Some(name) = entry.get("name").and_then(Value::as_str) else {
            continue;
        };
        let label = entry
            .get("provenance")
            .and_then(|p| p.get("content_label"))
            .and_then(Value::as_str);
        if let Err(e) = check_label(name, label) {
            refused.push(json!({"skill": name, "code": e.code, "message": e.message}));
            continue;
        }
        let home = entry.get("home").and_then(Value::as_str).unwrap_or("");
        if find_record(store, name).is_none() {
            let origin = if home.starts_with("repo:") {
                "registry-repo-tree"
            } else {
                "registry"
            };
            records_mut(store).push(blank_record(name, "skill", origin, date));
        }
        let record = find_record_mut(store, name).expect("record exists");
        record["sources"]["registry"] = json!({
            "present": true,
            "content_sha256": entry.get("content_sha256").cloned().unwrap_or(Value::Null),
            "home": home,
            "declared_label": label,
        });
        record["provenance"]["last_reconciled"] = json!(date);
        ingested += 1;
    }
    Ok(json!({
        "source": "registry",
        "snapshot": snapshot_path.display().to_string(),
        "entries": entries.len(),
        "ingested": ingested,
        "refused": refused,
    }))
}

/// The lifecycle transition machine (DESIGN §4). Forward
/// moves along the chain require their named prerequisite;
/// `published` is refused here — publication is an export
/// act; `superseded` / `revoked` are reachable from any
/// state and require a reason.
pub fn transition(
    store: &mut Value,
    name: &str,
    to: &str,
    actor: &str,
    reason: &str,
    date: &str,
) -> SkillResult<Value> {
    let record = find_record_mut(store, name).ok_or_else(|| {
        SkillError::new("GUN-SKILL-NO-SUCH", format!("no skill record named {name}"))
    })?;
    let from = record["lifecycle"]["state"]
        .as_str()
        .unwrap_or("recorded")
        .to_string();
    if to == "superseded" || to == "revoked" {
        if reason.trim().is_empty() {
            return Err(SkillError::new(
                "GUN-SKILL-TRANSITION",
                format!("transition to {to} requires a reason"),
            ));
        }
    } else if to == "published" {
        return Err(SkillError::new(
            "GUN-SKILL-TRANSITION",
            "publication is an export act (skill-export), not a hand transition".to_string(),
        ));
    } else {
        let to_idx = LIFECYCLE_CHAIN
            .iter()
            .position(|s| *s == to)
            .ok_or_else(|| {
                SkillError::new(
                    "GUN-SKILL-TRANSITION",
                    format!("unknown lifecycle state {to}"),
                )
            })?;
        let from_idx = LIFECYCLE_CHAIN.iter().position(|s| *s == from).unwrap_or(0);
        if to_idx <= from_idx {
            return Err(SkillError::new(
                "GUN-SKILL-TRANSITION",
                format!("transition {from} -> {to} does not move forward along the chain"),
            ));
        }
        let unmet = match to {
            "validated" => {
                let v = &record["validation"];
                !(v["format"] == json!("pass") && v["card"] == json!("pass"))
            }
            "eval-recorded" => record["eval"]["estate_minimum_met"] != json!(true),
            "benchmark-recorded" => record["benchmark"]["runs"]
                .as_array()
                .is_none_or(|r| r.is_empty()),
            "signed" => {
                record["signature"]["oms"] != json!("present")
                    || record["signature"]["verified_date"].is_null()
            }
            _ => false,
        };
        if unmet {
            return Err(SkillError::new(
                "GUN-SKILL-TRANSITION",
                format!(
                    "transition {from} -> {to} refused: its prerequisite is not met in the record"
                ),
            ));
        }
    }
    record["lifecycle"]["log"]
        .as_array_mut()
        .expect("log array")
        .push(json!({
            "from": from, "to": to, "date": date, "actor": actor, "reason": reason,
        }));
    record["lifecycle"]["state"] = json!(to);
    Ok(json!({"skill": name, "from": from, "to": to}))
}

/// The Wilson score interval half-width for a pass count
/// out of `total`, computed in code (DESIGN §5.2 — a
/// report's own arithmetic is never trusted). No runs at
/// all reads as the maximal half-width 1.0.
pub fn wilson_half_width(pass: u64, total: u64) -> f64 {
    if total == 0 {
        return 1.0;
    }
    let n = total as f64;
    let p = pass as f64 / n;
    let z = WILSON_Z;
    let denom = 1.0 + z * z / n;
    let spread = (p * (1.0 - p) / n + z * z / (4.0 * n * n)).sqrt();
    (z * spread) / denom
}

/// Whether a benchmark run meets the full sufficiency bar
/// of DESIGN §4, from the run's own counts.
pub fn sufficiency_met(cases: u64, negatives: u64, paired: u64, half_width: f64) -> bool {
    cases >= SUFFICIENCY_CASES_MIN
        && negatives >= 1
        && paired >= SUFFICIENCY_PAIRED_MIN
        && half_width <= WILSON_HALF_WIDTH_MAX
}

/// Set a record's benchmark state from a recorded run —
/// the single marking path. A `measured` marking below the
/// full sufficiency bar is REFUSED, named (DESIGN §4).
pub fn apply_benchmark_state(
    record: &mut Value,
    requested: &str,
    run: &Value,
) -> SkillResult<String> {
    let cases = run["cases"].as_u64().unwrap_or(0);
    let negatives = run["negatives"].as_u64().unwrap_or(0);
    let paired = run["paired_cases"].as_u64().unwrap_or(0);
    let half_width = run["wilson_half_width"].as_f64().unwrap_or(1.0);
    let sufficient = sufficiency_met(cases, negatives, paired, half_width);
    if requested == "measured" && !sufficient {
        return Err(SkillError::new(
            "GUN-SKILL-BENCH",
            format!(
                "benchmark state `measured` refused: the run is below the full \
                 sufficiency bar (cases {cases} >= {SUFFICIENCY_CASES_MIN}, \
                 negatives {negatives} >= 1, paired {paired} >= {SUFFICIENCY_PAIRED_MIN}, \
                 Wilson half-width {half_width:.3} <= {WILSON_HALF_WIDTH_MAX})"
            ),
        ));
    }
    let state = if sufficient {
        "measured"
    } else if requested == "measured" {
        unreachable!("refused above")
    } else {
        "provisional"
    };
    record["benchmark"]["state"] = json!(state);
    Ok(state.to_string())
}

/// `skill-benchmark record` (DESIGN §5.2): ingest a runner
/// report, recompute the Wilson half-width from its per-arm
/// counts, record the run, and set the benchmark state per
/// §4. A report claiming `measured` for a below-bar run is
/// refused named; the report's own arithmetic is never read
/// as the stamp.
///
/// Two report shapes are admitted: the pilot shape
/// (`arms.<arm>.pass`) and the Tier-3 shape
/// (`arms.<arm>.passed`, `wilson_half_width` as a per-arm
/// object). Every count the stamp depends on is REQUIRED —
/// a count that cannot be parsed refuses the ingest by
/// name; counts never default to 0. (Cure 2026-12-18: the
/// Tier-3 proof report, whose arms spell the pass count
/// `passed`, was fed to the pilot-only parser; both arms
/// silently defaulted to pass 0, Wilson recomputed to
/// 0.121 from the zeros, and the run was stamped a false
/// `measured`. RECORD-RESUMPTION-20261218 §6.)
pub fn record_benchmark(
    store: &mut Value,
    name: &str,
    report: &Value,
    date: &str,
) -> SkillResult<Value> {
    if find_record(store, name).is_none() {
        return Err(SkillError::new(
            "GUN-SKILL-NO-SUCH",
            format!("no skill record named {name}"),
        ));
    }
    let required = |path: String, value: &Value| -> SkillResult<u64> {
        value.as_u64().ok_or_else(|| {
            SkillError::new(
                "GUN-SKILL-BENCH",
                format!(
                    "benchmark report refused: {path} is missing or not a count — \
                     an unparseable count is never defaulted to 0"
                ),
            )
        })
    };
    // An arm's pass count: the Tier-3 shape spells it
    // `passed`, the pilot shape `pass`. Both spellings
    // present and disagreeing refuses the ingest.
    let arm_pass = |arm: &str| -> SkillResult<u64> {
        let obj = &report["arms"][arm];
        match (obj.get("passed"), obj.get("pass")) {
            (Some(a), Some(b)) => {
                let a = required(format!("arms.{arm}.passed"), a)?;
                let b = required(format!("arms.{arm}.pass"), b)?;
                if a != b {
                    return Err(SkillError::new(
                        "GUN-SKILL-BENCH",
                        format!(
                            "benchmark report refused: arms.{arm} carries both \
                             `passed` ({a}) and `pass` ({b}), and they disagree"
                        ),
                    ));
                }
                Ok(a)
            }
            (Some(a), None) => required(format!("arms.{arm}.passed"), a),
            (None, Some(b)) => required(format!("arms.{arm}.pass"), b),
            (None, None) => required(format!("arms.{arm}.passed"), &Value::Null),
        }
    };
    let cases = required("cases".to_string(), &report["cases"])?;
    let negatives = required("negatives".to_string(), &report["negatives"])?;
    let paired = required("paired_cases".to_string(), &report["paired_cases"])?;
    let with_pass = arm_pass("with_skill")?;
    let with_total = required(
        "arms.with_skill.total".to_string(),
        &report["arms"]["with_skill"]["total"],
    )?;
    let without_pass = arm_pass("without_skill")?;
    let without_total = required(
        "arms.without_skill.total".to_string(),
        &report["arms"]["without_skill"]["total"],
    )?;
    for (arm, pass, total) in [
        ("with_skill", with_pass, with_total),
        ("without_skill", without_pass, without_total),
    ] {
        if pass > total {
            return Err(SkillError::new(
                "GUN-SKILL-BENCH",
                format!(
                    "benchmark report refused: arms.{arm} pass count {pass} \
                     exceeds its total {total}"
                ),
            ));
        }
    }
    let half_width = wilson_half_width(with_pass, with_total);
    // The report's own Wilson arithmetic, when it carries
    // any (flat in the pilot shape, a per-arm object in the
    // Tier-3 shape), is cross-checked against the value
    // recomputed from its counts: recomputation governs the
    // stamp, but a report whose stated half-width disagrees
    // with its own counts is refused, not silently overridden.
    let stated = match &report["wilson_half_width"] {
        Value::Object(map) => map.get("with_skill").and_then(Value::as_f64),
        Value::Number(n) => n.as_f64(),
        _ => None,
    };
    if let Some(stated) = stated
        && (stated - half_width).abs() > 0.001
    {
        return Err(SkillError::new(
            "GUN-SKILL-BENCH",
            format!(
                "benchmark report refused: stated wilson_half_width \
                 {stated:.4} disagrees with the value recomputed from \
                 its arm counts ({half_width:.4})"
            ),
        ));
    }
    let run = json!({
        "date": date,
        "cases": cases,
        "negatives": negatives,
        "paired_cases": paired,
        "wilson_half_width": half_width,
        "with_skill": {"pass": with_pass, "total": with_total},
        "without_skill": {"pass": without_pass, "total": without_total},
        "verdict": report.get("verdict").cloned().unwrap_or(Value::Null),
        "report_ref": report.get("report_ref").cloned().unwrap_or(Value::Null),
    });
    let claimed = report
        .get("claimed_state")
        .and_then(Value::as_str)
        .unwrap_or("provisional");
    let record = find_record_mut(store, name).expect("record checked above");
    let state = apply_benchmark_state(record, claimed, &run)?;
    record["benchmark"]["runs"]
        .as_array_mut()
        .expect("runs array")
        .push(run.clone());
    Ok(json!({
        "skill": name,
        "state": state,
        "run": run,
    }))
}

fn require_fields(problems: &mut Vec<String>, path: &str, obj: &Value, fields: &[&str]) {
    for field in fields {
        if obj.get(field).is_none() {
            problems.push(format!("{path}.{field}: required field missing"));
        }
    }
}

fn check_enum(problems: &mut Vec<String>, path: &str, value: &Value, allowed: &[&str]) {
    match value.as_str() {
        Some(s) if allowed.contains(&s) => {}
        _ => problems.push(format!("{path}: {value} not one of {allowed:?}")),
    }
}

fn check_str(problems: &mut Vec<String>, path: &str, value: &Value) {
    if !value.is_string() {
        problems.push(format!("{path}: expected string"));
    }
}

fn is_hex64(s: &str) -> bool {
    s.len() == 64
        && s.chars()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
}

/// The Rust-side mirror of P0's `validate_card.py` rules
/// (DESIGN §5.3 step 2): the /1 core plus, for each v2 block
/// present, its required fields and enums. Problem strings
/// name field paths exactly as the Python validator does —
/// the sentinel pair is the standing control (a governance
/// block missing `license` fails naming
/// `estate.governance.license`).
pub fn validate_card(card: &Value) -> Vec<String> {
    let mut problems: Vec<String> = Vec::new();
    if !card.is_object() {
        return vec!["<card>: expected object".to_string()];
    }
    require_fields(
        &mut problems,
        "<card>",
        card,
        &["uri", "frontmatter", "files", "estate"],
    );
    if let Some(uri) = card.get("uri")
        && !(uri.as_str().is_some_and(|u| u.starts_with("skill://"))
            || uri.as_str().is_some_and(|u| u.starts_with("plugin://")))
    {
        problems.push("uri: expected string starting with 'skill://'".to_string());
    }
    if let Some(fm) = card.get("frontmatter") {
        if !fm.is_object() {
            problems.push("frontmatter: expected object".to_string());
        } else {
            require_fields(&mut problems, "frontmatter", fm, &["name", "description"]);
            if let Some(n) = fm.get("name")
                && n.as_str().is_none_or(|s| s.len() > 64)
            {
                problems.push("frontmatter.name: expected string of at most 64 chars".to_string());
            }
            if let Some(d) = fm.get("description")
                && d.as_str().is_none_or(|s| s.is_empty() || s.len() > 1024)
            {
                problems
                    .push("frontmatter.description: expected string of 1..1024 chars".to_string());
            }
        }
    }
    if let Some(files) = card.get("files") {
        if let Some(entries) = files.as_array() {
            for (idx, entry) in entries.iter().enumerate() {
                let epath = format!("files[{idx}]");
                if !entry.is_object() {
                    problems.push(format!("{epath}: expected object"));
                    continue;
                }
                require_fields(&mut problems, &epath, entry, &["uri", "digest", "size"]);
                if let Some(d) = entry.get("digest")
                    && !d
                        .as_str()
                        .is_some_and(|s| s.strip_prefix("sha256:").is_some_and(is_hex64))
                {
                    problems.push(format!("{epath}.digest: expected 'sha256:<64 hex>'"));
                }
                if let Some(s) = entry.get("size")
                    && !(s.is_u64() || s.as_i64().is_some_and(|n| n >= 0))
                {
                    problems.push(format!("{epath}.size: expected integer >= 0"));
                }
            }
        } else {
            problems.push("files: expected array".to_string());
        }
    }
    if let Some(estate) = card.get("estate") {
        if !estate.is_object() {
            problems.push("estate: expected object".to_string());
            return problems;
        }
        require_fields(
            &mut problems,
            "estate",
            estate,
            &["content_label", "skill_md_sha256", "audit", "served_from"],
        );
        if let Some(label) = estate.get("content_label") {
            check_enum(
                &mut problems,
                "estate.content_label",
                label,
                &["sfw", "nsfw"],
            );
        }
        if let Some(d) = estate.get("skill_md_sha256")
            && !d.as_str().is_some_and(is_hex64)
        {
            problems.push("estate.skill_md_sha256: expected 64 lowercase hex".to_string());
        }
        if let Some(audit) = estate.get("audit") {
            if !audit.is_object() {
                problems.push("estate.audit: expected object".to_string());
            } else {
                require_fields(&mut problems, "estate.audit", audit, &["verdict", "date"]);
                if let Some(v) = audit.get("verdict") {
                    check_enum(
                        &mut problems,
                        "estate.audit.verdict",
                        v,
                        &["clean", "flagged", "unaudited"],
                    );
                }
            }
        }
        if let Some(gov) = estate.get("governance") {
            if !gov.is_object() {
                problems.push("estate.governance: expected object".to_string());
            } else {
                require_fields(
                    &mut problems,
                    "estate.governance",
                    gov,
                    &[
                        "owner",
                        "license",
                        "use_case",
                        "geography",
                        "risks",
                        "output",
                    ],
                );
                for field in ["owner", "license", "use_case", "geography"] {
                    if let Some(v) = gov.get(field) {
                        check_str(&mut problems, &format!("estate.governance.{field}"), v);
                    }
                }
                if let Some(risks) = gov.get("risks") {
                    if let Some(items) = risks.as_array() {
                        for (idx, item) in items.iter().enumerate() {
                            require_fields(
                                &mut problems,
                                &format!("estate.governance.risks[{idx}]"),
                                item,
                                &["risk", "mitigation"],
                            );
                        }
                    } else {
                        problems.push("estate.governance.risks: expected array".to_string());
                    }
                }
                if let Some(output) = gov.get("output") {
                    if output.is_object() {
                        require_fields(
                            &mut problems,
                            "estate.governance.output",
                            output,
                            &["type", "format"],
                        );
                    } else {
                        problems.push("estate.governance.output: expected object".to_string());
                    }
                }
            }
        }
        if let Some(eval) = estate.get("eval") {
            if eval.is_object() {
                require_fields(
                    &mut problems,
                    "estate.eval",
                    eval,
                    &["dataset", "benchmark"],
                );
                if let Some(v) = eval.get("dataset") {
                    check_enum(
                        &mut problems,
                        "estate.eval.dataset",
                        v,
                        &["present", "absent"],
                    );
                }
                if let Some(v) = eval.get("benchmark") {
                    check_enum(
                        &mut problems,
                        "estate.eval.benchmark",
                        v,
                        &["measured", "provisional", "none"],
                    );
                }
                for field in ["verdict", "date", "report_ref"] {
                    if let Some(v) = eval.get(field) {
                        check_str(&mut problems, &format!("estate.eval.{field}"), v);
                    }
                }
            } else {
                problems.push("estate.eval: expected object".to_string());
            }
        }
        if let Some(sig) = estate.get("signature") {
            if sig.is_object() {
                require_fields(&mut problems, "estate.signature", sig, &["oms"]);
                if let Some(v) = sig.get("oms") {
                    check_enum(
                        &mut problems,
                        "estate.signature.oms",
                        v,
                        &["present", "absent"],
                    );
                }
                if let Some(v) = sig.get("method") {
                    check_enum(
                        &mut problems,
                        "estate.signature.method",
                        v,
                        &["key", "certificate", "sigstore"],
                    );
                }
            } else {
                problems.push("estate.signature: expected object".to_string());
            }
        }
        if let Some(env) = estate.get("environment") {
            if env.is_object() {
                require_fields(
                    &mut problems,
                    "estate.environment",
                    env,
                    &["flake", "lock", "verification"],
                );
                if let Some(v) = env.get("flake") {
                    check_enum(
                        &mut problems,
                        "estate.environment.flake",
                        v,
                        &["present", "absent"],
                    );
                }
                if let Some(v) = env.get("lock") {
                    check_enum(
                        &mut problems,
                        "estate.environment.lock",
                        v,
                        &["committed", "absent"],
                    );
                }
                if let Some(v) = env.get("verification") {
                    check_enum(
                        &mut problems,
                        "estate.environment.verification",
                        v,
                        &["verified", "unverified"],
                    );
                }
            } else {
                problems.push("estate.environment: expected object".to_string());
            }
        }
        if let Some(cs) = estate.get("category_state") {
            check_enum(
                &mut problems,
                "estate.category_state",
                cs,
                &["pre-spine", "spine"],
            );
        }
        if let Some(plugin) = estate.get("plugin") {
            problems.extend(validate_plugin_block(plugin));
        }
    }
    problems
}

/// The `estate.plugin` block's own checks (DESIGN §8):
/// targets a non-empty subset of the known targets, an
/// entrypoints object, and a per-target format string.
pub fn validate_plugin_block(block: &Value) -> Vec<String> {
    let mut problems: Vec<String> = Vec::new();
    if !block.is_object() {
        return vec!["estate.plugin: expected object".to_string()];
    }
    require_fields(
        &mut problems,
        "estate.plugin",
        block,
        &["targets", "entrypoints", "format"],
    );
    match block.get("targets").and_then(Value::as_array) {
        Some(targets) if !targets.is_empty() => {
            for t in targets {
                match t.as_str() {
                    Some(s) if PLUGIN_TARGETS.contains(&s) => {}
                    _ => problems.push(format!("estate.plugin.targets: {t} is not a known target")),
                }
            }
        }
        _ => problems.push("estate.plugin.targets: expected non-empty array".to_string()),
    }
    if let Some(ep) = block.get("entrypoints")
        && !ep.is_object()
    {
        problems.push("estate.plugin.entrypoints: expected object".to_string());
    }
    if let Some(fmt) = block.get("format")
        && !fmt.is_object()
    {
        problems.push("estate.plugin.format: expected object".to_string());
    }
    problems
}

/// `skill-validate` (DESIGN §5.3), in order: (1) the format
/// gate, (2) card validation against the freshly generated
/// card, (3) the audit state recorded as-is, (4) an optional
/// SkillSpector scan report recorded as evidence with the
/// constant posture — its score gates nothing. Drives the
/// `validated` transition when (1) and (2) pass and the
/// record sits at `recorded`.
pub fn validate_record(
    store: &mut Value,
    name: &str,
    scan_report: Option<&Value>,
    date: &str,
) -> SkillResult<Value> {
    let record = find_record(store, name).cloned().ok_or_else(|| {
        SkillError::new("GUN-SKILL-NO-SUCH", format!("no skill record named {name}"))
    })?;
    let class = record["class"].as_str().unwrap_or("skill").to_string();
    let (format_ok, format_issues, card_problems) = match best_tree(&record) {
        Some(dir) if class == "skill" => {
            let facts = skills::inspect_skill(&dir.join("SKILL.md"), "record-store");
            let (card, _truncated) =
                skillcard::build_card(&facts, "gunsmith-skill-validate", date, None);
            (
                facts.frontmatter_ok,
                facts.issues.clone(),
                validate_card(&card),
            )
        }
        Some(dir) => {
            let card = build_plugin_card(&record, &dir);
            (true, Vec::new(), validate_card(&card))
        }
        None => (
            false,
            vec!["no readable source tree in the record".to_string()],
            Vec::new(),
        ),
    };
    let record = find_record_mut(store, name).expect("record checked above");
    record["validation"]["format"] = json!(if format_ok { "pass" } else { "fail" });
    record["validation"]["format_issues"] = json!(format_issues);
    record["validation"]["card"] = json!(if card_problems.is_empty() {
        "pass"
    } else {
        "fail"
    });
    record["validation"]["card_problems"] = json!(card_problems);
    if let Some(scan) = scan_report {
        let findings = scan
            .get("findings_by_severity")
            .cloned()
            .unwrap_or_else(|| json!({}));
        record["validation"]["skillspector"] = json!({
            "state": "recorded",
            "score": scan.get("score").cloned().unwrap_or(Value::Null),
            "findings_by_severity": findings,
            "report_ref": scan.get("report_ref").cloned().unwrap_or(Value::Null),
            "posture": SKILLSPECTOR_POSTURE,
        });
    }
    let out = json!({
        "skill": name,
        "format": record["validation"]["format"],
        "card": record["validation"]["card"],
        "card_problems": record["validation"]["card_problems"],
        "skillspector": record["validation"]["skillspector"]["state"],
    });
    if format_ok && card_problems.is_empty() && record["lifecycle"]["state"] == json!("recorded") {
        let _ = transition(
            store,
            name,
            "validated",
            "skill-validate",
            "format gate and card validation pass",
            date,
        );
    }
    Ok(out)
}

/// Build the estate-skill-card/2-shaped card for a plugin
/// record (DESIGN §8): the same generator shape plus the
/// `estate.plugin` block.
pub fn build_plugin_card(record: &Value, dir: &Path) -> Value {
    let name = record["name"].as_str().unwrap_or("").to_string();
    let skill_md = dir.join("SKILL.md");
    let (sha, description) = if skill_md.is_file() {
        let bytes = std::fs::read(&skill_md).unwrap_or_default();
        let text = String::from_utf8_lossy(&bytes).to_string();
        let desc = skills::split_frontmatter(&text)
            .and_then(|(fm, _)| skills::frontmatter_scalar(&fm, "description"))
            .unwrap_or_default();
        (sha256_hex(&bytes), desc)
    } else {
        (sha256_hex(b""), format!("Plugin {name} (scaffolded)"))
    };
    let (files, _truncated) = skillcard::manifest(dir, &name);
    let targets = record.get("targets").cloned().unwrap_or_else(|| json!([]));
    let mut entrypoints = serde_json::Map::new();
    let mut format = serde_json::Map::new();
    if let Some(list) = targets.as_array() {
        for t in list {
            if let Some(t) = t.as_str() {
                entrypoints.insert(t.to_string(), json!(plugin_entrypoint(t, &name)));
                format.insert(t.to_string(), json!(plugin_format(t)));
            }
        }
    }
    json!({
        "uri": format!("plugin://{name}"),
        "frontmatter": {"name": name, "description": description},
        "files": files,
        "estate": {
            "content_label": CONTENT_LABEL,
            "skill_md_sha256": sha,
            "audit": {"verdict": "unaudited", "date": "1970-01-01"},
            "served_from": "gunsmith-plugin-card",
            "category_state": "pre-spine",
            "eval": {"dataset": record["eval"]["dataset"], "benchmark": record["benchmark"]["state"]},
            "signature": {"oms": record["signature"]["oms"]},
            "plugin": {
                "targets": targets,
                "entrypoints": entrypoints,
                "format": format,
            },
        },
    })
}

fn plugin_entrypoint(target: &str, name: &str) -> String {
    match target {
        "claude-code" => ".claude-plugin/plugin.json".to_string(),
        "codex" => ".codex-plugin/plugin.json".to_string(),
        "opencode" => format!("{name}.ts"),
        "phlow" => format!("{name}.py"),
        _ => String::new(),
    }
}

fn plugin_format(target: &str) -> String {
    match target {
        "claude-code" => "claude-plugin/1 (plugin.json + commands/agents/skills dirs)".to_string(),
        "codex" => {
            "codex-plugin/1 (.codex-plugin/plugin.json, read from live Codex cache)".to_string()
        }
        "opencode" => {
            "opencode-tool-module/1 (default-export tool() from @opencode-ai/plugin)".to_string()
        }
        "phlow" => {
            "phlow-tool-plugin/1 (TOOL_SPEC + run(), per phlow's example_tool.py)".to_string()
        }
        _ => String::new(),
    }
}

/// One source's enumeration for reconciliation: tree roots
/// give (name → digest, label); the registry snapshot gives
/// (name → content hash, label, home).
struct SourceView {
    present: BTreeMap<String, (String, Option<String>)>,
    repo_tree: BTreeSet<String>,
    readable: bool,
}

fn tree_view(root: &Path) -> SourceView {
    let readable = root.is_dir();
    let mut present = BTreeMap::new();
    if readable {
        for t in enumerate_tree_root(root) {
            present.insert(t.name.clone(), (t.skill_md_sha256.clone(), t.label.clone()));
        }
    }
    SourceView {
        present,
        repo_tree: BTreeSet::new(),
        readable,
    }
}

fn registry_view(snapshot: &Path) -> SourceView {
    let mut view = SourceView {
        present: BTreeMap::new(),
        repo_tree: BTreeSet::new(),
        readable: false,
    };
    let Ok(bytes) = std::fs::read(snapshot) else {
        return view;
    };
    let Ok(doc) = serde_json::from_slice::<Value>(&bytes) else {
        return view;
    };
    let Some(entries) = doc.get("entries").and_then(Value::as_array) else {
        return view;
    };
    view.readable = true;
    for entry in entries {
        let Some(name) = entry.get("name").and_then(Value::as_str) else {
            continue;
        };
        let hash = entry
            .get("content_sha256")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let label = entry
            .get("provenance")
            .and_then(|p| p.get("content_label"))
            .and_then(Value::as_str)
            .map(str::to_string);
        let home = entry.get("home").and_then(Value::as_str).unwrap_or("");
        if home.starts_with("repo:") {
            view.repo_tree.insert(name.to_string());
        }
        view.present.insert(name.to_string(), (hash, label));
    }
    view
}

fn push_capped(list: &mut Vec<Value>, item: Value) {
    if list.len() < ISSUES_MAX {
        list.push(item);
    }
}

/// `skill-reconcile` (DESIGN §3): enumerate the three
/// sources of record, compare against the store, and emit
/// the drift report. Label disagreements are named, never
/// silently resolved.
pub fn reconcile(
    store: &Value,
    hatch_root: &Path,
    primo_root: &Path,
    registry_snapshot: &Path,
) -> Value {
    let views: Vec<(&str, SourceView)> = vec![
        ("hatch", tree_view(hatch_root)),
        ("primo-home", tree_view(primo_root)),
        ("registry", registry_view(registry_snapshot)),
    ];
    let store_names: BTreeSet<String> = store
        .get("records")
        .and_then(Value::as_array)
        .map(|rs| {
            rs.iter()
                .filter_map(|r| r.get("name").and_then(Value::as_str).map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    let mut in_source_not_in_store: Vec<Value> = Vec::new();
    let mut in_store_not_in_source: Vec<Value> = Vec::new();
    let mut hash_drift: Vec<Value> = Vec::new();
    let mut label_disagreements: Vec<Value> = Vec::new();
    let mut unreadable: Vec<Value> = Vec::new();
    let mut all_names: BTreeSet<String> = store_names.clone();
    for (key, view) in &views {
        if !view.readable {
            unreadable.push(json!({"source": key}));
        }
        for name in view.present.keys() {
            all_names.insert(name.clone());
            if !store_names.contains(name) {
                push_capped(
                    &mut in_source_not_in_store,
                    json!({"skill": name, "source": key}),
                );
            }
        }
    }
    for name in &store_names {
        let mut seen_in: Vec<&str> = Vec::new();
        for (key, view) in &views {
            if view.present.contains_key(name) {
                seen_in.push(key);
            }
        }
        if seen_in.is_empty() {
            push_capped(
                &mut in_store_not_in_source,
                json!({"skill": name, "sources": []}),
            );
        }
    }
    for name in &all_names {
        let hatch_hash = views[0].1.present.get(name).map(|(h, _)| h.clone());
        let primo_hash = views[1].1.present.get(name).map(|(h, _)| h.clone());
        if let (Some(a), Some(b)) = (&hatch_hash, &primo_hash)
            && a != b
        {
            push_capped(
                &mut hash_drift,
                json!({"skill": name, "pair": "hatch vs primo-home",
                       "hatch": a, "primo-home": b}),
            );
        }
        let mut labels: BTreeMap<String, String> = BTreeMap::new();
        for (key, view) in &views {
            if let Some((_, Some(label))) = view.present.get(name) {
                labels.insert(key.to_string(), label.clone());
            }
        }
        let distinct: BTreeSet<&String> = labels.values().collect();
        if distinct.len() > 1 {
            push_capped(
                &mut label_disagreements,
                json!({"skill": name, "labels": labels}),
            );
        }
    }
    let repo_tree: Vec<Value> = views[2]
        .1
        .repo_tree
        .iter()
        .map(|n| json!({"skill": n, "provenance": "registry-repo-tree"}))
        .collect();
    json!({
        "store_count": store_names.len(),
        "source_counts": {
            "hatch": views[0].1.present.len(),
            "primo-home": views[1].1.present.len(),
            "registry": views[2].1.present.len(),
        },
        "unreadable_sources": unreadable,
        "in_source_not_in_store": in_source_not_in_store,
        "in_store_not_in_source": in_store_not_in_source,
        "hash_drift": hash_drift,
        "label_disagreements": label_disagreements,
        "registry_repo_tree": repo_tree,
    })
}

/// Render a card to its Markdown published form: the card's
/// state lines in the registry's terse register, with the
/// full card JSON carried in a fenced block.
pub fn render_card_md(card: &Value) -> String {
    let name = card["frontmatter"]["name"].as_str().unwrap_or("");
    let desc = card["frontmatter"]["description"].as_str().unwrap_or("");
    let estate = &card["estate"];
    format!(
        "# skill-card: {name}\n\n{desc}\n\n- content_label: {}\n- audit: {}\n- eval: dataset={} benchmark={}\n- signature: oms={}\n- category_state: {}\n\n```json\n{}\n```\n",
        estate["content_label"].as_str().unwrap_or(""),
        estate["audit"]["verdict"].as_str().unwrap_or(""),
        estate["eval"]["dataset"].as_str().unwrap_or(""),
        estate["eval"]["benchmark"].as_str().unwrap_or(""),
        estate["signature"]["oms"].as_str().unwrap_or(""),
        estate["category_state"].as_str().unwrap_or(""),
        serde_json::to_string_pretty(card).unwrap_or_default(),
    )
}

/// The honest BENCHMARK.md for a record: its recorded runs,
/// or the no-live-results form (DESIGN §6).
pub fn render_benchmark_md(record: &Value) -> String {
    let name = record["name"].as_str().unwrap_or("");
    let runs = record["benchmark"]["runs"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    if runs.is_empty() {
        return format!(
            "# BENCHMARK: {name}\n\nNo live benchmark results recorded for this skill.\nBenchmark state: none. Security / discoverability / effectiveness: UNMEASURED.\n"
        );
    }
    let mut out = format!(
        "# BENCHMARK: {name}\n\nBenchmark state: {}\n",
        record["benchmark"]["state"].as_str().unwrap_or("none")
    );
    for run in &runs {
        out.push_str(&format!(
            "- {}: cases={} negatives={} paired={} wilson_half_width={:.3} verdict={}\n",
            run["date"].as_str().unwrap_or(""),
            run["cases"].as_u64().unwrap_or(0),
            run["negatives"].as_u64().unwrap_or(0),
            run["paired_cases"].as_u64().unwrap_or(0),
            run["wilson_half_width"].as_f64().unwrap_or(1.0),
            run["verdict"].as_str().unwrap_or(""),
        ));
    }
    out.push_str("Dimensions scored by the deterministic pilot arms: correctness, efficiency. Security / discoverability / effectiveness: UNMEASURED unless a run records them.\n");
    out
}

/// Assemble the published directory form of one record
/// (DESIGN §6) under `published_root/<name>/`: the skill's
/// own files + generated `skill-card.md` + generated
/// `BENCHMARK.md`. Returns the assembled directory.
pub fn assemble_published_form(
    record: &Value,
    card: &Value,
    published_root: &Path,
) -> SkillResult<PathBuf> {
    let name = record["name"].as_str().unwrap_or("");
    let tree = best_tree(record).ok_or_else(|| {
        SkillError::new(
            "GUN-SKILL-EXPORT",
            format!("skill {name} has no readable source tree to publish"),
        )
    })?;
    let out_dir = published_root.join(name);
    let _ = std::fs::remove_dir_all(&out_dir);
    copy_tree(&tree, &out_dir)?;
    std::fs::write(out_dir.join("skill-card.md"), render_card_md(card))
        .map_err(|e| io_err("write skill-card.md", e))?;
    std::fs::write(out_dir.join("BENCHMARK.md"), render_benchmark_md(record))
        .map_err(|e| io_err("write BENCHMARK.md", e))?;
    Ok(out_dir)
}

fn copy_tree(src: &Path, dst: &Path) -> SkillResult<()> {
    std::fs::create_dir_all(dst).map_err(|e| io_err("create published dir", e))?;
    let mut stack: Vec<PathBuf> = vec![src.to_path_buf()];
    while let Some(current) = stack.pop() {
        let read = std::fs::read_dir(&current).map_err(|e| io_err("read tree", e))?;
        for entry in read.flatten() {
            let path = entry.path();
            let Ok(rel) = path.strip_prefix(src) else {
                continue;
            };
            let target = dst.join(rel);
            let Ok(ft) = entry.file_type() else { continue };
            if ft.is_dir() {
                std::fs::create_dir_all(&target).map_err(|e| io_err("create dir", e))?;
                stack.push(path);
            } else if ft.is_file() {
                if let Some(parent) = target.parent() {
                    std::fs::create_dir_all(parent).map_err(|e| io_err("create dir", e))?;
                }
                std::fs::copy(&path, &target).map_err(|e| io_err("copy file", e))?;
            }
        }
    }
    Ok(())
}

/// The card the export leg generates for one record, with
/// the record's workflow state folded in (benchmark state,
/// signature state, eval dataset) — cards exist only as
/// generated here (D5).
pub fn export_card(record: &Value, date: &str) -> SkillResult<(Value, bool)> {
    let name = record["name"].as_str().unwrap_or("");
    if record["class"].as_str() == Some("plugin") {
        let dir = best_tree(record).ok_or_else(|| {
            SkillError::new("GUN-SKILL-EXPORT", format!("plugin {name} has no tree"))
        })?;
        return Ok((build_plugin_card(record, &dir), false));
    }
    let dir = best_tree(record).ok_or_else(|| {
        SkillError::new(
            "GUN-SKILL-EXPORT",
            format!("skill {name} has no readable source tree"),
        )
    })?;
    let facts = skills::inspect_skill(&dir.join("SKILL.md"), "record-store");
    let governance = governance_of(record);
    let (mut card, truncated) =
        skillcard::build_card(&facts, INDEX_FORMAT, date, governance.as_ref());
    card["estate"]["eval"]["benchmark"] = record["benchmark"]["state"].clone();
    if let Some(run) = record["benchmark"]["runs"]
        .as_array()
        .and_then(|r| r.last())
    {
        // Only non-null run fields enter the card: the schema
        // requires these fields, when present, to be strings
        // (validate_card.py checks a present key's type,
        // null included).
        for field in ["verdict", "date", "report_ref"] {
            if !run[field].is_null() {
                card["estate"]["eval"][field] = run[field].clone();
            }
        }
    }
    card["estate"]["signature"]["oms"] = record["signature"]["oms"].clone();
    if record["signature"]["oms"] == json!("present") {
        card["estate"]["signature"]["method"] = record["signature"]["method"].clone();
        card["estate"]["signature"]["signer"] = record["signature"]["signer"].clone();
        card["estate"]["signature"]["signed_snapshot"] =
            record["signature"]["signed_snapshot"].clone();
        card["estate"]["signature"]["verified_date"] = record["signature"]["verified_date"].clone();
    }
    Ok((card, truncated))
}

/// Governance data carried by the record itself (a caller
/// that holds reviewed governance data stores it under
/// `governance` at ingest); absent data emits no block —
/// a generated risk nobody assessed is worse than an
/// absent one (CARD-SCHEMA §3.1).
fn governance_of(record: &Value) -> Option<skillcard::GovernanceData> {
    let gov = record.get("governance")?;
    if !gov.is_object() {
        return None;
    }
    let text = |key: &str| gov.get(key).and_then(Value::as_str).map(str::to_string);
    Some(skillcard::GovernanceData {
        owner: text("owner")?,
        license: text("license")?,
        use_case: text("use_case")?,
        geography: text("geography")?,
        risks: gov
            .get("risks")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(|item| {
                        Some((
                            item.get("risk")?.as_str()?.to_string(),
                            item.get("mitigation")?.as_str()?.to_string(),
                        ))
                    })
                    .collect()
            })
            .unwrap_or_default(),
        output_type: gov.get("output")?.get("type")?.as_str()?.to_string(),
        output_format: gov.get("output")?.get("format")?.as_str()?.to_string(),
        references: gov
            .get("references")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(|v| v.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default(),
    })
}

/// `skill-export` (DESIGN §5.4): regenerate every active
/// record's card, emit the registry index, the skills
/// snapshot, the published forms, and the llms.txt state
/// data — all FROM the store, into the twin's export dir.
/// Publication is this act: a record at `signed` whose form
/// is in the export transitions to `published`.
pub fn export_store(store: &mut Value, export_dir: &Path, date: &str) -> SkillResult<Value> {
    std::fs::create_dir_all(export_dir).map_err(|e| io_err("create export dir", e))?;
    let cards_dir = export_dir.join("cards");
    let published_root = export_dir.join("published");
    std::fs::create_dir_all(&cards_dir).map_err(|e| io_err("create cards dir", e))?;
    let names: Vec<String> = store
        .get("records")
        .and_then(Value::as_array)
        .map(|rs| {
            rs.iter()
                .filter(|r| {
                    !matches!(
                        r["lifecycle"]["state"].as_str(),
                        Some("superseded") | Some("revoked")
                    )
                })
                .filter_map(|r| r.get("name").and_then(Value::as_str).map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    let mut entries: Vec<Value> = Vec::new();
    let mut cards: Vec<Value> = Vec::new();
    let mut llms_lines: Vec<String> = Vec::new();
    let mut published_now: Vec<String> = Vec::new();
    let mut skipped: Vec<Value> = Vec::new();
    for name in &names {
        let record = find_record(store, name).cloned().expect("name from store");
        let (card, _truncated) = match export_card(&record, date) {
            Ok(pair) => pair,
            Err(e) => {
                skipped.push(json!({"skill": name, "code": e.code, "message": e.message}));
                continue;
            }
        };
        std::fs::write(
            cards_dir.join(format!("{name}.json")),
            format!(
                "{}\n",
                serde_json::to_string_pretty(&card).unwrap_or_default()
            ),
        )
        .map_err(|e| io_err("write card", e))?;
        if best_tree(&record).is_some() {
            let _ = assemble_published_form(&record, &card, &published_root);
        }
        entries.push(json!({
            "name": name,
            "content_label": CONTENT_LABEL,
            "class": record["class"],
            "lifecycle": record["lifecycle"]["state"],
            "skill_md_sha256": card["estate"]["skill_md_sha256"],
            "eval": record["eval"],
            "benchmark_state": record["benchmark"]["state"],
            "signature": record["signature"]["oms"],
            "card": format!("cards/{name}.json"),
        }));
        llms_lines.push(format!(
            "{name}: audit={} eval={} benchmark={} signature={}",
            record["validation"]["audit"]
                .as_str()
                .unwrap_or("unaudited"),
            record["eval"]["dataset"].as_str().unwrap_or("absent"),
            record["benchmark"]["state"].as_str().unwrap_or("none"),
            record["signature"]["oms"].as_str().unwrap_or("absent"),
        ));
        cards.push(card);
        if record["lifecycle"]["state"] == json!("signed") {
            published_now.push(name.clone());
        }
        let record_mut = find_record_mut(store, name).expect("record exists");
        record_mut["card"] = cards.last().cloned().unwrap_or(Value::Null);
    }
    let index = json!({
        "format": INDEX_FORMAT,
        "generated_at": date,
        "twin": "gunsmith",
        "content_label": CONTENT_LABEL,
        "count": entries.len(),
        "entries": entries,
    });
    std::fs::write(
        export_dir.join("index.json"),
        format!(
            "{}\n",
            serde_json::to_string_pretty(&index).unwrap_or_default()
        ),
    )
    .map_err(|e| io_err("write index", e))?;
    let snapshot = json!({
        "format": INDEX_FORMAT,
        "generated_at": date,
        "cards": cards,
    });
    std::fs::write(
        export_dir.join("snapshot.json"),
        format!(
            "{}\n",
            serde_json::to_string_pretty(&snapshot).unwrap_or_default()
        ),
    )
    .map_err(|e| io_err("write snapshot", e))?;
    std::fs::write(
        export_dir.join("llms-state.txt"),
        format!("{}\n", llms_lines.join("\n")),
    )
    .map_err(|e| io_err("write llms state", e))?;
    for name in &published_now {
        let record = find_record_mut(store, name).expect("record exists");
        record["lifecycle"]["log"]
            .as_array_mut()
            .expect("log array")
            .push(json!({
                "from": "signed", "to": "published", "date": date,
                "actor": "skill-export", "reason": "the skill is in the twin's current export",
            }));
        record["lifecycle"]["state"] = json!("published");
    }
    Ok(json!({
        "index_format": INDEX_FORMAT,
        "exported": entries.len(),
        "published_now": published_now.len(),
        "skipped": skipped,
        "export_dir": export_dir.display().to_string(),
    }))
}

/// `registry-verify` (DESIGN §5.5): the gate set over an
/// export — snapshot presence, index/card/feed/count drift
/// classes named, zero drift required for a pass verdict.
pub fn registry_verify(store: &Value, export_dir: &Path) -> Value {
    let mut drift: Vec<Value> = Vec::new();
    let read_json = |path: &Path| -> Option<Value> {
        std::fs::read(path)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
    };
    let index = read_json(&export_dir.join("index.json"));
    let snapshot = read_json(&export_dir.join("snapshot.json"));
    if snapshot.is_none() {
        drift.push(json!({"code": "GUN-REGV-SNAPSHOT-MISSING",
                          "detail": "snapshot.json absent or unparseable in the export"}));
    }
    let Some(index) = index else {
        drift.push(json!({"code": "GUN-REGV-INDEX-DRIFT",
                          "detail": "index.json absent or unparseable in the export"}));
        return json!({"verdict": "drift", "drift": drift});
    };
    if index["format"] != json!(INDEX_FORMAT) {
        drift.push(json!({"code": "GUN-REGV-INDEX-DRIFT",
                          "detail": format!("index format {} != {INDEX_FORMAT}", index["format"])}));
    }
    let entries = index["entries"].as_array().cloned().unwrap_or_default();
    let store_records = store["records"].as_array().cloned().unwrap_or_default();
    let active: Vec<&Value> = store_records
        .iter()
        .filter(|r| {
            !matches!(
                r["lifecycle"]["state"].as_str(),
                Some("superseded") | Some("revoked")
            ) && r.get("card").is_some_and(|c| !c.is_null())
        })
        .collect();
    if entries.len() != active.len() {
        drift.push(json!({"code": "GUN-REGV-COUNT-MISMATCH",
                          "detail": format!("index carries {} entries; the store carries {} exported records", entries.len(), active.len())}));
    }
    let entry_names: BTreeSet<String> = entries
        .iter()
        .filter_map(|e| e["name"].as_str().map(str::to_string))
        .collect();
    for record in &active {
        let name = record["name"].as_str().unwrap_or("");
        if !entry_names.contains(name) {
            drift.push(json!({"code": "GUN-REGV-ENTRY-DRIFT",
                              "detail": format!("record {name} missing from the index")}));
            continue;
        }
        let card_path = export_dir.join("cards").join(format!("{name}.json"));
        match read_json(&card_path) {
            Some(card) => {
                if card["estate"]["skill_md_sha256"] != record["card"]["estate"]["skill_md_sha256"] {
                    drift.push(json!({"code": "GUN-REGV-ENTRY-DRIFT",
                                      "detail": format!("card for {name} disagrees with the store record")}));
                }
            }
            None => drift.push(json!({"code": "GUN-REGV-ENTRY-DRIFT",
                                      "detail": format!("card file for {name} absent or unparseable")})),
        }
    }
    if let Some(snapshot) = &snapshot {
        let snap_cards = snapshot["cards"].as_array().map(|c| c.len()).unwrap_or(0);
        if snap_cards != entries.len() {
            drift.push(json!({"code": "GUN-REGV-COUNT-MISMATCH",
                              "detail": format!("snapshot carries {snap_cards} cards; index carries {}", entries.len())}));
        }
    }
    let llms = std::fs::read_to_string(export_dir.join("llms-state.txt")).unwrap_or_default();
    let llms_count = llms.lines().filter(|l| !l.trim().is_empty()).count();
    if llms_count != entries.len() {
        drift.push(json!({"code": "GUN-REGV-FEED-INVALID",
                          "detail": format!("llms-state.txt carries {llms_count} lines; index carries {}", entries.len())}));
    }
    json!({
        "verdict": if drift.is_empty() { "pass" } else { "drift" },
        "drift": drift,
        "index_entries": entries.len(),
        "store_exported_records": active.len(),
    })
}

/// Load the signing config (DESIGN §6). The config names
/// the pilot chain's files, the dev shell that supplies the
/// pinned `model_signing`, and the registered estate-root
/// fingerprints (empty in this commission — the real root
/// ceremony is the Owner's pending act).
pub fn load_signing_config(store_dir: &Path) -> SkillResult<Value> {
    let path = signing_config_path(store_dir);
    if !path.is_file() {
        return Err(SkillError::new(
            "GUN-SKILL-SIGN-CONFIG",
            "no signing chain is configured: this leg depends on a pilot chain \
             config (skill-signing.json in the twin's state dir), or on the \
             Owner's estate-root registration (CEREMONY.md of record)"
                .to_string(),
        ));
    }
    let bytes = std::fs::read(&path).map_err(|e| io_err("read signing config", e))?;
    serde_json::from_slice(&bytes).map_err(|e| {
        SkillError::new(
            "GUN-SKILL-SIGN-CONFIG",
            format!("signing config does not parse: {e}"),
        )
    })
}

/// The anchor a chain earns: `estate-root` only when the
/// root fingerprint is registered in the twin's config;
/// `pilot` when it matches the configured pilot chain;
/// anything else is refused named (DESIGN §6).
pub fn anchor_for(root_fingerprint: &str, config: &Value) -> SkillResult<String> {
    let registered = config
        .get("registered_root_fingerprints")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    if registered
        .iter()
        .any(|f| f.as_str() == Some(root_fingerprint))
    {
        return Ok("estate-root".to_string());
    }
    let pilot_fp = config
        .get("pilot")
        .and_then(|p| p.get("root_fingerprint"))
        .and_then(Value::as_str)
        .unwrap_or("");
    if !pilot_fp.is_empty() && pilot_fp == root_fingerprint {
        return Ok("pilot".to_string());
    }
    Err(SkillError::new(
        "GUN-SKILL-SIGN-ANCHOR",
        format!(
            "root fingerprint {root_fingerprint} matches neither the configured \
             pilot chain nor a registered estate root; the estate-root anchor \
             is issuable only against a root fingerprint registered in the \
             twin's config (the Owner's root ceremony is the pending act)"
        ),
    ))
}

/// SHA-256 fingerprint (colon-free hex) of a certificate
/// file's DER bytes, via the system openssl — the same
/// fingerprint shape CEREMONY.md records.
pub fn cert_fingerprint(cert_path: &Path) -> SkillResult<String> {
    let out = Command::new("openssl")
        .args([
            "x509",
            "-in",
            &cert_path.display().to_string(),
            "-noout",
            "-fingerprint",
            "-sha256",
        ])
        .output()
        .map_err(|e| io_err("run openssl", e))?;
    if !out.status.success() {
        return Err(SkillError::new(
            "GUN-SKILL-SIGN",
            format!("openssl fingerprint failed for {}", cert_path.display()),
        ));
    }
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    let fp = text
        .split('=')
        .nth(1)
        .unwrap_or("")
        .trim()
        .replace(':', "")
        .to_lowercase();
    if !is_hex64(&fp) {
        return Err(SkillError::new(
            "GUN-SKILL-SIGN",
            format!("openssl returned an unparseable fingerprint: {text}"),
        ));
    }
    Ok(fp)
}

/// Run one pinned `model_signing` leg through the configured
/// dev shell, bounded by `SIGN_TIMEOUT_SECS`.
fn model_signing(config: &Value, args: &[String]) -> SkillResult<String> {
    let shell = config.get("shell").and_then(Value::as_str).ok_or_else(|| {
        SkillError::new(
            "GUN-SKILL-SIGN-CONFIG",
            "signing config carries no `shell` (the qompass-wt dev shell of record)".to_string(),
        )
    })?;
    let mut full: Vec<String> = vec![
        SIGN_TIMEOUT_SECS.to_string(),
        "nix".to_string(),
        "develop".to_string(),
        shell.to_string(),
        "-c".to_string(),
        "model_signing".to_string(),
    ];
    full.extend(args.iter().cloned());
    let out = Command::new("timeout")
        .args(&full)
        .output()
        .map_err(|e| io_err("run model_signing", e))?;
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    if !out.status.success() {
        return Err(SkillError::new(
            "GUN-SKILL-SIGN",
            format!(
                "model_signing {} failed: {}",
                args.first().cloned().unwrap_or_default(),
                text.trim()
            ),
        ));
    }
    Ok(text)
}

/// The digest a signature covers: SHA-256 over the sorted
/// (relative path, digest) lines of the published form,
/// excluding the detached signature itself.
pub fn published_snapshot_digest(dir: &Path) -> String {
    let (files, _truncated) = skillcard::manifest(dir, "");
    let mut lines: Vec<String> = files
        .iter()
        .filter(|f| !f["uri"].as_str().unwrap_or("").ends_with("skill.oms.sig"))
        .map(|f| {
            format!(
                "{} {}",
                f["uri"].as_str().unwrap_or(""),
                f["digest"].as_str().unwrap_or("")
            )
        })
        .collect();
    lines.sort();
    sha256_hex(lines.join("\n").as_bytes())
}

/// `skill-sign` (DESIGN §6): sign a record's published
/// directory form with the configured pilot chain. Sets the
/// signature block except `verified_date` — that stamp
/// belongs to the verify leg alone (P2 delta 3).
pub fn sign_record(
    store: &mut Value,
    store_dir: &Path,
    name: &str,
    published_dir: &Path,
) -> SkillResult<Value> {
    let config = load_signing_config(store_dir)?;
    let pilot = config.get("pilot").cloned().unwrap_or(Value::Null);
    let root_crt = pilot["root_crt"].as_str().unwrap_or("");
    if root_crt.is_empty() {
        return Err(SkillError::new(
            "GUN-SKILL-SIGN-CONFIG",
            "signing config carries no pilot chain".to_string(),
        ));
    }
    let root_fp = cert_fingerprint(Path::new(root_crt))?;
    let anchor = anchor_for(&root_fp, &config)?;
    if find_record(store, name).is_none() {
        return Err(SkillError::new(
            "GUN-SKILL-NO-SUCH",
            format!("no skill record named {name}"),
        ));
    }
    let args: Vec<String> = vec![
        "sign".to_string(),
        "certificate".to_string(),
        published_dir.display().to_string(),
        "--private_key".to_string(),
        pilot["signer_key"].as_str().unwrap_or("").to_string(),
        "--signing_certificate".to_string(),
        pilot["signer_crt"].as_str().unwrap_or("").to_string(),
        "--certificate_chain".to_string(),
        root_crt.to_string(),
        "--signature".to_string(),
        published_dir.join("skill.oms.sig").display().to_string(),
        "--ignore-paths".to_string(),
        "skill.oms.sig".to_string(),
    ];
    let output = model_signing(&config, &args)?;
    let snapshot = published_snapshot_digest(published_dir);
    let record = find_record_mut(store, name).expect("record checked above");
    record["signature"] = json!({
        "oms": "present",
        "method": "certificate",
        "signer": pilot.get("signer").cloned().unwrap_or(Value::Null),
        "anchor": anchor,
        "signed_snapshot": snapshot,
        "verified_date": Value::Null,
    });
    Ok(json!({"skill": name, "anchor": anchor, "output": output.trim()}))
}

/// `skill-verify-signature` (DESIGN §6): run `verify
/// certificate` against the configured anchor chain and
/// restamp `verified_date` ONLY from this run's result.
pub fn verify_signature(
    store: &mut Value,
    store_dir: &Path,
    name: &str,
    published_dir: &Path,
    date: &str,
) -> SkillResult<Value> {
    let config = load_signing_config(store_dir)?;
    let pilot = config.get("pilot").cloned().unwrap_or(Value::Null);
    let root_crt = pilot["root_crt"].as_str().unwrap_or("");
    let args: Vec<String> = vec![
        "verify".to_string(),
        "certificate".to_string(),
        published_dir.display().to_string(),
        "--signature".to_string(),
        published_dir.join("skill.oms.sig").display().to_string(),
        "--certificate_chain".to_string(),
        root_crt.to_string(),
        "--ignore-paths".to_string(),
        "skill.oms.sig".to_string(),
    ];
    let output = model_signing(&config, &args)?;
    let record = find_record_mut(store, name).ok_or_else(|| {
        SkillError::new("GUN-SKILL-NO-SUCH", format!("no skill record named {name}"))
    })?;
    record["signature"]["verified_date"] = json!(date);
    Ok(json!({"skill": name, "verified_date": date, "output": output.trim()}))
}

/// Build one surface's access bundle from the store
/// (DESIGN §7). The Azoth bundle is SFW-only by this twin's
/// construction — and the builder refuses, in code, any
/// record whose label is not this twin's, for every surface.
pub fn build_bundle(store: &Value, surface: &str, export_dir: &Path) -> SkillResult<Value> {
    if !SURFACES.contains(&surface) {
        return Err(SkillError::new(
            "GUN-SKILL-BUNDLE",
            format!("unknown surface {surface}"),
        ));
    }
    let records = store["records"].as_array().cloned().unwrap_or_default();
    let mut names: Vec<String> = Vec::new();
    for record in &records {
        if record["content_label"].as_str() != Some(CONTENT_LABEL) {
            return Err(SkillError::new(
                "GUN-SKILL-LANE",
                format!(
                    "access bundle for {surface} refused: record {} carries content_label {}; \
                     this twin's bundles carry only {CONTENT_LABEL}",
                    record["name"].as_str().unwrap_or(""),
                    record["content_label"].as_str().unwrap_or(""),
                ),
            ));
        }
        if !matches!(
            record["lifecycle"]["state"].as_str(),
            Some("superseded") | Some("revoked")
        ) {
            names.push(record["name"].as_str().unwrap_or("").to_string());
        }
    }
    names.sort();
    let mcp = json!({
        "server": "gunsmith",
        "transport": "stdio",
        "command": "/opt/gunsmith/bin/gunsmith",
        "args": ["serve"],
        "registry": "gunsmith",
        "content_label": CONTENT_LABEL,
    });
    let bundle = match surface {
        "claude-code" => json!({
            "surface": surface, "form": "claude-code-config-fragment",
            "mcp_servers": {"gunsmith": mcp},
            "skills_snapshot": export_dir.join("snapshot.json").display().to_string(),
            "skills_count": names.len(),
        }),
        "codex" => json!({
            "surface": surface, "form": "codex-config-toml-fragment",
            "toml": "[mcp_servers.gunsmith]\ncommand = \"/opt/gunsmith/bin/gunsmith\"\nargs = [\"serve\"]\n",
            "skills_snapshot": export_dir.join("snapshot.json").display().to_string(),
            "skills_count": names.len(),
        }),
        "opencode" => json!({
            "surface": surface, "form": "opencode-link-set",
            "mcp": {"gunsmith": {"type": "local", "command": ["/opt/gunsmith/bin/gunsmith", "serve"]}},
            "links": names.iter().map(|n| json!({
                "link": format!("~/.config/opencode/skills/{n}"),
                "target": export_dir.join("published").join(n).display().to_string(),
            })).collect::<Vec<_>>(),
            "skills_count": names.len(),
        }),
        "openshell" => json!({
            "surface": surface, "form": "openshell-gateway-fragment",
            "mcp_endpoints": {"gunsmith": mcp},
            "note": "the peer twin's endpoint joins from its own bundle; no bundle is written by two lanes",
            "skills_count": names.len(),
        }),
        "phlow" => json!({
            "surface": surface, "form": "phlow-toolset-profile",
            "toolsets": {"gunsmith": {"servers": ["gunsmith"], "skills_snapshot": export_dir.join("snapshot.json").display().to_string()}},
            "skills_count": names.len(),
        }),
        "azoth" => json!({
            "surface": surface, "form": "azoth-sfw-only-config",
            "mcp_servers": {"gunsmith": mcp},
            "registries": ["gunsmith"],
            "content_label": CONTENT_LABEL,
            "skills": names,
            "skills_count": names.len(),
            "note": "SFW registry only (standing no-adult-content boundary); the peer twin is not configured for this surface",
        }),
        _ => json!({
            "surface": "local-models", "form": "model-consumable-files",
            "index": export_dir.join("index.json").display().to_string(),
            "snapshot": export_dir.join("snapshot.json").display().to_string(),
            "llms_state": export_dir.join("llms-state.txt").display().to_string(),
            "mcp_endpoint": mcp,
            "skills_count": names.len(),
        }),
    };
    Ok(bundle)
}

/// Emit every entitled surface's bundle into
/// `<export_dir>/bundles/` and return the inventory.
pub fn export_bundles(store: &Value, export_dir: &Path) -> SkillResult<Value> {
    let bundles_dir = export_dir.join("bundles");
    std::fs::create_dir_all(&bundles_dir).map_err(|e| io_err("create bundles dir", e))?;
    let mut inventory: Vec<Value> = Vec::new();
    for surface in SURFACES {
        let bundle = build_bundle(store, surface, export_dir)?;
        let path = bundles_dir.join(format!("{surface}.json"));
        std::fs::write(
            &path,
            format!(
                "{}\n",
                serde_json::to_string_pretty(&bundle).unwrap_or_default()
            ),
        )
        .map_err(|e| io_err("write bundle", e))?;
        inventory.push(json!({
            "surface": surface,
            "file": path.display().to_string(),
            "skills_count": bundle["skills_count"],
        }));
    }
    Ok(json!({"bundles": inventory}))
}

/// `plugin-scaffold --target <surface>` (DESIGN §8): emit
/// a working skeleton per target format, in the shapes read
/// firsthand from the live primo surfaces at design time
/// (named in each format string of the plugin card).
pub fn scaffold_plugin(target: &str, name: &str, out_dir: &Path) -> SkillResult<Value> {
    if !PLUGIN_TARGETS.contains(&target) {
        return Err(SkillError::new(
            "GUN-SKILL-PLUGIN",
            format!("unknown plugin target {target}"),
        ));
    }
    std::fs::create_dir_all(out_dir).map_err(|e| io_err("create plugin dir", e))?;
    let write = |rel: &str, text: &str| -> SkillResult<()> {
        let path = out_dir.join(rel);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| io_err("create plugin subdir", e))?;
        }
        std::fs::write(&path, text).map_err(|e| io_err("write plugin file", e))
    };
    match target {
        "claude-code" => {
            let manifest = json!({
                "name": name, "version": "0.1.0",
                "description": format!("{name} — scaffolded by gunsmith plugin-scaffold"),
                "author": {"name": "the Owner"},
            });
            write(
                ".claude-plugin/plugin.json",
                &format!(
                    "{}\n",
                    serde_json::to_string_pretty(&manifest).unwrap_or_default()
                ),
            )?;
            write("commands/.gitkeep", "")?;
            write("agents/.gitkeep", "")?;
            write("skills/.gitkeep", "")?;
        }
        "codex" => {
            let manifest = json!({
                "name": name, "version": "0.1.0",
                "description": format!("{name} — scaffolded by gunsmith plugin-scaffold"),
                "author": {"name": "the Owner"},
                "license": "Apache-2.0",
                "keywords": [],
                "skills": "./skills/",
                "interface": {
                    "displayName": name,
                    "shortDescription": format!("{name} plugin"),
                    "longDescription": format!("{name} — scaffolded skeleton; replace with the plugin's real description."),
                    "developerName": "the Owner",
                    "category": "Productivity",
                    "capabilities": ["Read"],
                },
            });
            write(
                ".codex-plugin/plugin.json",
                &format!(
                    "{}\n",
                    serde_json::to_string_pretty(&manifest).unwrap_or_default()
                ),
            )?;
            write("skills/.gitkeep", "")?;
        }
        "opencode" => {
            write(
                &format!("{name}.ts"),
                &format!(
                    "import {{ tool }} from '@opencode-ai/plugin'\n\nexport default tool({{\n    description: '{name} — scaffolded by gunsmith plugin-scaffold',\n    args: {{}},\n    async execute(args, context) {{\n        return JSON.stringify({{ plugin: '{name}', status: 'scaffold' }})\n    }},\n}})\n"
                ),
            )?;
        }
        _ => {
            write(
                &format!("{name}.py"),
                &format!(
                    "\"\"\"{name} — scaffolded by gunsmith plugin-scaffold, in the shape of phlow's plugins/example_tool.py of record.\n\nReplace TOOL_SPEC and run() with the plugin's real tool.\n\"\"\"\n\nTOOL_SPEC = {{\n    \"name\": \"{name}\",\n    \"description\": \"{name} — scaffolded skeleton; replace with the plugin's real description.\",\n    \"parameters\": {{\"type\": \"object\", \"properties\": {{}}, \"required\": []}},\n}}\n\n\ndef run() -> str:\n    \"\"\"The plugin's logic goes here. Must return a string.\"\"\"\n    return \"{name}: scaffold\"\n"
                ),
            )?;
        }
    }
    let skill_md = format!(
        "---\nname: {name}\ndescription: Plugin {name} scaffolded by gunsmith plugin-scaffold for target {target}.\nmetadata:\n  content_label: {CONTENT_LABEL}\n---\n\n# {name}\n\nScaffolded plugin skeleton for target `{target}`. Replace the skeleton body with the plugin's real behaviour.\n"
    );
    write("SKILL.md", &skill_md)?;
    Ok(json!({
        "plugin": name,
        "target": target,
        "dir": out_dir.display().to_string(),
        "entrypoint": plugin_entrypoint(target, name),
        "format": plugin_format(target),
    }))
}

/// Register a scaffolded plugin directory as a `plugin`
/// record (DESIGN §8): same eval/validate/card legs as a
/// skill, with its targets carried on the record.
pub fn register_plugin(
    store: &mut Value,
    name: &str,
    dir: &Path,
    targets: &[String],
    date: &str,
) -> SkillResult<Value> {
    for t in targets {
        if !PLUGIN_TARGETS.contains(&t.as_str()) {
            return Err(SkillError::new(
                "GUN-SKILL-PLUGIN",
                format!("unknown plugin target {t}"),
            ));
        }
    }
    if find_record(store, name).is_none() {
        let mut record = blank_record(name, "plugin", "plugin-scaffold", date);
        record["targets"] = json!(targets);
        records_mut(store).push(record);
    }
    let record = find_record_mut(store, name).expect("record exists");
    record["sources"]["local"] = json!({
        "present": true,
        "path": dir.display().to_string(),
    });
    record["provenance"]["last_reconciled"] = json!(date);
    let report = eval_record(store, name, date)?;
    Ok(json!({"plugin": name, "targets": targets, "eval": report}))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn fixture_dir(test: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("skillstore-{}-{test}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write_skill(dir: &Path, name: &str, label: Option<&str>, eval_cases: Option<usize>) {
        let skill_dir = dir.join(name);
        std::fs::create_dir_all(&skill_dir).unwrap();
        let label_line = label
            .map(|l| format!("metadata:\n  content_label: {l}\n"))
            .unwrap_or_default();
        std::fs::write(
            skill_dir.join("SKILL.md"),
            format!(
                "---\nname: {name}\ndescription: Fixture skill {name}.\n{label_line}---\nBody.\n"
            ),
        )
        .unwrap();
        if let Some(count) = eval_cases {
            std::fs::create_dir_all(skill_dir.join("evals")).unwrap();
            let cases: Vec<Value> = (1..=count)
                .map(|i| {
                    let mut case = json!({
                        "id": i,
                        "prompt": format!("prompt {i}"),
                        "expected_output": format!("expected {i}"),
                    });
                    if i == count {
                        case["expected_skill"] = Value::Null;
                    } else {
                        case["expected_skill"] = json!(name);
                    }
                    case
                })
                .collect();
            let doc = json!({"skill_name": name, "evals": cases});
            std::fs::write(
                skill_dir.join("evals").join("evals.json"),
                serde_json::to_string(&doc).unwrap(),
            )
            .unwrap();
        }
    }

    fn store_with(dir: &Path, names: &[(&str, Option<&str>, Option<usize>)]) -> Value {
        for (name, label, cases) in names {
            write_skill(dir, name, *label, *cases);
        }
        let mut store = load_store(dir).unwrap();
        for (name, _, _) in names {
            let tree = enumerate_tree_root(dir)
                .into_iter()
                .find(|t| t.name == *name)
                .unwrap();
            ingest_tree(
                &mut store,
                "primo-home",
                &tree,
                "2026-12-18",
                &crate::skillscan::Gate::off(),
                &crate::skillcompat::Gate::off(),
            )
            .unwrap();
        }
        store
    }

    #[test]
    fn cross_label_ingest_refused_named() {
        let dir = fixture_dir("lane");
        write_skill(&dir, "nsfw-fixture", Some("nsfw"), None);
        let mut store = load_store(&dir).unwrap();
        let tree = enumerate_tree_root(&dir).into_iter().next().unwrap();
        let err = ingest_tree(
            &mut store,
            "hatch",
            &tree,
            "2026-12-18",
            &crate::skillscan::Gate::off(),
            &crate::skillcompat::Gate::off(),
        )
        .unwrap_err();
        assert_eq!(err.code, "GUN-SKILL-LANE");
        assert!(err.message.contains("nsfw-fixture"), "{}", err.message);
        assert!(find_record(&store, "nsfw-fixture").is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn double_ingest_is_idempotent_beyond_check_fields() {
        let dir = fixture_dir("idem");
        let mut store = store_with(&dir, &[("idem-skill", Some("sfw"), Some(5))]);
        let before = find_record(&store, "idem-skill").unwrap().clone();
        let tree = enumerate_tree_root(&dir).into_iter().next().unwrap();
        ingest_tree(
            &mut store,
            "primo-home",
            &tree,
            "2026-12-19",
            &crate::skillscan::Gate::off(),
            &crate::skillcompat::Gate::off(),
        )
        .unwrap();
        let mut after = find_record(&store, "idem-skill").unwrap().clone();
        after["eval"]["last_checked"] = json!("2026-12-18");
        after["provenance"]["last_reconciled"] = json!("2026-12-18");
        assert_eq!(before, after);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn measured_marking_below_bar_refused_named() {
        let dir = fixture_dir("bench-refuse");
        let mut store = store_with(&dir, &[("bench-skill", Some("sfw"), Some(5))]);
        let report = json!({
            "cases": 5, "negatives": 1, "paired_cases": 5,
            "arms": {"with_skill": {"pass": 5, "total": 5},
                     "without_skill": {"pass": 3, "total": 5}},
            "claimed_state": "measured",
        });
        let err = record_benchmark(&mut store, "bench-skill", &report, "2026-12-18").unwrap_err();
        assert_eq!(err.code, "GUN-SKILL-BENCH");
        assert!(err.message.contains("measured"), "{}", err.message);
        let record = find_record(&store, "bench-skill").unwrap();
        assert_eq!(record["benchmark"]["state"], json!("none"));
        assert_eq!(record["benchmark"]["runs"].as_array().unwrap().len(), 0);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn below_bar_run_records_provisional() {
        let dir = fixture_dir("bench-prov");
        let mut store = store_with(&dir, &[("bench-skill", Some("sfw"), Some(5))]);
        let report = json!({
            "cases": 5, "negatives": 1, "paired_cases": 5,
            "arms": {"with_skill": {"pass": 5, "total": 5},
                     "without_skill": {"pass": 3, "total": 5}},
        });
        let out = record_benchmark(&mut store, "bench-skill", &report, "2026-12-18").unwrap();
        assert_eq!(out["state"], json!("provisional"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn full_sufficiency_run_records_measured() {
        let dir = fixture_dir("bench-meas");
        let mut store = store_with(&dir, &[("bench-skill", Some("sfw"), Some(10))]);
        let report = json!({
            "cases": 10, "negatives": 1, "paired_cases": 10,
            "arms": {"with_skill": {"pass": 10, "total": 10},
                     "without_skill": {"pass": 4, "total": 10}},
            "claimed_state": "measured",
        });
        let out = record_benchmark(&mut store, "bench-skill", &report, "2026-12-18").unwrap();
        assert_eq!(out["state"], json!("measured"));
        assert!(out["run"]["wilson_half_width"].as_f64().unwrap() <= WILSON_HALF_WIDTH_MAX);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn tier3_shape_records_provisional_with_true_counts() {
        // The defective-ingest scenario of record
        // (RECORD-RESUMPTION-20261218 §6): the Tier-3 proof
        // report spells the pass count `passed` and carries
        // wilson_half_width as a per-arm object. Ingesting
        // it must record the TRUE counts (10/12) and stamp
        // provisional (true Wilson 0.2005 > 0.20) — never a
        // zeroed `measured`.
        let dir = fixture_dir("bench-tier3");
        let mut store = store_with(&dir, &[("bench-skill", Some("sfw"), Some(5))]);
        let report = json!({
            "cases": 12, "negatives": 1, "paired_cases": 12,
            "arms": {"with_skill": {"passed": 10, "total": 12},
                     "without_skill": {"passed": 7, "total": 12}},
            "wilson_half_width": {"with_skill": 0.2005, "without_skill": 0.2436},
            "verdict": {"state": "provisional"},
        });
        let out = record_benchmark(&mut store, "bench-skill", &report, "2026-12-18").unwrap();
        assert_eq!(out["state"], json!("provisional"));
        assert_eq!(out["run"]["with_skill"]["pass"], json!(10));
        assert_eq!(out["run"]["with_skill"]["total"], json!(12));
        assert_eq!(out["run"]["without_skill"]["pass"], json!(7));
        let hw = out["run"]["wilson_half_width"].as_f64().unwrap();
        assert!((hw - 0.2005).abs() < 0.001, "{hw}");
        let record = find_record(&store, "bench-skill").unwrap();
        assert_eq!(record["benchmark"]["state"], json!("provisional"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn unparseable_arm_count_refused_never_zeroed() {
        let dir = fixture_dir("bench-badcount");
        let mut store = store_with(&dir, &[("bench-skill", Some("sfw"), Some(5))]);
        let report = json!({
            "cases": 12, "negatives": 1, "paired_cases": 12,
            "arms": {"with_skill": {"total": 12},
                     "without_skill": {"passed": 7, "total": 12}},
        });
        let err = record_benchmark(&mut store, "bench-skill", &report, "2026-12-18").unwrap_err();
        assert_eq!(err.code, "GUN-SKILL-BENCH");
        assert!(err.message.contains("never defaulted"), "{}", err.message);
        let record = find_record(&store, "bench-skill").unwrap();
        assert_eq!(record["benchmark"]["state"], json!("none"));
        assert_eq!(record["benchmark"]["runs"].as_array().unwrap().len(), 0);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn stated_wilson_disagreement_refused() {
        let dir = fixture_dir("bench-badwilson");
        let mut store = store_with(&dir, &[("bench-skill", Some("sfw"), Some(5))]);
        let report = json!({
            "cases": 12, "negatives": 1, "paired_cases": 12,
            "arms": {"with_skill": {"passed": 10, "total": 12},
                     "without_skill": {"passed": 7, "total": 12}},
            "wilson_half_width": {"with_skill": 0.05, "without_skill": 0.2436},
        });
        let err = record_benchmark(&mut store, "bench-skill", &report, "2026-12-18").unwrap_err();
        assert_eq!(err.code, "GUN-SKILL-BENCH");
        assert!(err.message.contains("disagrees"), "{}", err.message);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn wilson_bounds() {
        assert_eq!(wilson_half_width(0, 0), 1.0);
        assert!(wilson_half_width(10, 10) < 0.20);
        assert!(wilson_half_width(5, 10) > 0.20);
    }

    #[test]
    fn transitions_enforce_prerequisites() {
        let dir = fixture_dir("trans");
        let mut store = store_with(&dir, &[("trans-skill", Some("sfw"), Some(5))]);
        let err = transition(
            &mut store,
            "trans-skill",
            "validated",
            "test",
            "x",
            "2026-12-18",
        )
        .unwrap_err();
        assert_eq!(err.code, "GUN-SKILL-TRANSITION");
        let err = transition(
            &mut store,
            "trans-skill",
            "published",
            "test",
            "x",
            "2026-12-18",
        )
        .unwrap_err();
        assert!(err.message.contains("export act"), "{}", err.message);
        let err = transition(
            &mut store,
            "trans-skill",
            "revoked",
            "test",
            "",
            "2026-12-18",
        )
        .unwrap_err();
        assert!(err.message.contains("reason"), "{}", err.message);
        let out = transition(
            &mut store,
            "trans-skill",
            "revoked",
            "test",
            "fixture end",
            "2026-12-18",
        )
        .unwrap();
        assert_eq!(out["to"], json!("revoked"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn validate_then_eval_drives_the_chain() {
        let dir = fixture_dir("chain");
        let mut store = store_with(&dir, &[("chain-skill", Some("sfw"), Some(5))]);
        let out = validate_record(&mut store, "chain-skill", None, "2026-12-18").unwrap();
        assert_eq!(out["format"], json!("pass"), "{out}");
        assert_eq!(out["card"], json!("pass"), "{out}");
        let record = find_record(&store, "chain-skill").unwrap();
        assert_eq!(record["lifecycle"]["state"], json!("validated"));
        transition(
            &mut store,
            "chain-skill",
            "eval-recorded",
            "skill-eval",
            "minimum met",
            "2026-12-18",
        )
        .unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn card_sentinel_pair_behaves() {
        let pass = json!({
            "uri": "skill://fixture/SKILL.md",
            "frontmatter": {"name": "fixture", "description": "A fixture."},
            "files": [{"uri": "skill://fixture/SKILL.md",
                       "digest": format!("sha256:{}", "a".repeat(64)), "size": 3}],
            "estate": {
                "content_label": "sfw",
                "skill_md_sha256": "a".repeat(64),
                "audit": {"verdict": "unaudited", "date": "2026-12-18"},
                "served_from": "test",
                "category_state": "pre-spine",
                "governance": {
                    "owner": "fixture programme", "license": "Apache-2.0",
                    "use_case": "fixtures", "geography": "local-fleet",
                    "risks": [{"risk": "r", "mitigation": "m"}],
                    "output": {"type": "report", "format": "markdown"},
                },
                "eval": {"dataset": "present", "benchmark": "none"},
                "signature": {"oms": "absent"},
                "environment": {"flake": "absent", "lock": "absent", "verification": "unverified"},
            },
        });
        assert!(
            validate_card(&pass).is_empty(),
            "{:?}",
            validate_card(&pass)
        );
        let mut fail = pass.clone();
        fail["estate"]["governance"]
            .as_object_mut()
            .unwrap()
            .remove("license");
        let problems = validate_card(&fail);
        assert!(
            problems
                .iter()
                .any(|p| p.contains("estate.governance.license")),
            "{problems:?}"
        );
    }

    #[test]
    fn anchor_discipline() {
        let config = json!({
            "pilot": {"root_fingerprint": "aa".repeat(32)},
            "registered_root_fingerprints": [],
        });
        assert_eq!(anchor_for(&"aa".repeat(32), &config).unwrap(), "pilot");
        let err = anchor_for(&"bb".repeat(32), &config).unwrap_err();
        assert_eq!(err.code, "GUN-SKILL-SIGN-ANCHOR");
        let mut registered = config.clone();
        registered["registered_root_fingerprints"] = json!(["bb".repeat(32)]);
        assert_eq!(
            anchor_for(&"bb".repeat(32), &registered).unwrap(),
            "estate-root"
        );
    }

    #[test]
    fn azoth_bundle_refuses_a_foreign_label_record() {
        let dir = fixture_dir("bundle");
        let mut store = store_with(&dir, &[("ok-skill", Some("sfw"), None)]);
        let bundle = build_bundle(&store, "azoth", &dir).unwrap();
        assert_eq!(bundle["skills_count"], json!(1));
        records_mut(&mut store).push(json!({"name": "foreign", "content_label": "nsfw",
            "lifecycle": {"state": "recorded"}}));
        let err = build_bundle(&store, "azoth", &dir).unwrap_err();
        assert_eq!(err.code, "GUN-SKILL-LANE");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn export_then_registry_verify_is_zero_drift() {
        let dir = fixture_dir("export");
        let mut store = store_with(
            &dir,
            &[
                ("exp-one", Some("sfw"), Some(5)),
                ("exp-two", Some("sfw"), None),
            ],
        );
        let export_dir = dir.join("export");
        let out = export_store(&mut store, &export_dir, "2026-12-18").unwrap();
        assert_eq!(out["exported"], json!(2));
        let verdict = registry_verify(&store, &export_dir);
        assert_eq!(verdict["verdict"], json!("pass"), "{verdict}");
        std::fs::remove_file(export_dir.join("cards").join("exp-one.json")).unwrap();
        let verdict = registry_verify(&store, &export_dir);
        assert_eq!(verdict["verdict"], json!("drift"));
        assert!(
            verdict["drift"]
                .as_array()
                .unwrap()
                .iter()
                .any(|d| d["code"] == json!("GUN-REGV-ENTRY-DRIFT")),
            "{verdict}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn scaffold_and_plugin_card() {
        let dir = fixture_dir("plugin");
        let mut store = load_store(&dir).unwrap();
        for target in PLUGIN_TARGETS {
            let out_dir = dir.join(format!("plug-{target}"));
            let out = scaffold_plugin(target, "plug", &out_dir).unwrap();
            let entry = out_dir.join(out["entrypoint"].as_str().unwrap());
            assert!(entry.is_file(), "{target}: {}", entry.display());
        }
        let plug_dir = dir.join("plug-claude-code");
        register_plugin(
            &mut store,
            "plug",
            &plug_dir,
            &["claude-code".to_string()],
            "2026-12-18",
        )
        .unwrap();
        let record = find_record(&store, "plug").unwrap().clone();
        assert_eq!(record["class"], json!("plugin"));
        assert_eq!(record["eval"]["dataset"], json!("absent"));
        let card = build_plugin_card(&record, &plug_dir);
        let problems = validate_card(&card);
        assert!(problems.is_empty(), "{problems:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn reconcile_names_drift_classes() {
        let dir = fixture_dir("reconcile");
        let hatch = dir.join("hatch");
        let primo = dir.join("primo");
        write_skill(&hatch, "shared-skill", Some("sfw"), None);
        write_skill(&primo, "shared-skill", Some("nsfw-pure"), None);
        write_skill(&primo, "primo-only", Some("sfw"), None);
        let snapshot = dir.join("skills-snapshot.json");
        std::fs::write(
            &snapshot,
            serde_json::to_string(&json!({"entries": [
                {"name": "repo-skill", "home": "repo:Diver",
                 "content_sha256": "ab", "provenance": {"content_label": "sfw"}},
            ]}))
            .unwrap(),
        )
        .unwrap();
        let mut store = load_store(&dir).unwrap();
        ingest_root(
            &mut store,
            "hatch",
            &hatch,
            "2026-12-18",
            &crate::skillscan::Gate::off(),
            &crate::skillcompat::Gate::off(),
        )
        .unwrap();
        let report = reconcile(&store, &hatch, &primo, &snapshot);
        assert_eq!(report["source_counts"]["primo-home"], json!(2));
        assert!(
            report["in_source_not_in_store"]
                .as_array()
                .unwrap()
                .iter()
                .any(|e| e["skill"] == json!("primo-only")),
            "{report}"
        );
        assert!(
            report["label_disagreements"]
                .as_array()
                .unwrap()
                .iter()
                .any(|e| e["skill"] == json!("shared-skill")),
            "{report}"
        );
        assert_eq!(report["registry_repo_tree"].as_array().unwrap().len(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
