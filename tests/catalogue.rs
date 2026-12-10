//! The catalogue write-path battery: the round trip
//! (queue → gate-handoff shape → enrolment visible to
//! census) plus the adversarial refusals of record —
//! in-place edits, a concurrent writer, a stale base, a
//! ref that fails the check_catalogue condition, and a
//! landing short on gate evidence.
//!
//! Every test runs over a fixture wannier tree (a real git
//! repo with one cell) and a fixture data dir; the real
//! catalogue is never touched.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

use gunsmith::Config;
use gunsmith::ops;

struct Fixture {
    base: PathBuf,
    wannier: PathBuf,
    data: PathBuf,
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

/// A fixture wannier tree: `cells/demo` introduced at ref1,
/// `catalogue.yml` registering it at ref1, then ref2 changing
/// the cell's pin. Returns the fixture and (ref1, ref2).
fn make_fixture(tag: &str) -> (Fixture, String, String) {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let base =
        std::env::temp_dir().join(format!("gunsmith-cat-{tag}-{}-{nanos}", std::process::id()));
    let wannier = base.join("wannier");
    let data = base.join("data");
    let cell = wannier.join("cells").join("demo");
    fs::create_dir_all(&cell).expect("cell dir");
    fs::create_dir_all(&data).expect("data dir");
    fs::write(cell.join("wannier.yml"), "name: demo\n").expect("wannier.yml");
    fs::write(cell.join("pin.txt"), "three 0.187.0\n").expect("pin");
    git(&wannier, &["init", "-q"]);
    git(&wannier, &["config", "user.name", "Fixture"]);
    git(
        &wannier,
        &["config", "user.email", "fixture@example.invalid"],
    );
    let ref1 = commit_all(&wannier, "cell: demo introduced");
    fs::write(
        wannier.join("catalogue.yml"),
        format!("cells:\n  - path: cells/demo\n    ref: {ref1}\n"),
    )
    .expect("catalogue.yml");
    commit_all(&wannier, "catalogue: register demo");
    fs::write(cell.join("pin.txt"), "three 0.190.0\n").expect("pin bump");
    let ref2 = commit_all(&wannier, "cell: demo pin bump");
    (
        Fixture {
            base,
            wannier,
            data,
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
        skills_roots: Vec::new(),
        catalogue_root: fx.wannier.clone(),
        data_dir: fx.data.clone(),
        home: fx.base.clone(),
    }
}

fn pin_bump_evidence() -> Value {
    json!({
        "render": "lane record: renders at defaults + named data set, both build",
        "build-tests": "lane record: rendered project green, tests pass",
        "lint": "lane record: clippy -D warnings clean",
        "wannier-verify": "lane record: wannier verify exit 0",
        "snippet-compile": "lane record: docs snippets typecheck against 0.190.0",
    })
}

fn queue_demo(cfg: &Config) -> String {
    let queued = ops::catalogue_queue(
        cfg,
        &json!({
            "cell": "cells/demo",
            "kind": "pin-bump",
            "evidence": "census: three r187 pin stale, r190 current",
        }),
    )
    .expect("queue succeeds");
    queued["queued"]["id"]
        .as_str()
        .expect("queue id")
        .to_string()
}

#[test]
fn round_trip_queue_handoff_enrol_visible_to_census() {
    let (fx, ref1, ref2) = make_fixture("roundtrip");
    let cfg = config(&fx);
    let before = ops::catalogue_status(&cfg).expect("status");
    assert_eq!(before["entries"][0]["ref"], json!(ref1));
    assert_eq!(before["queue"], json!([]));

    let id = queue_demo(&cfg);
    // The gate-handoff shape: the queued entry, read back
    // through census, names every gate the landing must
    // evidence.
    let mid = ops::catalogue_status(&cfg).expect("status");
    assert_eq!(mid["queue"][0]["id"], json!(id));
    assert_eq!(mid["queue"][0]["base_ref"], json!(ref1));
    let gates: Vec<&str> = mid["queue"][0]["required_gates"]
        .as_array()
        .expect("gates array")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert_eq!(gates.len(), 5);
    assert!(gates.contains(&"snippet-compile"));

    // Short one gate: the landing is refused, by name.
    let mut short = pin_bump_evidence();
    short.as_object_mut().expect("object").remove("lint");
    let refused = ops::catalogue_enrol(
        &cfg,
        &json!({"queue_id": id, "new_ref": ref2, "gate_evidence": short}),
    )
    .expect_err("short evidence refuses");
    assert_eq!(refused.code, "GUN-CAT-GATE-EVIDENCE");
    assert!(refused.message.contains("lint"));

    let enrolled = ops::catalogue_enrol(
        &cfg,
        &json!({"queue_id": id, "new_ref": ref2, "gate_evidence": pin_bump_evidence()}),
    )
    .expect("full evidence lands");
    assert_eq!(enrolled["enrolled"]["old_ref"], json!(ref1));
    assert_eq!(enrolled["enrolled"]["new_ref"], json!(ref2));

    // The ref moved, as a commit whose message names the
    // supersession, and census now shows the new state.
    let text = fs::read_to_string(fx.wannier.join("catalogue.yml")).expect("catalogue");
    assert!(text.contains(&format!("ref: {ref2}")));
    let subject = git(&fx.wannier, &["log", "-1", "--format=%s"]);
    assert!(subject.contains(&id), "commit subject: {subject}");
    let after = ops::catalogue_status(&cfg).expect("status");
    assert_eq!(after["entries"][0]["ref"], json!(ref2));
    assert_eq!(after["enrolments"]["count"], json!(1));
    assert_eq!(after["enrolments"]["last"][0]["queue_id"], json!(id));
    assert_eq!(after["queue"][0]["status"], json!("landed"));
}

#[test]
fn in_place_supersessions_are_refused() {
    let (fx, ref1, _ref2) = make_fixture("inplace");
    let cfg = config(&fx);
    let refused = ops::catalogue_queue(
        &cfg,
        &json!({
            "cell": "cells/demo",
            "kind": "pin-bump",
            "evidence": "census finding",
            "proposed_ref": ref1,
        }),
    )
    .expect_err("same-ref proposal refuses");
    assert_eq!(refused.code, "GUN-CAT-INPLACE");

    let id = queue_demo(&cfg);
    let refused = ops::catalogue_enrol(
        &cfg,
        &json!({"queue_id": id, "new_ref": ref1, "gate_evidence": pin_bump_evidence()}),
    )
    .expect_err("same-ref landing refuses");
    assert_eq!(refused.code, "GUN-CAT-INPLACE");
}

#[test]
fn concurrent_writer_is_refused_and_stale_lock_is_taken_over() {
    let (fx, _ref1, _ref2) = make_fixture("lock");
    let cfg = config(&fx);
    let mut sleeper = Command::new("sleep")
        .arg("30")
        .spawn()
        .expect("sleeper spawns");
    let lock_path = fx.data.join("catalogue-writer.lock");
    fs::write(
        &lock_path,
        json!({"pid": sleeper.id(), "token": "other", "op": "queue", "started_unix": 0})
            .to_string(),
    )
    .expect("plant lock");
    let refused = ops::catalogue_queue(
        &cfg,
        &json!({"cell": "cells/demo", "kind": "docs-pack", "evidence": "census finding"}),
    )
    .expect_err("live foreign lock refuses");
    assert_eq!(refused.code, "GUN-CAT-WRITER-LOCK");
    let _ = sleeper.kill();
    let _ = sleeper.wait();

    // A lock whose holder no longer exists is stale: the op
    // proceeds and reports the takeover.
    fs::write(
        &lock_path,
        json!({"pid": u32::MAX, "token": "ghost", "op": "queue", "started_unix": 0}).to_string(),
    )
    .expect("plant stale lock");
    let queued = ops::catalogue_queue(
        &cfg,
        &json!({"cell": "cells/demo", "kind": "docs-pack", "evidence": "census finding"}),
    )
    .expect("stale lock is taken over");
    let note = queued["writer_lock_note"].as_str().expect("takeover note");
    assert!(note.contains("stale"), "note: {note}");
}

#[test]
fn stale_base_is_refused_after_a_competing_landing() {
    let (fx, _ref1, ref2) = make_fixture("stale");
    let cfg = config(&fx);
    let first = queue_demo(&cfg);
    let second = queue_demo(&cfg);
    ops::catalogue_enrol(
        &cfg,
        &json!({"queue_id": second, "new_ref": ref2, "gate_evidence": pin_bump_evidence()}),
    )
    .expect("second landing succeeds");
    let refused = ops::catalogue_enrol(
        &cfg,
        &json!({"queue_id": first, "new_ref": ref2, "gate_evidence": pin_bump_evidence()}),
    )
    .expect_err("stale base refuses");
    assert_eq!(refused.code, "GUN-CAT-STALE-BASE");
}

#[test]
fn refs_failing_the_catalogue_condition_are_refused() {
    let (fx, ref1, _ref2) = make_fixture("badref");
    let cfg = config(&fx);
    let id = queue_demo(&cfg);
    let refused = ops::catalogue_enrol(
        &cfg,
        &json!({
            "queue_id": id,
            "new_ref": "1111111111111111111111111111111111111111",
            "gate_evidence": pin_bump_evidence(),
        }),
    )
    .expect_err("nonexistent commit refuses");
    assert_eq!(refused.code, "GUN-CAT-REF-INVALID");

    // A real commit at which the cell's wannier.yml is gone
    // fails the check_catalogue condition the same way.
    fs::remove_file(fx.wannier.join("cells").join("demo").join("wannier.yml"))
        .expect("remove manifest");
    let ref3 = commit_all(&fx.wannier, "cell: demo manifest removed");
    assert_ne!(ref3, ref1);
    let refused = ops::catalogue_enrol(
        &cfg,
        &json!({"queue_id": id, "new_ref": ref3, "gate_evidence": pin_bump_evidence()}),
    )
    .expect_err("manifest-less ref refuses");
    assert_eq!(refused.code, "GUN-CAT-REF-INVALID");
}

#[test]
fn unconfigured_and_malformed_requests_are_refused() {
    let (fx, _ref1, _ref2) = make_fixture("unconfigured");
    let mut cfg = config(&fx);
    cfg.catalogue_root = fx.base.join("nowhere");
    let refused = ops::catalogue_status(&cfg).expect_err("no catalogue refuses");
    assert_eq!(refused.code, "GUN-CAT-UNCONFIGURED");

    let cfg = config(&fx);
    let refused = ops::catalogue_queue(
        &cfg,
        &json!({"cell": "cells/demo", "kind": "bogus", "evidence": "finding"}),
    )
    .expect_err("unknown kind is a params failure");
    assert!(refused.is_params);
    let refused = ops::catalogue_queue(
        &cfg,
        &json!({"cell": "cells/demo", "kind": "pin-bump", "evidence": "  "}),
    )
    .expect_err("blank evidence is a params failure");
    assert!(refused.is_params);
    let refused = ops::catalogue_queue(
        &cfg,
        &json!({"cell": "cells/absent", "kind": "pin-bump", "evidence": "finding"}),
    )
    .expect_err("unknown cell refuses");
    assert_eq!(refused.code, "GUN-CAT-NO-SUCH-CELL");
}
