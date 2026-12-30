//! Gate tests for the skillcompat integration
//! (`src/skillcompat.rs`): enrol refuses a skill that is
//! INCOMPATIBLE for any listed agent, a recorded disposition
//! covering the blocking (agent, rule) pairs admits it with
//! the cover stamped on the record, warnings are recorded,
//! and a missing checker fails closed for a new skill.
//!
//! All fixtures are INERT: skills are plain text plus a
//! marker file, and the checker is a test double keyed on
//! the marker — nothing scanned is ever executed. The
//! skillscan gate is passed as `Gate::off()` throughout:
//! these tests exercise the compat gate only.

use std::path::{Path, PathBuf};

use gunsmith::skillcompat::{Gate, Verdict};
use gunsmith::skillserve;
use gunsmith::skillstore::{self, TreeSkill};

fn temp_root(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "gunsmith-skillcompat-gate-{tag}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// The inert checker double: verdicts keyed on marker files
/// in the scanned directory (INCOMPATME → INCOMPATIBLE for
/// roo on NAME-FORM, exit 2; WARNME → COMPATIBLE with one
/// soft finding, exit 1; otherwise COMPATIBLE, exit 0),
/// emitting the real checker's `--json` shape.
fn fake_checker(base: &Path) -> PathBuf {
    let script = base.join("fake-skillcompat.sh");
    std::fs::write(
        &script,
        "#!/bin/sh\n\
         target=\"\"\n\
         prev=\"\"\n\
         for a in \"$@\"; do if [ \"$prev\" = \"check\" ]; then target=\"$a\"; fi; prev=\"$a\"; done\n\
         if [ -e \"$target/INCOMPATME\" ]; then echo '{\"verdict\":\"INCOMPATIBLE\",\"agents\":{\"roo\":{\"verdict\":\"INCOMPATIBLE\",\"findings\":[{\"rule\":\"NAME-FORM\",\"severity\":\"hard\",\"evidence\":\"inert fixture\"}]}},\"intersection\":{\"verdict\":\"COMPATIBLE\",\"findings\":[]}}'; exit 2; fi\n\
         if [ -e \"$target/WARNME\" ]; then echo '{\"verdict\":\"COMPATIBLE\",\"agents\":{\"openclaw\":{\"verdict\":\"COMPATIBLE\",\"findings\":[{\"rule\":\"DESC-FORMAT\",\"severity\":\"soft\",\"evidence\":\"inert fixture\"}]}},\"intersection\":{\"verdict\":\"COMPATIBLE\",\"findings\":[]}}'; exit 1; fi\n\
         echo '{\"verdict\":\"COMPATIBLE\",\"agents\":{},\"intersection\":{\"verdict\":\"COMPATIBLE\",\"findings\":[]}}'; exit 0\n",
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
    std::fs::write(
        dir.join("SKILL.md"),
        format!("---\nname: {name}\ndescription: gate fixture\n---\n# {name}\n"),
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

fn record_of(store: &serde_json::Value, name: &str) -> Option<serde_json::Value> {
    store["records"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["name"] == name)
        .cloned()
}

#[test]
fn enrol_refuses_incompatible_and_records_warnings() {
    let base = temp_root("enrol");
    let bin = fake_checker(&base);
    let gate = Gate::On {
        bin,
        dispositions: None,
    };
    let scan_off = gunsmith::skillscan::Gate::off();
    let root = base.join("corpus");
    std::fs::create_dir_all(&root).unwrap();
    let bad = write_skill(&root, "bad-name-skill", Some("INCOMPATME"));
    let warned = write_skill(&root, "warned-skill", Some("WARNME"));

    let mut store = skillstore::load_store(&base).unwrap();

    // INCOMPATIBLE for roo: refused by code, no record created.
    let err = skillstore::ingest_tree(
        &mut store,
        "hatch",
        &tree_of(&bad),
        "2026-12-30",
        &scan_off,
        &gate,
    )
    .unwrap_err();
    assert_eq!(err.code, "GUN-SKILLCOMPAT-BLOCK");
    assert!(err.message.contains("roo:NAME-FORM"), "{}", err.message);
    assert!(record_of(&store, "bad-name-skill").is_none());

    // COMPATIBLE with warnings: enrolled, stamp recorded.
    skillstore::ingest_tree(
        &mut store,
        "hatch",
        &tree_of(&warned),
        "2026-12-30",
        &scan_off,
        &gate,
    )
    .unwrap();
    let record = record_of(&store, "warned-skill").expect("warned skill enrolled");
    assert_eq!(record["skillcompat"]["verdict"], "COMPATIBLE-WITH-WARNINGS");
    assert_eq!(record["skillcompat"]["warnings"], 1);
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn disposition_covering_the_block_admits_the_skill() {
    let base = temp_root("disp");
    let bin = fake_checker(&base);
    let disp = base.join("dispositions.json");
    std::fs::write(
        &disp,
        "[{\"skill\":\"bad-name-skill\",\"agents\":[\"roo\"],\"rules\":[\"NAME-FORM\"]}]",
    )
    .unwrap();
    let gate = Gate::On {
        bin,
        dispositions: Some(disp),
    };
    let scan_off = gunsmith::skillscan::Gate::off();
    let root = base.join("corpus");
    std::fs::create_dir_all(&root).unwrap();
    let bad = write_skill(&root, "bad-name-skill", Some("INCOMPATME"));
    let mut store = skillstore::load_store(&base).unwrap();
    skillstore::ingest_tree(
        &mut store,
        "hatch",
        &tree_of(&bad),
        "2026-12-30",
        &scan_off,
        &gate,
    )
    .unwrap();
    let record = record_of(&store, "bad-name-skill").expect("covered skill enrolled");
    assert_eq!(record["skillcompat"]["verdict"], "INCOMPATIBLE");
    assert_eq!(record["skillcompat"]["covered_by_disposition"], true);
    assert_eq!(record["skillcompat"]["hard"][0]["agent"], "roo");
    assert_eq!(record["skillcompat"]["hard"][0]["rule"], "NAME-FORM");
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn enrol_fails_closed_when_checker_missing() {
    let base = temp_root("missing");
    let gate = Gate::On {
        bin: PathBuf::from("/nonexistent/skillcompat"),
        dispositions: None,
    };
    let scan_off = gunsmith::skillscan::Gate::off();
    let root = base.join("corpus");
    std::fs::create_dir_all(&root).unwrap();
    let clean = write_skill(&root, "clean-skill", None);
    let mut store = skillstore::load_store(&base).unwrap();
    let err = skillstore::ingest_tree(
        &mut store,
        "hatch",
        &tree_of(&clean),
        "2026-12-30",
        &scan_off,
        &gate,
    )
    .unwrap_err();
    assert_eq!(err.code, "GUN-SKILLCOMPAT-UNAVAILABLE");
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn gate_verdicts_from_the_double() {
    let base = temp_root("verdicts");
    let bin = fake_checker(&base);
    let gate = Gate::On {
        bin,
        dispositions: None,
    };
    let root = base.join("corpus");
    std::fs::create_dir_all(&root).unwrap();
    let bad = write_skill(&root, "bad-name-skill", Some("INCOMPATME"));
    let check = gate.check(&bad, "bad-name-skill").unwrap();
    assert_eq!(check.verdict, Verdict::Incompatible);
    assert!(check.blocked());
    let _ = std::fs::remove_dir_all(&base);
}
