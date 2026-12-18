//! Regression battery for the twin-cure lockstep port
//! (gunsmith-scan-port-20261217): the five bespoke twin
//! cures of record (bespoke-twin-cure-20261217, landed at
//! ebe1e64) carried to this twin — the manifest cap, the
//! self-referential receipt digest, the producer shapes,
//! and the refuse-and-teach receipt envelope. The sibling
//! scan cure rides in tests/taskgate_scan_port.rs. Each
//! test mirrors the bespoke cure's shape; the two
//! gunsmith-specific pins (files-only bound counting, the
//! last-'@' producer split) are marked as such.

use std::fs;
use std::path::{Path, PathBuf};

use gunsmith::Config;
use gunsmith::ops;
use gunsmith::seal::sha256_hex;
use serde_json::{Value, json};

fn fixture(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("gunsmith-port-{tag}-{}", std::process::id()));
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

fn register(cfg: &Config, id: &str, class: &str, root: &Path) -> Value {
    ops::artifact_register(
        cfg,
        &json!({
            "id": id,
            "class": class,
            "version": "0.1.0",
            "root": root.display().to_string(),
            "owner": "lane:port-test",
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
    let body = format!("# Gate record\n\n## run\n\nArtefact: {id}\nManifest: {manifest_digest}\n");
    let path = dir.join(name);
    write(&path, &gunsmith::seal::seal_text(&body));
    path
}

fn submit_gate(cfg: &Config, id: &str, card: &Value, gate: &str, record: &Path) -> Value {
    ops::artifact_gate_status(
        cfg,
        &json!({
            "id": id,
            "submit": {
                "gate": gate,
                "result": "pass",
                "manifest_digest": card["manifest_digest"],
                "toolchain_digest": card["toolchain_digest"],
                "record_path": record.display().to_string(),
            }
        }),
    )
    .expect("gate status")
}

// ----------------------------------------------------------------
// (1) The manifest cap

#[test]
fn manifest_admits_more_than_4096_files() {
    let dir = fixture("cap");
    let root = dir.join("big-output");
    fs::create_dir_all(&root).expect("output root");
    // 4,200 files: beyond the pre-cure cap of 4,096, in
    // the shape of lane A's 7,001-file texture output.
    for i in 0..4_200 {
        write(&root.join(format!("f{i:05}.txt")), "x\n");
    }
    let manifest = gunsmith::registry::manifest_of(&root).expect("manifest");
    assert!(
        !manifest.partial,
        "a 4,200-file output must manifest completely, not partially"
    );
    assert_eq!(manifest.children.len(), 4_200);
    let cfg = cfg_for(&dir);
    let card = register(&cfg, &sid("build:cap"), "build", &root);
    assert_eq!(card["manifest_partial"], json!(false), "{card}");
    assert_ne!(
        card["admission"]["status"],
        json!("partial"),
        "a complete manifest must not park the card at partial: {card}"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn manifest_bound_counts_files_not_entries() {
    // Gunsmith pin of the ported counting rule: directory
    // entries and .git children never spend the bound —
    // only files do. 5,000 empty directories and a .git
    // tree beside five real files manifest completely.
    let dir = fixture("counting");
    let root = dir.join("many-dirs");
    for i in 0..5_000 {
        fs::create_dir_all(root.join(format!("d{i:05}"))).expect("dir");
    }
    write(&root.join(".git/objects/pack/blob"), "not an artefact\n");
    for i in 0..5 {
        write(&root.join(format!("f{i}.txt")), "x\n");
    }
    let manifest = gunsmith::registry::manifest_of(&root).expect("manifest");
    assert!(!manifest.partial, "entries must not spend the file bound");
    assert_eq!(manifest.children.len(), 5);
    let _ = fs::remove_dir_all(&dir);
}

// ----------------------------------------------------------------
// (4) Producer resolution — the last-'@' split

#[test]
fn producer_string_splits_at_the_last_at() {
    // The split rule bespoke aligned to this twin at
    // ebe1e64: an identity containing '@' keeps it.
    let dir = fixture("producer-at");
    let cfg = cfg_for(&dir);
    let root = dir.join("out");
    write(&root.join("a.txt"), "alpha\n");
    let card = ops::artifact_register(
        &cfg,
        &json!({
            "id": sid("build:producer-at"),
            "class": "build",
            "version": "0.1.0",
            "root": root.display().to_string(),
            "owner": "lane:port-test",
            "origin": "fixture",
            "producer": "team@lane@r7",
            "content_label": gunsmith::adapt::LABEL_SCOPE,
        }),
    )
    .expect("register");
    assert_eq!(card["producer"]["identity"], json!("team@lane"), "{card}");
    assert_eq!(card["producer"]["revision"], json!("r7"), "{card}");
    let _ = fs::remove_dir_all(&dir);
}

// ----------------------------------------------------------------
// (2) The self-referential receipt digest

/// The digest of a root's canonical manifest EXCLUDING
/// `exclude` (a file inside the root), in the registry's
/// canonical form: per file, rel path + NUL + sha256 +
/// '\n', files in sorted order, digested whole.
fn self_excluded_digest(root: &Path, exclude: &Path) -> String {
    let mut files: Vec<PathBuf> = Vec::new();
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        let mut entries: Vec<PathBuf> = fs::read_dir(dir)
            .expect("read dir")
            .flatten()
            .map(|e| e.path())
            .collect();
        entries.sort();
        for path in entries {
            let meta = fs::metadata(&path).expect("stat");
            if meta.is_dir() {
                walk(&path, out);
            } else if meta.is_file() {
                out.push(path);
            }
        }
    }
    walk(root, &mut files);
    files.sort();
    let mut canonical = String::new();
    for file in &files {
        if file == exclude {
            continue;
        }
        let rel = file
            .strip_prefix(root)
            .expect("rel")
            .to_string_lossy()
            .replace('\\', "/");
        let digest = sha256_hex(&fs::read(file).expect("read file"));
        canonical.push_str(&rel);
        canonical.push('\0');
        canonical.push_str(&digest);
        canonical.push('\n');
    }
    sha256_hex(canonical.as_bytes())
}

#[test]
fn record_inside_the_output_root_binds_by_its_self_excluded_digest() {
    let dir = fixture("selfbind");
    let cfg = cfg_for(&dir);
    let out_root = dir.join("lane-records").join("some-lane");
    write(&out_root.join("a.txt"), "alpha\n");
    write(&out_root.join("z.txt"), "omega\n");
    let id = sid("run:selfbind");
    // The record lives INSIDE the output root and states
    // the digest of the root excluding itself: the only
    // digest it can truthfully carry before it exists.
    let record_path = out_root.join("RECORD.md");
    let excluded = self_excluded_digest(&out_root, &record_path);
    let body = format!("# Lane record\n\nArtefact: {id}\nManifest: {excluded}\n");
    write(&record_path, &gunsmith::seal::seal_text(&body));
    // Register naming the binding record: the response
    // must carry the self-excluded digest the record
    // author needs (the authoring surface of the cure).
    let card = ops::artifact_register(
        &cfg,
        &json!({
            "id": id,
            "class": "task_run",
            "version": "0.1.0",
            "root": out_root.display().to_string(),
            "owner": "lane:port-test",
            "origin": "fixture",
            "producer_identity": "test",
            "producer_revision": "1",
            "content_label": gunsmith::adapt::LABEL_SCOPE,
            "binding_record": record_path.display().to_string(),
        }),
    )
    .expect("register");
    assert_eq!(
        card["binding_manifest_digest"],
        json!(excluded),
        "the register response must teach the binding digest: {card}"
    );
    assert_eq!(card["binding_manifest_partial"], json!(false), "{card}");
    for gate in ["record_seal_check", "task_run_check"] {
        let status = submit_gate(&cfg, &id, &card, gate, &record_path);
        let gates = status["gates"].as_array().expect("gates");
        let mine = gates
            .iter()
            .find(|g| g["gate"] == json!(gate))
            .expect("gate eval");
        assert_eq!(mine["state"], json!("valid"), "{status}");
    }
    let status = ops::artifact_gate_status(&cfg, &json!({"id": id})).expect("status");
    assert_eq!(status["status"], json!("admitted"), "{status}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn binding_record_outside_the_root_engages_no_exclusion() {
    let dir = fixture("bindout");
    let cfg = cfg_for(&dir);
    let root = dir.join("out");
    write(&root.join("a.txt"), "alpha\n");
    let outside = dir.join("elsewhere.md");
    write(&outside, "# not inside the root\n");
    let card = ops::artifact_register(
        &cfg,
        &json!({
            "id": sid("build:bindout"),
            "class": "build",
            "version": "0.1.0",
            "root": root.display().to_string(),
            "owner": "lane:port-test",
            "origin": "fixture",
            "producer_identity": "test",
            "producer_revision": "1",
            "content_label": gunsmith::adapt::LABEL_SCOPE,
            "binding_record": outside.display().to_string(),
        }),
    )
    .expect("register");
    assert_eq!(
        card["binding_manifest_digest"],
        Value::Null,
        "no exclusion engages for an outside record: {card}"
    );
    let _ = fs::remove_dir_all(&dir);
}

// ----------------------------------------------------------------
// (5) Receipt submit-shape: refuse and teach

/// One malformed submission; returns the error text.
fn submit_err(cfg: &Config, id: &str, submit: Value) -> String {
    let err = ops::artifact_gate_status(cfg, &json!({"id": id, "submit": submit}))
        .expect_err("a malformed receipt must be refused");
    format!("{err:?}")
}

#[test]
fn receipt_errors_teach_the_envelope() {
    let dir = fixture("envelope");
    let cfg = cfg_for(&dir);
    let root = dir.join("out");
    write(&root.join("a.txt"), "alpha\n");
    let id = sid("build:envelope");
    let card = register(&cfg, &id, "build", &root);
    let manifest = card["manifest_digest"]
        .as_str()
        .expect("digest")
        .to_string();
    let toolchain = card["toolchain_digest"]
        .as_str()
        .expect("toolchain")
        .to_string();
    let record = sealed_record(&dir, "env.md", &id, &manifest);
    let record = record.display().to_string();
    let good = json!({
        "gate": "release_manifest_check",
        "result": "pass",
        "manifest_digest": manifest,
        "toolchain_digest": toolchain,
        "record_path": record,
    });

    // Wrapped in a further "submit" key (the ops-layer
    // shape filed as the CLI receipt): the error must
    // name the layer mistake, not one missing field.
    let wrapped = submit_err(&cfg, &id, json!({"submit": good.clone()}));
    assert!(
        wrapped.contains("receipt object itself"),
        "the wrapped-envelope error must teach the layer: {wrapped}"
    );

    // A missing field: this twin's error names the
    // condition (missing, not must-be-a-string) AND
    // states the whole envelope beneath it.
    let mut no_gate = good.clone();
    no_gate.as_object_mut().expect("obj").remove("gate");
    let missing_gate = submit_err(&cfg, &id, no_gate);
    assert!(
        missing_gate.contains("`submit.gate` is missing"),
        "{missing_gate}"
    );
    assert!(
        missing_gate.contains("toolchain_digest") && missing_gate.contains("record_path"),
        "the error must carry the full envelope: {missing_gate}"
    );

    // No result: the receipt could only ever read as a
    // fail; the refusal must say so and name the field.
    let mut no_result = good.clone();
    no_result.as_object_mut().expect("obj").remove("result");
    let missing_result = submit_err(&cfg, &id, no_result);
    assert!(missing_result.contains("submit.result"), "{missing_result}");

    // No toolchain digest: the receipt could only ever
    // read as stale (bespoke lane C's burned round); the
    // refusal must name the field AND this card's
    // expected value.
    let mut no_toolchain = good.clone();
    no_toolchain
        .as_object_mut()
        .expect("obj")
        .remove("toolchain_digest");
    let missing_toolchain = submit_err(&cfg, &id, no_toolchain);
    assert!(
        missing_toolchain.contains("toolchain_digest") && missing_toolchain.contains(&toolchain),
        "the refusal must name the expected toolchain digest: {missing_toolchain}"
    );

    // A wrong toolchain digest: the refusal names both
    // the submitted and the expected value.
    let mut wrong_toolchain = good.clone();
    wrong_toolchain["toolchain_digest"] = json!("0".repeat(64));
    let wrong = submit_err(&cfg, &id, wrong_toolchain);
    assert!(
        wrong.contains(&"0".repeat(64)) && wrong.contains(&toolchain),
        "the refusal must name both toolchain digests: {wrong}"
    );

    // An unknown gate: the error lists the class's
    // required gates.
    let mut bad_gate = good.clone();
    bad_gate["gate"] = json!("nonsense_gate");
    let unknown = submit_err(&cfg, &id, bad_gate);
    assert!(
        unknown.contains("release_manifest_check"),
        "the unknown-gate error must list the required gates: {unknown}"
    );

    // The well-formed receipt — assembled only from
    // values the twin's own surfaces state — is
    // accepted and the gate reads valid.
    let status = ops::artifact_gate_status(&cfg, &json!({"id": id, "submit": good}))
        .expect("well-formed receipt");
    let gates = status["gates"].as_array().expect("gates");
    let mine = gates
        .iter()
        .find(|g| g["gate"] == json!("release_manifest_check"))
        .expect("gate eval");
    assert_eq!(mine["state"], json!("valid"), "{status}");
    let _ = fs::remove_dir_all(&dir);
}
