//! The adapt battery: the `adapt_verify` op over fixture
//! skills (the prototype checker's fixtures re-expressed),
//! the `adapt-check` catalogue gate at enrolment — a skill
//! failing AC-08 refused by name, a passing run landing —
//! and the census export carrying the verdicts.
//!
//! Half validation, half adversarial. Fixture wannier tree
//! and fixture skills roots throughout; the real catalogue
//! and skills corpus are never touched.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

use gunsmith::Config;
use gunsmith::export;
use gunsmith::ops;

struct Fixture {
    base: PathBuf,
    wannier: PathBuf,
    data: PathBuf,
    skills: PathBuf,
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.base);
    }
}

fn git(dir: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .expect("git runs");
    assert!(
        output.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).trim().to_string()
}

fn commit_all(dir: &Path, message: &str) -> String {
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "-m", message]);
    git(dir, &["rev-parse", "HEAD"])
}

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("parent")).expect("dirs");
    fs::write(path, text).expect("write");
}

/// A clean adapted skill: every artefact-facing requirement
/// stamped in the artefact (the adapt-validation lane's
/// programme lesson), labelled `label`.
fn clean_skill(name: &str, label: &str) -> String {
    format!(
        "---\nname: {name}\ndescription: A clean adapted fixture skill.\nlicense: MIT\nmetadata:\n  content_label: {label}\n---\n\n# Fixture\n\n**Provenance.** Adapted clean-room from example/fixture-skill\n(https://github.com/example/fixture-skill), MIT, © 2026 Example.\nSee `references/NOTES.md`. Lane record: `~/workspace/fixture-lane/RECORD.md`.\n\n## Checker\n\nRun the adapt checks over this skill; it must pass before the skill counts.\n"
    )
}

/// The same skill with no Bloch label anywhere: AC-08 fails,
/// everything else passes.
fn unlabelled_skill(name: &str) -> String {
    format!(
        "---\nname: {name}\ndescription: An unlabelled adapted fixture skill.\nlicense: MIT\n---\n\n# Fixture\n\n**Provenance.** Adapted clean-room from example/fixture-skill, MIT, © 2026 Example.\nRecord: `~/workspace/fixture-lane/RECORD.md`.\n\n## Validation\n\nValidated against the fixture record.\n"
    )
}

/// A fixture: wannier tree with `cells/demo` (ref1 → ref2),
/// a data dir, and a skills root carrying `local-clean`
/// (sfw), `local-nolabel`, and `local-nsfw`.
fn make_fixture(tag: &str) -> (Fixture, String, String) {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let base = std::env::temp_dir().join(format!(
        "gunsmith-adapt-{tag}-{}-{nanos}",
        std::process::id()
    ));
    let wannier = base.join("wannier");
    let data = base.join("data");
    let skills = base.join("skills");
    let cell = wannier.join("cells").join("demo");
    fs::create_dir_all(&cell).expect("cell dir");
    fs::create_dir_all(&data).expect("data dir");
    write(&cell.join("wannier.yml"), "name: demo\n");
    write(&cell.join("pin.txt"), "three 0.187.0\n");
    git(&wannier, &["init", "-q"]);
    git(&wannier, &["config", "user.name", "Fixture"]);
    git(
        &wannier,
        &["config", "user.email", "fixture@example.invalid"],
    );
    let ref1 = commit_all(&wannier, "cell: demo introduced");
    write(
        &wannier.join("catalogue.yml"),
        &format!("cells:\n  - path: cells/demo\n    ref: {ref1}\n"),
    );
    commit_all(&wannier, "catalogue: register demo");
    write(&cell.join("pin.txt"), "three 0.190.0\n");
    let ref2 = commit_all(&wannier, "cell: demo pin bump");

    write(
        &skills.join("local-clean").join("SKILL.md"),
        &clean_skill("local-clean", "sfw"),
    );
    write(
        &skills
            .join("local-clean")
            .join("references")
            .join("NOTES.md"),
        "# notes\n",
    );
    write(
        &skills.join("local-nolabel").join("SKILL.md"),
        &unlabelled_skill("local-nolabel"),
    );
    write(
        &skills.join("local-nsfw").join("SKILL.md"),
        &clean_skill("local-nsfw", "nsfw"),
    );
    write(
        &skills
            .join("local-nsfw")
            .join("references")
            .join("NOTES.md"),
        "# notes\n",
    );
    // The lane record the fixture skills reference
    // (`~/workspace/fixture-lane/RECORD.md` under the
    // fixture home): real, sealed under record-seal/1,
    // and binding each skill's primary digest beside its
    // licence line — adapt-check/2 resolves, verifies,
    // and binds it; a bare RECORD.md token is not
    // evidence (the adapt-check/1 fixture shape).
    let record_body = format!(
        "# Fixture lane record\n\n## local-clean\n\nLicence: MIT\nArtefact digest: {}\n\n## local-nolabel\n\nLicence: MIT\nArtefact digest: {}\n\n## local-nsfw\n\nLicence: MIT\nArtefact digest: {}\n",
        gunsmith::seal::sha256_hex(clean_skill("local-clean", "sfw").as_bytes()),
        gunsmith::seal::sha256_hex(unlabelled_skill("local-nolabel").as_bytes()),
        gunsmith::seal::sha256_hex(clean_skill("local-nsfw", "nsfw").as_bytes()),
    );
    write(
        &base
            .join("workspace")
            .join("fixture-lane")
            .join("RECORD.md"),
        &gunsmith::seal::seal_text(&record_body),
    );

    (
        Fixture {
            base,
            wannier,
            data,
            skills,
        },
        ref1,
        ref2,
    )
}

fn config(fx: &Fixture) -> Config {
    Config {
        opt_root: fx.base.join("opt"),
        manifest_path: fx.base.join("MANIFEST.md"),
        mirror_roots: Vec::new(),
        skills_roots: vec![fx.skills.clone()],
        catalogue_root: fx.wannier.clone(),
        data_dir: fx.data.clone(),
        home: fx.base.clone(),
    }
}

/// Render one adapt run over a fixture skill in the
/// checker's own output shape — the text a lane pastes as
/// `adapt-check` gate evidence. Produced by running the
/// twin's own adapt module (through the op), never typed.
fn adapt_run_text(cfg: &Config, skill: &str) -> String {
    let verdict = ops::adapt_verify(cfg, &json!({"skill": skill})).expect("adapt run");
    let mut text = String::new();
    for check in verdict["checks"].as_array().expect("checks") {
        text.push_str(&format!(
            "{} {}: {}\n",
            check["check"].as_str().expect("check id"),
            check["name"].as_str().expect("check name"),
            check["status"].as_str().expect("check status"),
        ));
    }
    if verdict["verdict"] == json!("adapted") {
        text.push_str("VERDICT: ADAPTED\n");
    } else {
        let failing: Vec<&str> = verdict["failing"]
            .as_array()
            .expect("failing list")
            .iter()
            .filter_map(Value::as_str)
            .collect();
        text.push_str(&format!(
            "VERDICT: NOT-YET — failing: {}\n",
            failing.join(", ")
        ));
    }
    text
}

fn section7_evidence() -> Value {
    json!({
        "render": "lane record: renders at defaults + named data set, both build",
        "build-tests": "lane record: rendered project green, tests pass",
        "lint": "lane record: clippy -D warnings clean",
        "wannier-verify": "lane record: wannier verify exit 0",
        "snippet-compile": "lane record: docs snippets typecheck",
        "docs-complete": "lane record: docs pack complete",
    })
}

fn queue_payload_change(cfg: &Config) -> String {
    let queued = ops::catalogue_queue(
        cfg,
        &json!({
            "cell": "cells/demo",
            "kind": "payload-change",
            "evidence": "adapt battery: payload change under test",
        }),
    )
    .expect("queue succeeds");
    queued["queued"]["id"]
        .as_str()
        .expect("queue id")
        .to_string()
}

#[test]
fn adapt_verify_clean_skill_is_adapted() {
    let (fx, _ref1, _ref2) = make_fixture("clean");
    let cfg = config(&fx);
    let verdict = ops::adapt_verify(&cfg, &json!({"skill": "local-clean"})).expect("verify runs");
    assert_eq!(verdict["verdict"], json!("adapted"), "{verdict}");
    assert_eq!(verdict["spec"], json!("adapt-check/2"));
    assert_eq!(verdict["bloch_label"], json!("sfw"));
    let checks = verdict["checks"].as_array().expect("checks");
    assert_eq!(checks.len(), 11);
    // No caller record supplied: AC-03 evaluates the
    // record the skill itself references — under
    // adapt-check/2 that record must resolve, verify,
    // and bind (the sealed fixture record does), so the
    // check passes on evidence, never on a token.
    let ac03 = checks
        .iter()
        .find(|c| c["check"] == json!("AC-03"))
        .expect("AC-03 row");
    assert_eq!(ac03["status"], json!("pass"));
}

#[test]
fn adapt_verify_licence_fraud_and_unlabelled_are_named() {
    let (fx, _ref1, _ref2) = make_fixture("fraud");
    let cfg = config(&fx);
    // The prototype's licence-fraud fixture: the artefact
    // claims MIT; the record of record says the source has
    // no licence at all.
    let record_path = fx.base.join("RECORD.md");
    write(
        &record_path,
        "# Fixture evaluation record\n\n## 1. example/fixture-skill — STUDY\n\nLicence: **none** (no LICENSE file).\n",
    );
    let verdict = ops::adapt_verify(
        &cfg,
        &json!({
            "skill": "local-clean",
            "record": record_path.display().to_string(),
            "source_key": "fixture-skill",
        }),
    )
    .expect("verify runs");
    assert_eq!(verdict["verdict"], json!("not-yet"), "{verdict}");
    let failing: Vec<&str> = verdict["failing"]
        .as_array()
        .expect("failing list")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert!(
        failing.contains(&"AC-03 ADAPT-LICENCE-MISMATCH"),
        "failing: {failing:?}"
    );

    // record without source_key is a params failure.
    let refused = ops::adapt_verify(
        &cfg,
        &json!({"skill": "local-clean", "record": record_path.display().to_string()}),
    )
    .expect_err("half a record input refuses");
    assert!(refused.is_params);

    // The unlabelled skill fails AC-08, by name.
    let verdict = ops::adapt_verify(&cfg, &json!({"skill": "local-nolabel"})).expect("verify runs");
    assert_eq!(verdict["verdict"], json!("not-yet"));
    assert_eq!(verdict["bloch_label"], Value::Null);
    let failing: Vec<&str> = verdict["failing"]
        .as_array()
        .expect("failing list")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert!(
        failing.contains(&"AC-08 ADAPT-NO-BLOCH-LABEL"),
        "failing: {failing:?}"
    );
}

#[test]
fn payload_change_requires_and_enforces_the_adapt_gate() {
    let (fx, _ref1, ref2) = make_fixture("gate");
    let cfg = config(&fx);
    let id = queue_payload_change(&cfg);

    // The handoff shape: a payload change names seven gates,
    // adapt-check among them.
    let status = ops::catalogue_status(&cfg).expect("status");
    let gates: Vec<&str> = status["queue"][0]["required_gates"]
        .as_array()
        .expect("gates array")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert_eq!(gates.len(), 7, "gates: {gates:?}");
    assert!(gates.contains(&"adapt-check"));

    // No adapt evidence at all: refused as a missing gate,
    // naming adapt-check.
    let refused = ops::catalogue_enrol(
        &cfg,
        &json!({"queue_id": id, "new_ref": ref2, "gate_evidence": section7_evidence()}),
    )
    .expect_err("missing adapt evidence refuses");
    assert_eq!(refused.code, "GUN-CAT-GATE-EVIDENCE");
    assert!(
        refused.message.contains("adapt-check"),
        "{}",
        refused.message
    );

    // A genuine NOT-YET run (the unlabelled skill) as
    // evidence: refused by the adapt refusal, naming AC-08.
    let mut evidence = section7_evidence();
    evidence["adapt-check"] = json!(adapt_run_text(&cfg, "local-nolabel"));
    let refused = ops::catalogue_enrol(
        &cfg,
        &json!({"queue_id": id, "new_ref": ref2, "gate_evidence": evidence}),
    )
    .expect_err("NOT-YET adapt run refuses");
    assert_eq!(refused.code, "GUN-CAT-ADAPT-FAILED");
    assert!(refused.message.contains("AC-08"), "{}", refused.message);
    assert!(
        refused.message.contains("ADAPT-NO-BLOCH-LABEL"),
        "{}",
        refused.message
    );

    // Evidence with no verdict line is not a run: refused
    // the same way.
    let mut evidence = section7_evidence();
    evidence["adapt-check"] = json!("lane note: adapt checks were run");
    let refused = ops::catalogue_enrol(
        &cfg,
        &json!({"queue_id": id, "new_ref": ref2, "gate_evidence": evidence}),
    )
    .expect_err("verdict-less evidence refuses");
    assert_eq!(refused.code, "GUN-CAT-ADAPT-FAILED");

    // A genuine ADAPTED run (the clean skill): the landing
    // goes through.
    let mut evidence = section7_evidence();
    evidence["adapt-check"] = json!(adapt_run_text(&cfg, "local-clean"));
    let enrolled = ops::catalogue_enrol(
        &cfg,
        &json!({"queue_id": id, "new_ref": ref2, "gate_evidence": evidence}),
    )
    .expect("ADAPTED run lands");
    assert_eq!(enrolled["enrolled"]["new_ref"], json!(ref2));
}

#[test]
fn census_export_carries_adapt_verdicts_in_scope() {
    let (fx, _ref1, _ref2) = make_fixture("export");
    let cfg = config(&fx);
    let export = export::census_export(&cfg, &json!({"generated_at": "2026-12-15T00:00:00Z"}))
        .expect("export runs");
    assert_eq!(export["snapshot"]["adapt_scope"], json!("sfw"));
    let entries = export["entries"].as_array().expect("entries");
    let skill_entry = |name: &str| {
        entries
            .iter()
            .find(|e| e["kind"] == json!("skill") && e["name"] == json!(name))
            .unwrap_or_else(|| panic!("skill entry {name} present"))
    };
    // In scope (sfw): the verdict rides, adapted.
    let clean = skill_entry("local-clean");
    assert_eq!(clean["adapt"]["verdict"], json!("adapted"), "{clean}");
    assert_eq!(
        clean["adapt"]["checks"].as_array().expect("checks").len(),
        11
    );
    // Unlabelled: the verdict rides too — it fails AC-08 in
    // both twins, and the failure must be visible here.
    let nolabel = skill_entry("local-nolabel");
    assert_eq!(nolabel["adapt"]["verdict"], json!("not-yet"));
    // Out of scope (nsfw): no adapt block; bespoke reports it.
    let nsfw = skill_entry("local-nsfw");
    assert_eq!(nsfw["adapt"], Value::Null);
}

/// The probed surface: the built binary serves nineteen
/// tools, adapt_verify among them. This is the tool count
/// of record for the branch (the card re-cut is cut from
/// the same probe at landing).
#[test]
fn built_binary_serves_twentythree_tools_with_adapt_verify() {
    let out = gunsmith::client::fetch_stdio(
        env!("CARGO_BIN_EXE_gunsmith"),
        &[],
        std::time::Duration::from_secs(20),
    )
    .expect("the built binary answers a session");
    let names: Vec<&str> = out.tools.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(names.len(), 23, "tools: {names:?}");
    assert!(names.contains(&"adapt_verify"), "tools: {names:?}");
    assert_eq!(out.server_name, "gunsmith");
}
