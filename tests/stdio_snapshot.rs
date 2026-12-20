//! Resolution gates for the stdio face's serving snapshot
//! ([`gunsmith::snapshot::serving_snapshot`]): the explicit
//! directory form (the parity contract — a stdio session and
//! a remote session pointed at the same directory serve the
//! same snapshot), the build-at-first-use default, and the
//! fail-closed refusal of a tampered snapshot. The protocol
//! level two-face proof is `tests/stdio_parity_proof.py`.

use std::path::{Path, PathBuf};

use gunsmith::Config;
use gunsmith::snapshot::{self, Scope, Snapshot};

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn fixture() -> (PathBuf, Config) {
    let home = std::env::temp_dir().join(format!(
        "gunsmith-stdio-snapshot-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let corpus = home.join("workspace").join("custom-skills");
    write(
        &corpus.join("skill-plain").join("SKILL.md"),
        "---\nname: skill-plain\ndescription: Unlabelled fixture skill.\n---\n\n# skill-plain\n",
    );
    write(
        &corpus.join("skill-nsfw").join("SKILL.md"),
        "---\nname: skill-nsfw\ndescription: Labelled.\ncontent_label: nsfw\n---\n\n# skill-nsfw\n",
    );
    let cfg = Config {
        opt_root: home.join("opt"),
        manifest_path: home.join("MANIFEST.md"),
        mirror_roots: vec![home.join(".GH")],
        skills_roots: vec![corpus],
        catalogue_root: home.join("catalogue"),
        data_dir: home.join("data"),
        home: home.clone(),
    };
    (home, cfg)
}

#[test]
fn explicit_snapshot_dir_is_served_verbatim() {
    let (home, cfg) = fixture();
    let out = home.join("snapshots");
    let report = snapshot::build(&cfg, &out).expect("build");
    let dir = PathBuf::from(report["snapshot_dir"].as_str().unwrap());

    let served = snapshot::serving_snapshot(&cfg, Some(&dir)).expect("resolve explicit");
    assert_eq!(served.id, report["snapshot_id"].as_str().unwrap());
    // The label gate is part of the snapshot, so it binds the
    // stdio face identically: the nsfw skill is unknown here.
    let err = served
        .get(
            &serde_json::json!({"uri": "skill://skill-nsfw/SKILL.md"}),
            &Scope::All,
        )
        .unwrap_err();
    assert_eq!(err.code, -32602);
    let listed = served.list(&serde_json::json!({}), &Scope::All).unwrap();
    assert_eq!(listed["snapshot"], report["snapshot_id"]);
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn default_resolution_builds_under_the_data_dir() {
    let (home, cfg) = fixture();
    let served = snapshot::serving_snapshot(&cfg, None).expect("resolve default");
    assert_eq!(served.dir, cfg.data_dir.join("snapshots").join(&served.id));
    assert_eq!(served.skills.len(), 1, "label gate applied at build");
    assert_eq!(served.skills[0].name, "skill-plain");
    // A second resolution reuses the verified directory and
    // serves the identical snapshot.
    let again = snapshot::serving_snapshot(&cfg, None).expect("resolve again");
    assert_eq!(again.id, served.id);
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn tampered_snapshot_is_refused_not_served() {
    let (home, cfg) = fixture();
    let out = home.join("snapshots");
    let report = snapshot::build(&cfg, &out).expect("build");
    let dir = PathBuf::from(report["snapshot_dir"].as_str().unwrap());
    // Forge a stored body after the build: load verification
    // must refuse the whole snapshot.
    let stored = dir.join("files/skill-plain/SKILL.md");
    std::fs::write(&stored, "forged\n").unwrap();
    assert!(Snapshot::load(&dir).is_err());
    assert!(snapshot::serving_snapshot(&cfg, Some(&dir)).is_err());
    let _ = std::fs::remove_dir_all(&home);
}
