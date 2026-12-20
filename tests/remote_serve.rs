//! Snapshot + journal unit gates for the remote face
//! (remote-consumers step 1): the label gate in both
//! frontmatter shapes, snapshot load verification (stored-file
//! tamper, manifest tamper, post-load corruption at read),
//! scope behaviour, and the journal chain. The protocol-level
//! gates (two-session proof over HTTP, the two-sided pinning
//! check) are `tests/remote_proof.py` + `remote_consumer.py`.

use std::path::{Path, PathBuf};

use gunsmith::Config;
use gunsmith::journal::{self, Entry, Journal};
use gunsmith::snapshot::{self, Scope, Snapshot};

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn skill(dir: &Path, name: &str, frontmatter: &str, extra: &[(&str, &str)]) {
    write(
        &dir.join(name).join("SKILL.md"),
        &format!("---\n{frontmatter}\n---\n\n# {name}\n\nBody of {name}.\n"),
    );
    for (rel, body) in extra {
        write(&dir.join(name).join(rel), body);
    }
}

/// A fixture HOME whose workspace/custom-skills corpus holds
/// an unlabelled skill, an sfw-labelled skill, and both nsfw
/// label shapes (top-level and metadata-nested).
fn fixture() -> (PathBuf, Config) {
    let home = std::env::temp_dir().join(format!(
        "gunsmith-remote-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let corpus = home.join("workspace").join("custom-skills");
    skill(
        &corpus,
        "skill-plain",
        "name: skill-plain\ndescription: Unlabelled fixture skill.",
        &[("references/guide.md", "guide body\n")],
    );
    skill(
        &corpus,
        "skill-sfw",
        "name: skill-sfw\ndescription: SFW fixture skill.\ncontent_label: sfw",
        &[],
    );
    skill(
        &corpus,
        "skill-nsfw-top",
        "name: skill-nsfw-top\ndescription: Top-level label.\ncontent_label: nsfw",
        &[],
    );
    skill(
        &corpus,
        "skill-nsfw-nested",
        "name: skill-nsfw-nested\ndescription: Nested label.\nmetadata:\n  content_label: nsfw",
        &[],
    );
    let cfg = Config {
        opt_root: home.join("opt"),
        manifest_path: home.join("MANIFEST.md"),
        mirror_roots: vec![home.join(".GH")],
        skills_roots: vec![corpus.clone()],
        catalogue_root: home.join("catalogue"),
        data_dir: home.join("data"),
        home: home.clone(),
    };
    (home, cfg)
}

#[test]
fn snapshot_label_gate_and_verification() {
    let (home, cfg) = fixture();
    let out = home.join("snapshots");
    let report = snapshot::build(&cfg, &out).expect("build");
    // The label gate withholds both nsfw shapes, by name.
    let withheld: Vec<&str> = report["withheld"]
        .as_array()
        .unwrap()
        .iter()
        .map(|w| w["name"].as_str().unwrap())
        .collect();
    assert_eq!(withheld, ["skill-nsfw-nested", "skill-nsfw-top"]);
    assert_eq!(report["skills"], 2);
    let id = report["snapshot_id"].as_str().unwrap().to_string();
    let dir = PathBuf::from(report["snapshot_dir"].as_str().unwrap());

    // Load verifies; the served set is the two allowed skills.
    let snap = Snapshot::load(&dir).expect("load");
    assert_eq!(snap.id, id);
    let names: Vec<&str> = snap.skills.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["skill-plain", "skill-sfw"]);

    // Scope: a client scoped to skill-sfw cannot see or get
    // skill-plain; unknown and out-of-scope are the same -32602.
    let scope = Scope::from_names(Some(&["skill-sfw".to_string()]));
    let listed = snap.list(&serde_json::json!({}), &scope).unwrap();
    let entries = listed["skills"].as_array().unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0]["uri"], "skill://skill-sfw/SKILL.md");
    let err = snap
        .get(
            &serde_json::json!({"uri": "skill://skill-plain/SKILL.md"}),
            &scope,
        )
        .unwrap_err();
    assert_eq!(err.code, -32602);

    // Reads round-trip through the stored bytes.
    let contents = snap
        .read("skill://skill-plain/references/guide.md", &Scope::All)
        .unwrap();
    match contents {
        rmcp::model::ResourceContents::TextResourceContents { text, .. } => {
            assert_eq!(text, "guide body\n");
        }
        other => panic!("expected text contents, got {other:?}"),
    }

    // Tamper with a stored file: load must refuse.
    let stored = dir.join("files/skill-plain/references/guide.md");
    std::fs::write(&stored, "forged body\n").unwrap();
    assert!(Snapshot::load(&dir).is_err(), "tampered file must fail load");

    // A clean rebuild to the same content address reuses the
    // verified directory; the corrupt one above was removed
    // first (a corrupt existing snapshot is a build error,
    // never a silent reuse).
    std::fs::remove_dir_all(&dir).unwrap();
    let report2 = snapshot::build(&cfg, &out).expect("rebuild");
    assert_eq!(report2["snapshot_id"], id);
    assert_eq!(report2["reused"], false);
    let report3 = snapshot::build(&cfg, &out).expect("reuse");
    assert_eq!(report3["reused"], true);
    // Tamper with the manifest: the digest must no longer
    // recompute, and load must refuse.
    let manifest_path = dir.join("manifest.json");
    let mut manifest: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&manifest_path).unwrap()).unwrap();
    manifest["skills"][0]["resources"][0]["size"] = serde_json::json!(999_999);
    std::fs::write(
        &manifest_path,
        serde_json::to_string_pretty(&manifest).unwrap(),
    )
    .unwrap();
    assert!(
        Snapshot::load(&dir).is_err(),
        "tampered manifest must fail load"
    );
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn journal_chain_round_trip() {
    let dir = std::env::temp_dir().join(format!(
        "gunsmith-remote-journal-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("journal.jsonl");
    let journal = Journal::open(&path).unwrap();
    for client in ["client-a", "unauthenticated"] {
        journal
            .append(Entry {
                client: client.to_string(),
                method: "skills/get".to_string(),
                uri: Some("skill://skill-plain/SKILL.md".to_string()),
                snapshot: Some("b".repeat(64)),
                bytes: Some(7),
                outcome: "ok".to_string(),
            })
            .unwrap();
    }
    drop(journal);
    let (count, _) = journal::verify_chain(&path).unwrap();
    assert_eq!(count, 2);
    // No credential-shaped material in the journal.
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(!text.contains("Bearer"));
    assert!(!text.contains("token"));
    let _ = std::fs::remove_dir_all(&dir);
}
