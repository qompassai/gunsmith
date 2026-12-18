//! Regression battery for the registry cures of
//! 2026-12-17 (RECORD-CURE-GUNSMITH): register() blanking
//! the card body's producer, and gate_status() refusing the
//! envelope-wrapped receipt with a misleading error. Each
//! defect's reproducing shape is carried as a test, with
//! the routes that already worked (flat producer args, the
//! bare receipt) held as controls.

use std::fs;
use std::path::{Path, PathBuf};

use gunsmith::Config;
use gunsmith::ops;
use serde_json::{Value, json};

fn fixture(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("gunsmith-cure-{tag}-{}", std::process::id()));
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

fn cfg_for(dir: &Path) -> Config {
    Config {
        opt_root: dir.join("opt"),
        manifest_path: dir.join("MANIFEST.md"),
        mirror_roots: Vec::new(),
        skills_roots: Vec::new(),
        catalogue_root: dir.join("wannier"),
        data_dir: dir.join("state"),
        home: dir.to_path_buf(),
    }
}

fn sid(rest: &str) -> String {
    format!("{}:{rest}", gunsmith::adapt::LABEL_SCOPE)
}

/// A sealed record binding `id` at `manifest_digest`.
fn sealed_record(dir: &Path, name: &str, id: &str, manifest_digest: &str) -> PathBuf {
    let body = format!("# Gate record\n\n## run\n\nArtefact: {id}\nManifest: {manifest_digest}\n");
    let path = dir.join(name);
    write(&path, &gunsmith::seal::seal_text(&body));
    path
}

fn register_with(cfg: &Config, id: &str, class: &str, root: &Path, extra: Value) -> Value {
    let mut args = json!({
        "id": id,
        "class": class,
        "version": "0.1.0",
        "root": root.display().to_string(),
        "owner": "lane:cure-test",
        "origin": "fixture",
        "content_label": gunsmith::adapt::LABEL_SCOPE,
    });
    args.as_object_mut()
        .expect("args object")
        .extend(extra.as_object().expect("extra object").clone());
    ops::artifact_register(cfg, &args).expect("register")
}

fn submit(cfg: &Config, id: &str, submit: Value) -> Result<Value, gunsmith::ops::Failure> {
    ops::artifact_gate_status(cfg, &json!({ "id": id, "submit": submit }))
}

fn bare_receipt(card: &Value, gate: &str, record: &Path) -> Value {
    json!({
        "gate": gate,
        "gate_revision": "1",
        "result": "pass",
        "manifest_digest": card["manifest_digest"],
        "toolchain_digest": card["toolchain_digest"],
        "record_path": record.display().to_string(),
    })
}

#[test]
fn register_honours_the_card_body_producer_object() {
    let dir = fixture("prod-obj");
    let cfg = cfg_for(&dir);
    let root = dir.join("work/out");
    write(&root.join("result.txt"), "the work\n");
    let card = register_with(
        &cfg,
        &sid("cure:prod-obj"),
        "brief",
        &root,
        json!({ "producer": { "identity": "cure-lane", "revision": "r1" } }),
    );
    assert_eq!(card["producer"]["identity"], json!("cure-lane"), "{card}");
    assert_eq!(card["producer"]["revision"], json!("r1"), "{card}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn register_honours_the_card_body_producer_string() {
    let dir = fixture("prod-str");
    let cfg = cfg_for(&dir);
    let root = dir.join("work/out");
    write(&root.join("result.txt"), "the work\n");
    let card = register_with(
        &cfg,
        &sid("cure:prod-str"),
        "brief",
        &root,
        json!({ "producer": "cure-lane@r2" }),
    );
    assert_eq!(card["producer"]["identity"], json!("cure-lane"), "{card}");
    assert_eq!(card["producer"]["revision"], json!("r2"), "{card}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn flat_producer_args_override_the_card_body() {
    // The lane-close-check route: flat args are the caller's
    // explicit statement and keep winning over the body.
    let dir = fixture("prod-flat");
    let cfg = cfg_for(&dir);
    let root = dir.join("work/out");
    write(&root.join("result.txt"), "the work\n");
    let card = register_with(
        &cfg,
        &sid("cure:prod-flat"),
        "brief",
        &root,
        json!({
            "producer": { "identity": "body", "revision": "b1" },
            "producer_identity": "flat",
            "producer_revision": "f1",
        }),
    );
    assert_eq!(card["producer"]["identity"], json!("flat"), "{card}");
    assert_eq!(card["producer"]["revision"], json!("f1"), "{card}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn body_producer_run_is_accepted_end_to_end() {
    // The P0 shape, whole: a contract whose producer the
    // outputs carry in their card bodies (never as flat
    // args) runs to accepted once its gates are receipted.
    let dir = fixture("e2e");
    let cfg = cfg_for(&dir);
    let root = dir.join("work/out");
    write(&root.join("result.txt"), "the work\n");
    let out_id = sid("cure:e2e");
    let contract = json!({
        "spec": "task-contract/1",
        "task_id": sid("cure-task"),
        "producer": { "identity": "cure-lane", "revision": "r1" },
        "inputs": [],
        "outputs": [{ "id": out_id, "class": "brief", "root": root.display().to_string() }],
        "gate_ids": ["brief_check", "task_contract_check"],
        "resource_bounds": { "max_output_files": 10, "max_output_bytes": 100000 },
        "review_holds": [],
    });
    ops::task_contract_check(&cfg, &json!({ "contract": contract })).expect("contract check");
    let card = register_with(
        &cfg,
        &out_id,
        "brief",
        &root,
        json!({ "producer": { "identity": "cure-lane", "revision": "r1" } }),
    );
    for (i, gate) in ["brief_check", "task_contract_check"].iter().enumerate() {
        let record = sealed_record(
            &dir,
            &format!("e2e-{i}.md"),
            &out_id,
            card["manifest_digest"].as_str().expect("digest"),
        );
        submit(&cfg, &out_id, bare_receipt(&card, gate, &record)).expect("receipt");
    }
    let run = ops::task_run_check(&cfg, &json!({ "task_id": sid("cure-task") })).expect("run check");
    assert_eq!(run["verdict"], json!("accepted"), "{run}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn wrapped_envelope_is_refused_and_teaches() {
    // The CLI files the receipt file's JSON under `submit`;
    // a file carrying the args envelope therefore arrives
    // double-wrapped. This lane's cure of record (RECORD-P0)
    // unwrapped that shape silently; the lockstep ruling
    // (gunsmith-scan-port-20261217, adopting the bespoke
    // twin's refuse-and-teach) refuses it instead: the
    // refusal names the layer mistake and restates the
    // whole envelope, and the SAME receipt filed bare —
    // the correction the error alone teaches — then earns
    // the gate exactly as before.
    let dir = fixture("envelope");
    let cfg = cfg_for(&dir);
    let root = dir.join("work/out");
    write(&root.join("result.txt"), "the work\n");
    let id = sid("cure:envelope");
    let card = register_with(
        &cfg,
        &id,
        "census",
        &root,
        json!({ "producer_identity": "cure-lane", "producer_revision": "r1" }),
    );
    let record = sealed_record(
        &dir,
        "envelope.md",
        &id,
        card["manifest_digest"].as_str().expect("digest"),
    );
    let mut receipt = bare_receipt(&card, "census_coverage_check", &record);
    receipt["population"] = json!(1);
    receipt["examined"] = json!(1);
    receipt["target_nonempty"] = json!(true);
    let err = submit(&cfg, &id, json!({ "submit": receipt.clone() }))
        .expect_err("wrapped envelope refuses");
    assert!(
        err.message.contains("wrapped in a further \"submit\" key"),
        "{}",
        err.message
    );
    assert!(
        err.message.contains("Minimal well-formed receipt"),
        "{}",
        err.message
    );
    let status = submit(&cfg, &id, receipt).expect("bare receipt");
    assert_eq!(status["status"], json!("admitted"), "{status}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn receipt_field_errors_name_the_condition() {
    let dir = fixture("errnames");
    let cfg = cfg_for(&dir);
    let root = dir.join("work/out");
    write(&root.join("result.txt"), "the work\n");
    let id = sid("cure:errnames");
    let card = register_with(
        &cfg,
        &id,
        "census",
        &root,
        json!({ "producer_identity": "cure-lane", "producer_revision": "r1" }),
    );
    let record = sealed_record(
        &dir,
        "errnames.md",
        &id,
        card["manifest_digest"].as_str().expect("digest"),
    );

    // Missing gate: the error says missing, not "must be a string".
    let mut no_gate = bare_receipt(&card, "census_coverage_check", &record);
    no_gate.as_object_mut().expect("receipt").remove("gate");
    let err = submit(&cfg, &id, no_gate).expect_err("missing gate refuses");
    assert!(err.message.contains("`submit.gate` is missing"), "{}", err.message);

    // The gate_id spelling is not an alias: same truthful error.
    let mut gate_id = bare_receipt(&card, "census_coverage_check", &record);
    let gate = gate_id.as_object_mut().expect("receipt").remove("gate").expect("gate");
    gate_id["gate_id"] = gate;
    let err = submit(&cfg, &id, gate_id).expect_err("gate_id is not an alias");
    assert!(err.message.contains("`submit.gate` is missing"), "{}", err.message);

    // Wrong type: now the "must be a string" message is the true one.
    let mut bad_type = bare_receipt(&card, "census_coverage_check", &record);
    bad_type["gate"] = json!(7);
    let err = submit(&cfg, &id, bad_type).expect_err("wrong-type gate refuses");
    assert!(
        err.message.contains("`submit.gate` must be a string"),
        "{}",
        err.message
    );

    // An unknown gate is still refused as a gate, unchanged.
    let unknown = bare_receipt(&card, "no_such_gate", &record);
    let err = submit(&cfg, &id, unknown).expect_err("unknown gate refuses");
    assert!(err.message.contains("not a required gate"), "{}", err.message);
    let _ = fs::remove_dir_all(&dir);
}
