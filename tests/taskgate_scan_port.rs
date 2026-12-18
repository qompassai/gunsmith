//! Regression battery for the sibling-scan port
//! (modapp-gunsmith-scan-port-20261217): the bespoke
//! twin-cure of record (bespoke-twin-cure-20261217,
//! sub-defect 3) carried into gunsmith's taskgate, per
//! RECORD-DET-SIBLING-SCAN. Each test encodes the CURED
//! semantics and fails on the pre-port code, except the
//! legacy-shape control, which passes on both trees by
//! design (the strict scan is the pre-cure behaviour,
//! kept for contracts that carry no baseline):
//!
//! - a sibling standing beside an output root BEFORE
//!   the contract was filed is in the contract's parent
//!   baseline and is never charged to the run;
//! - a sibling appearing AFTER filing, claimed by no
//!   card in either registry, blocks, named — the
//!   gate's designed case, kept deliberately;
//! - the baseline is captured at FIRST filing and
//!   preserved across supersessions;
//! - a legacy stored contract (no baseline) keeps the
//!   stricter pre-cure scan;
//! - an output may declare `registry: "bespoke" |
//!   "gunsmith"`; a peer-assigned output joins from the
//!   peer store when the caller supplies it and blocks
//!   with the assignment named when it does not; a
//!   peer-registered root counts as claimed in the
//!   emitted-child scan.
//!
//! Fixtures follow the twin_cure / registry_cure shape
//! (temp-dir roots, sealed records, the ops surface).

use std::fs;
use std::path::{Path, PathBuf};

use gunsmith::Config;
use gunsmith::ops;
use serde_json::{Value, json};

fn fixture(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("gunsmith-scan-port-{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("fixture root");
    dir
}

fn write(path: &Path, text: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("fixture dirs");
    }
    fs::write(path, text).expect("fixture write");
}

fn cfg_at(dir: &Path, state: &str) -> Config {
    Config {
        opt_root: dir.join("opt"),
        manifest_path: dir.join("MANIFEST.md"),
        mirror_roots: Vec::new(),
        skills_roots: Vec::new(),
        catalogue_root: dir.join("wannier"),
        data_dir: dir.join(state),
        home: dir.to_path_buf(),
    }
}

fn cfg_for(dir: &Path) -> Config {
    cfg_at(dir, "state")
}

fn sid(rest: &str) -> String {
    format!("{}:{rest}", gunsmith::adapt::LABEL_SCOPE)
}

/// Register one artefact with the flat producer
/// arguments; returns the card view.
fn register(cfg: &Config, id: &str, class: &str, root: &Path) -> Value {
    ops::artifact_register(
        cfg,
        &json!({
            "id": id,
            "class": class,
            "version": "0.1.0",
            "root": root.display().to_string(),
            "owner": "lane:scan-port-test",
            "origin": "fixture",
            "producer_identity": "test",
            "producer_revision": "1",
            "content_label": gunsmith::adapt::LABEL_SCOPE,
        }),
    )
    .expect("register")
}

/// A sealed record binding `id` at `manifest_digest`.
fn sealed_record(dir: &Path, name: &str, id: &str, manifest_digest: &str) -> PathBuf {
    let body = format!("# Gate record\n\nArtefact: {id}\nManifest: {manifest_digest}\n");
    let path = dir.join("records").join(name);
    write(&path, &gunsmith::seal::seal_text(&body));
    path
}

/// Submit a passing receipt for one gate of one card.
fn submit_gate(cfg: &Config, id: &str, card: &Value, gate: &str, record: &Path) -> Value {
    ops::artifact_gate_status(
        cfg,
        &json!({
            "id": id,
            "submit": {
                "gate": gate,
                "gate_revision": "1",
                "result": "pass",
                "manifest_digest": card["manifest_digest"],
                "toolchain_digest": card["toolchain_digest"],
                "record_path": record.display().to_string(),
            },
        }),
    )
    .expect("gate status")
}

fn contract_json(
    task_id: &str,
    output_id: &str,
    output_root: &Path,
    extra_output: Option<Value>,
) -> Value {
    let mut outputs = vec![json!({
        "id": output_id,
        "class": "task_run",
        "root": output_root.display().to_string(),
    })];
    if let Some(extra) = extra_output {
        outputs.push(extra);
    }
    json!({
        "spec": "task-contract/1",
        "task_id": task_id,
        "producer": {"identity": "test", "revision": "1"},
        "inputs": [],
        "outputs": outputs,
        "gate_ids": ["record_seal_check", "task_run_check"],
        "resource_bounds": {"max_output_files": 100_000, "max_output_bytes": 100_000_000},
        "review_holds": [],
    })
}

fn check_contract(cfg: &Config, contract: &Value) -> Value {
    ops::task_contract_check(cfg, &json!({"contract": contract})).expect("contract check")
}

fn run(cfg: &Config, task_id: &str) -> Value {
    ops::task_run_check(cfg, &json!({"task_id": task_id})).expect("run check")
}

/// Register an output and earn both task_run gates with
/// an evidence record held OUTSIDE the output root (the
/// ordinary full-digest binding).
fn receipted(cfg: &Config, dir: &Path, tag: &str, id: &str, root: &Path) -> Value {
    let card = register(cfg, id, "task_run", root);
    for (i, gate) in ["record_seal_check", "task_run_check"].iter().enumerate() {
        let record = sealed_record(
            dir,
            &format!("{tag}-{i}.md"),
            id,
            card["manifest_digest"].as_str().expect("digest"),
        );
        submit_gate(cfg, id, &card, gate, &record);
    }
    card
}

// ----------------------------------------------------------------
// The shared-root sibling scan: the baseline

#[test]
fn pre_existing_sibling_beside_an_output_is_not_charged() {
    let dir = fixture("sibling");
    let cfg = cfg_for(&dir);
    // The shared parent, with another lane's directory
    // already standing in it BEFORE this run's contract
    // is filed — lane F's ground, replayed small.
    let parent = dir.join("lane-records");
    let out_root = parent.join("this-lane");
    fs::create_dir_all(&out_root).expect("output root");
    write(&parent.join("other-lane").join("RECORD.md"), "theirs\n");
    let task_id = sid("task:sibling");
    let output_id = sid("run:sibling");
    let declared = contract_json(&task_id, &output_id, &out_root, None);
    assert_eq!(check_contract(&cfg, &declared)["verdict"], json!("pass"));
    write(&out_root.join("result.txt"), "the work\n");
    receipted(&cfg, &dir, "sibling", &output_id, &out_root);
    let accepted = run(&cfg, &task_id);
    assert_eq!(accepted["verdict"], json!("accepted"), "{accepted}");
    // The guard itself survives the cure: a sibling that
    // appears AFTER filing, claimed by no card, blocks.
    let stray = parent.join("stray-child");
    write(&stray.join("b.txt"), "beta\n");
    let blocked = run(&cfg, &task_id);
    assert_eq!(blocked["verdict"], json!("blocked"), "{blocked}");
    assert!(
        blocked["blocked_reasons"][0]
            .as_str()
            .expect("reason")
            .contains("stray-child"),
        "{blocked}"
    );
    let _ = fs::remove_dir_all(&stray);
    let accepted = run(&cfg, &task_id);
    assert_eq!(accepted["verdict"], json!("accepted"), "{accepted}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn baseline_is_captured_at_first_filing_and_preserved_across_supersession() {
    let dir = fixture("supersede");
    let cfg = cfg_for(&dir);
    let parent = dir.join("lane-records");
    let out_root = parent.join("this-lane");
    fs::create_dir_all(&out_root).expect("output root");
    // Standing before the FIRST filing: baselined.
    write(&parent.join("other-lane").join("RECORD.md"), "theirs\n");
    let task_id = sid("task:supersede");
    let output_id = sid("run:supersede");
    let declared = contract_json(&task_id, &output_id, &out_root, None);
    assert_eq!(check_contract(&cfg, &declared)["verdict"], json!("pass"));
    // Appears after the first filing, before the
    // superseding re-filing: NOT in the first baseline.
    write(
        &parent.join("mid-lane").join("RECORD.md"),
        "arrived mid-run\n",
    );
    // The superseding re-filing must preserve the first
    // baseline, not recapture: mid-lane still charges,
    // other-lane still does not.
    assert_eq!(check_contract(&cfg, &declared)["verdict"], json!("pass"));
    write(&out_root.join("result.txt"), "the work\n");
    receipted(&cfg, &dir, "supersede", &output_id, &out_root);
    let blocked = run(&cfg, &task_id);
    assert_eq!(blocked["verdict"], json!("blocked"), "{blocked}");
    let reasons = blocked["blocked_reasons"]
        .as_array()
        .expect("reasons")
        .iter()
        .filter_map(|r| r.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(reasons.contains("mid-lane"), "{blocked}");
    assert!(!reasons.contains("other-lane"), "{blocked}");
    let _ = fs::remove_dir_all(parent.join("mid-lane"));
    let accepted = run(&cfg, &task_id);
    assert_eq!(accepted["verdict"], json!("accepted"), "{accepted}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn legacy_contract_without_baseline_keeps_the_strict_scan() {
    // CONTROL: this shape passes on the pre-port code
    // too — the strict scan is the pre-cure behaviour,
    // kept for stored contracts that carry no baseline.
    let dir = fixture("legacy");
    let cfg = cfg_for(&dir);
    let parent = dir.join("lane-records");
    let out_root = parent.join("this-lane");
    fs::create_dir_all(&out_root).expect("output root");
    write(&parent.join("other-lane").join("RECORD.md"), "theirs\n");
    let task_id = sid("task:legacy");
    let output_id = sid("run:legacy");
    let declared = contract_json(&task_id, &output_id, &out_root, None);
    assert_eq!(check_contract(&cfg, &declared)["verdict"], json!("pass"));
    // Strip the baseline the cured filing captured,
    // leaving a legacy-shaped stored contract.
    let store_path = cfg.data_dir.join("artifact-registry.json");
    let mut store: Value =
        serde_json::from_str(&fs::read_to_string(&store_path).expect("store read"))
            .expect("store json");
    let contracts = store["contracts"].as_array_mut().expect("contracts");
    let mut stripped = false;
    for contract in contracts.iter_mut() {
        if contract["task_id"] == json!(task_id) {
            contract
                .as_object_mut()
                .expect("contract object")
                .remove("parent_baseline");
            stripped = true;
        }
    }
    assert!(stripped, "the cured filing must carry a baseline to strip");
    fs::write(
        &store_path,
        serde_json::to_string(&store).expect("store write"),
    )
    .expect("store write");
    write(&out_root.join("result.txt"), "the work\n");
    receipted(&cfg, &dir, "legacy", &output_id, &out_root);
    // The strict shape: the pre-existing sibling charges,
    // exactly as it did before the cure.
    let blocked = run(&cfg, &task_id);
    assert_eq!(blocked["verdict"], json!("blocked"), "{blocked}");
    assert!(
        blocked["blocked_reasons"]
            .as_array()
            .expect("reasons")
            .iter()
            .any(|r| r.as_str().expect("reason").contains("other-lane")),
        "{blocked}"
    );
    let _ = fs::remove_dir_all(&dir);
}

// ----------------------------------------------------------------
// The peer leg: dual-registry join + peer-claimed roots

#[test]
fn dual_registry_run_joins_the_peer_store() {
    let dir = fixture("dual");
    let home = cfg_at(&dir, "home-state");
    let peer = cfg_at(&dir, "peer-state");
    let home_root = dir.join("home-parent").join("home-out");
    write(&home_root.join("a.txt"), "alpha\n");
    let peer_root = dir.join("peer-parent").join("peer-out");
    write(&peer_root.join("b.txt"), "beta\n");
    let task_id = sid("task:dual");
    let home_id = sid("run:dual-home");
    let peer_id = sid("run:dual-peer");
    // An unknown registry name is refused at filing.
    let bad = contract_json(
        &task_id,
        &home_id,
        &home_root,
        Some(json!({
            "id": peer_id, "class": "task_run",
            "root": peer_root.display().to_string(),
            "registry": "nowhere",
        })),
    );
    let refused = check_contract(&home, &bad);
    assert_eq!(refused["verdict"], json!("fail"), "{refused}");
    assert_eq!(refused["stored"], json!(false), "{refused}");
    // The split contract: one output at home, one
    // assigned to the peer twin's registry.
    let declared = contract_json(
        &task_id,
        &home_id,
        &home_root,
        Some(json!({
            "id": peer_id, "class": "task_run",
            "root": peer_root.display().to_string(),
            "registry": "bespoke",
        })),
    );
    assert_eq!(check_contract(&home, &declared)["verdict"], json!("pass"));
    receipted(&home, &dir, "dual-home", &home_id, &home_root);
    receipted(&peer, &dir, "dual-peer", &peer_id, &peer_root);
    // A root registered in the PEER store, standing
    // beside the home output, created after filing:
    // claimed by the peer registry, not this run's
    // emission.
    let claimed_root = dir.join("home-parent").join("peer-claimed");
    write(&claimed_root.join("c.txt"), "gamma\n");
    register(&peer, &sid("run:peer-claimed"), "task_run", &claimed_root);
    // Without the peer store the join cannot see the
    // peer output, and the reason names the assignment.
    let blind = run(&home, &task_id);
    assert_eq!(blind["verdict"], json!("blocked"), "{blind}");
    assert!(
        blind["blocked_reasons"]
            .as_array()
            .expect("reasons")
            .iter()
            .any(|r| r.as_str().expect("reason").contains("bespoke")),
        "{blind}"
    );
    // With the peer store supplied, the run joins whole
    // and the peer-claimed sibling is not charged.
    let joined = ops::task_run_check(
        &home,
        &json!({
            "task_id": task_id,
            "peer_store_dir": peer.data_dir.display().to_string(),
        }),
    )
    .expect("joined run check");
    assert_eq!(joined["verdict"], json!("accepted"), "{joined}");
    let _ = fs::remove_dir_all(&dir);
}
