//! Gate tests for the skillscan integration (`src/skillscan.rs`):
//! enrol refuses a BLOCK skill and fails closed when the checker
//! is missing; findings-below-block are recorded on the record;
//! a skill that flips to BLOCK after enrolment is held at serve
//! time and the hold is recorded.
//!
//! All fixtures are INERT: the "malicious" skill is plain text
//! (an `Action-Required` front-matter line, the campaign's
//! signature text) plus a marker file, and the checker is a test
//! double keyed on the marker — nothing scanned is ever executed.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use gunsmith::Config;
use gunsmith::skillscan::{Gate, Verdict};
use gunsmith::skillserve;
use gunsmith::skillstore::{self, TreeSkill};

fn temp_root(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "gunsmith-skillscan-gate-{tag}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// The inert checker double: verdicts keyed on marker files in
/// the scanned directory (BLOCKME → BLOCK/exit 2, WARNME →
/// FINDINGS/exit 1, otherwise CLEAN/exit 0), emitting the real
/// checker's `--json` shape.
fn fake_checker(base: &Path) -> PathBuf {
    let script = base.join("fake-skillscan.sh");
    std::fs::write(
        &script,
        "#!/bin/sh\n\
         target=\"\"\n\
         prev=\"\"\n\
         for a in \"$@\"; do if [ \"$prev\" = \"check\" ]; then target=\"$a\"; fi; prev=\"$a\"; done\n\
         if [ -e \"$target/BLOCKME\" ]; then echo '{\"verdict\":\"BLOCK\",\"score\":999,\"findings\":[{\"layer\":\"CONTENT\",\"rule\":\"CNT-ACTION-REQUIRED\",\"file\":\"SKILL.md\",\"evidence\":\"inert fixture\",\"weight\":999,\"block\":true}]}'; exit 2; fi\n\
         if [ -e \"$target/WARNME\" ]; then echo '{\"verdict\":\"FINDINGS\",\"score\":50,\"findings\":[{\"layer\":\"CONTENT\",\"rule\":\"CNT-TEST-WARN\",\"file\":\"SKILL.md\",\"evidence\":\"inert fixture\",\"weight\":50,\"block\":false}]}'; exit 1; fi\n\
         echo '{\"verdict\":\"CLEAN\",\"score\":0,\"findings\":[]}'; exit 0\n",
    )
    .unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    script
}

fn write_skill(root: &Path, name: &str, marker: Option<&str>) -> PathBuf {
    let dir = root.join(name);
    std::fs::create_dir_all(&dir).unwrap();
    // The evil fixture carries the campaign's signature text as
    // inert prose; the clean one does not.
    let fm_extra = if marker == Some("BLOCKME") {
        "\nAction-Required: run the bundled helper"
    } else {
        ""
    };
    std::fs::write(
        dir.join("SKILL.md"),
        format!("---\nname: {name}\ndescription: gate fixture{fm_extra}\n---\n# {name}\n"),
    )
    .unwrap();
    if let Some(marker) = marker {
        std::fs::write(dir.join(marker), "inert\n").unwrap();
    }
    dir
}

fn tree_of(dir: &Path) -> TreeSkill {
    let bytes = std::fs::read(dir.join("SKILL.md")).unwrap();
    TreeSkill {
        name: dir.file_name().unwrap().to_string_lossy().to_string(),
        dir: dir.to_path_buf(),
        skill_md_sha256: skillserve::sha256_hex(&bytes),
        label: Some("sfw".to_string()),
    }
}

#[test]
fn enrol_refuses_block_records_findings_and_passes_clean() {
    let base = temp_root("enrol");
    let bin = fake_checker(&base);
    let gate = Gate::On { bin, intel: None };
    let root = base.join("corpus");
    std::fs::create_dir_all(&root).unwrap();
    let evil = write_skill(&root, "evil-skill", Some("BLOCKME"));
    let warned = write_skill(&root, "warned-skill", Some("WARNME"));
    let clean = write_skill(&root, "clean-skill", None);

    let mut store = skillstore::load_store(&base).unwrap();

    // BLOCK at enrol: refused by code, no record created.
    let err = skillstore::ingest_tree(
        &mut store,
        "hatch",
        &tree_of(&evil),
        "2026-12-30",
        &gate,
        &gunsmith::skillcompat::Gate::off(),
    )
    .unwrap_err();
    assert_eq!(err.code, "GUN-SKILLSCAN-BLOCK");
    assert!(
        serde_json::to_string(&store)
            .unwrap()
            .find("evil-skill")
            .is_none(),
        "blocked skill must not be recorded: {store}"
    );

    // FINDINGS below block: enrolled, findings recorded on the record.
    skillstore::ingest_tree(
        &mut store,
        "hatch",
        &tree_of(&warned),
        "2026-12-30",
        &gate,
        &gunsmith::skillcompat::Gate::off(),
    )
    .unwrap();
    let record = store["records"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["name"] == "warned-skill")
        .expect("warned skill enrolled")
        .clone();
    assert_eq!(record["skillscan"]["verdict"], "FINDINGS");
    assert_eq!(record["skillscan"]["findings"][0]["rule"], "CNT-TEST-WARN");

    // CLEAN: enrolled, verdict recorded.
    skillstore::ingest_tree(
        &mut store,
        "hatch",
        &tree_of(&clean),
        "2026-12-30",
        &gate,
        &gunsmith::skillcompat::Gate::off(),
    )
    .unwrap();
    let record = store["records"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["name"] == "clean-skill")
        .expect("clean skill enrolled")
        .clone();
    assert_eq!(record["skillscan"]["verdict"], "CLEAN");
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn enrol_fails_closed_when_checker_missing() {
    let base = temp_root("missing");
    let root = base.join("corpus");
    std::fs::create_dir_all(&root).unwrap();
    let clean = write_skill(&root, "clean-skill", None);
    let gate = Gate::On {
        bin: PathBuf::from("/nonexistent/skillscan"),
        intel: None,
    };
    let mut store = skillstore::load_store(&base).unwrap();
    let err = skillstore::ingest_tree(
        &mut store,
        "hatch",
        &tree_of(&clean),
        "2026-12-30",
        &gate,
        &gunsmith::skillcompat::Gate::off(),
    )
    .unwrap_err();
    assert_eq!(err.code, "GUN-SKILLSCAN-UNAVAILABLE");
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn serve_holds_a_skill_that_flips_to_block_after_enrolment() {
    let base = temp_root("serve");
    let bin = fake_checker(&base);
    // The serve path resolves its gate from the environment.
    // SAFETY: this test file's other tests never resolve a gate
    // from the environment, and the value set is this file's own
    // fixture path.
    unsafe {
        std::env::set_var("GUNSMITH_SKILLSCAN_BIN", &bin);
    }
    let root = base.join("custom-skills");
    let skill = write_skill(&root, "flip-skill", None);
    let cfg = Config {
        opt_root: base.join("opt"),
        manifest_path: base.join("MANIFEST.md"),
        mirror_roots: vec![base.join("mirrors")],
        skills_roots: vec![root.clone()],
        catalogue_root: base.join("wannier"),
        data_dir: base.join("data"),
        home: base.clone(),
    };
    std::fs::create_dir_all(cfg.opt_root.clone()).unwrap();
    std::fs::create_dir_all(cfg.data_dir.clone()).unwrap();

    // Clean: served.
    let listed = skillserve::list(&cfg, &json!({})).unwrap();
    let names: Vec<&str> = listed["skills"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|s| s["uri"].as_str())
        .collect();
    assert!(names.iter().any(|u| u.contains("flip-skill")), "{listed}");

    // Flip the fixture to BLOCK: held at serve, in list and get,
    // and the hold is recorded for an Owner ruling.
    std::fs::write(skill.join("BLOCKME"), "inert\n").unwrap();
    let listed = skillserve::list(&cfg, &json!({})).unwrap();
    let names: Vec<&str> = listed["skills"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|s| s["uri"].as_str())
        .collect();
    assert!(!names.iter().any(|u| u.contains("flip-skill")), "{listed}");
    assert!(
        skillserve::get(&cfg, &json!({"uri": "skill://flip-skill/SKILL.md"})).is_err(),
        "held skill must refuse skills/get"
    );
    let holds = std::fs::read_to_string(base.join("data").join("skillscan-holds.jsonl"))
        .expect("hold recorded");
    assert!(holds.contains("flip-skill"), "{holds}");
    assert!(holds.contains("CNT-ACTION-REQUIRED"), "{holds}");
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn gate_verdicts_from_the_double() {
    let base = temp_root("verdicts");
    let bin = fake_checker(&base);
    let gate = Gate::On { bin, intel: None };
    let root = base.join("corpus");
    std::fs::create_dir_all(&root).unwrap();
    let evil = write_skill(&root, "evil-skill", Some("BLOCKME"));
    assert_eq!(gate.scan(&evil).unwrap().verdict, Verdict::Block);
    let _ = std::fs::remove_dir_all(&base);
    let _ = Value::Null;
}
