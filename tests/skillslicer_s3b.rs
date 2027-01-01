//! Step-3B advisory stamp controls (SkillSlicer): the
//! deterministic gate keeps sole refusal authority — an
//! advisory level never moves an enrol or serve outcome.
//!
//! Fixtures are INERT TEXT: plain SKILL.md files plus marker
//! files, and stub checker scripts that answer `check` with a
//! canned verdict and `assess` with a canned step-3A artefact
//! (level keyed on ASSESS-<LEVEL> markers). Nothing scanned is
//! ever executed. The controls, per the lane brief:
//! (a) critical-still-enrolled, (b) block-still-refused,
//! (c) legacy control (checker without `assess`, and no model
//! configured — no stamp, no hold, no artefact),
//! (d) assess-failure control (non-zero exit, then garbage —
//! no stamp, enrol proceeds on the gate alone),
//! (e) serve control (an advisory hold line exists; the skill
//! still serves).
//!
//! All scenarios run inside ONE test so the process-wide
//! settings env vars (GUNSMITH_DATA_DIR /
//! GUNSMITH_SKILLSCAN_ASSESS_MODEL / GUNSMITH_SKILLSCAN_BIN)
//! are set sequentially, never raced by a sibling test in
//! this file. Other test files are separate processes.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use gunsmith::Config;
use gunsmith::skillscan::Gate;
use gunsmith::skillserve;
use gunsmith::skillstore::{self, TreeSkill};

fn write_stub(base: &Path, name: &str, legacy: bool) -> PathBuf {
    let assess = if legacy {
        "echo 'error: unknown verb: assess' >&2; exit 1\n"
    } else {
        "if [ -e \"$target/ASSESS-FAIL\" ]; then echo 'stub assess boom' >&2; exit 1; fi\n\
         if [ -e \"$target/ASSESS-GARBAGE\" ]; then echo 'this is not json'; exit 0; fi\n\
         level=none\n\
         if [ -e \"$target/ASSESS-HIGH\" ]; then level=high; fi\n\
         if [ -e \"$target/ASSESS-CRITICAL\" ]; then level=critical; fi\n\
         printf '{\"target\":\"%s\",\"model\":\"%s\",\"advisory\":true,\"deterministic_reference\":{\"verdict\":\"FINDINGS\",\"score\":50,\"source\":\"check (stub)\"},\"dropped_nonverbatim\":0,\"extractions\":[],\"assessment\":{\"findings\":[],\"level\":\"%s\"}}' \"$target\" \"$model\" \"$level\"\n\
         exit 0\n"
    };
    let script = base.join(name);
    std::fs::write(
        &script,
        format!(
            "#!/bin/sh\n\
             verb=\"\"; target=\"\"; model=\"\"; prev=\"\"\n\
             for a in \"$@\"; do\n\
               if [ \"$prev\" = \"--model\" ]; then model=\"$a\"; fi\n\
               if [ -z \"$verb\" ] && {{ [ \"$a\" = \"check\" ] || [ \"$a\" = \"assess\" ]; }}; then verb=\"$a\"; prev=\"$a\"; continue; fi\n\
               if [ -n \"$verb\" ] && [ \"$prev\" = \"$verb\" ] && [ -z \"$target\" ]; then target=\"$a\"; fi\n\
               prev=\"$a\"\n\
             done\n\
             if [ \"$verb\" = \"assess\" ]; then {assess} fi\n\
             if [ -e \"$target/BLOCKME\" ]; then echo '{{\"verdict\":\"BLOCK\",\"score\":999,\"findings\":[]}}'; exit 2; fi\n\
             if [ -e \"$target/WARNME\" ]; then echo '{{\"verdict\":\"FINDINGS\",\"score\":50,\"findings\":[]}}'; exit 1; fi\n\
             echo '{{\"verdict\":\"CLEAN\",\"score\":0,\"findings\":[]}}'; exit 0\n"
        ),
    )
    .unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    script
}

fn write_skill(root: &Path, name: &str, markers: &[&str]) -> PathBuf {
    let dir = root.join(name);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("SKILL.md"),
        format!("---\nname: {name}\ndescription: s3b fixture\n---\n# {name}\n"),
    )
    .unwrap();
    for m in markers {
        std::fs::write(dir.join(m), "inert\n").unwrap();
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

fn record_of(store: &Value, name: &str) -> Value {
    store["records"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["name"] == name)
        .unwrap_or_else(|| panic!("{name} enrolled"))
        .clone()
}

fn holds_lines(data: &Path) -> Vec<String> {
    match std::fs::read_to_string(data.join("skillscan-holds.jsonl")) {
        Ok(text) => text.lines().map(str::to_string).collect(),
        Err(_) => Vec::new(),
    }
}

fn artefact_count(data: &Path) -> usize {
    match std::fs::read_dir(data.join("slice-assessments")) {
        Ok(entries) => entries.count(),
        Err(_) => 0,
    }
}

/// The legacy scenario, shared by the in-suite control (c)
/// and the cross-tree byte-identity run: with
/// S3B_SCENARIO_OUT set, a second test below runs ONLY this
/// scenario against a fixed path and writes the serialized
/// store there, so the same scenario can be run on the
/// pre-change tree and the outputs diffed byte-for-byte.
fn legacy_scenario(base: &Path) -> Value {
    let bin = write_stub(base, "legacy-skillscan.sh", true);
    let gate = Gate::On { bin, intel: None };
    let root = base.join("corpus");
    std::fs::create_dir_all(&root).unwrap();
    let clean = write_skill(&root, "clean-skill", &[]);
    let mut store = skillstore::load_store(base).unwrap();
    skillstore::ingest_tree(
        &mut store,
        "hatch",
        &tree_of(&clean),
        "2027-01-01",
        &gate,
        &gunsmith::skillcompat::Gate::off(),
    )
    .unwrap();
    store
}

#[test]
fn legacy_scenario_byte_identity_probe() {
    let Ok(out_path) = std::env::var("S3B_SCENARIO_OUT") else {
        return;
    };
    // SAFETY: this probe is only run standalone with the env
    // var set; it removes the model setting so the wiring is
    // inactive exactly as on the pre-change tree.
    unsafe {
        std::env::remove_var("GUNSMITH_SKILLSCAN_ASSESS_MODEL");
    }
    let base = PathBuf::from("/tmp/s3b-legacy-scenario");
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let store = legacy_scenario(&base);
    std::fs::write(&out_path, serde_json::to_string(&store).unwrap()).unwrap();
}

#[test]
fn advisory_stamp_controls() {
    let base = std::env::temp_dir().join(format!("gunsmith-s3b-controls-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let data = base.join("data");
    std::fs::create_dir_all(&data).unwrap();
    let stub = write_stub(&base, "stub-skillscan.sh", false);
    let legacy = write_stub(&base, "legacy-skillscan.sh", true);
    let root = base.join("corpus");
    std::fs::create_dir_all(&root).unwrap();

    // SAFETY: sequential scenarios in this one test only;
    // the values are this file's own fixture paths.
    unsafe {
        std::env::set_var("GUNSMITH_DATA_DIR", &data);
        std::env::set_var("GUNSMITH_SKILLSCAN_ASSESS_MODEL", "stub-model");
        std::env::set_var("GUNSMITH_SKILLSCAN_BIN", &stub);
    }
    let gate = Gate::On {
        bin: stub.clone(),
        intel: None,
    };
    let mut store = skillstore::load_store(&base).unwrap();

    // (a) critical-still-enrolled (F1): FINDINGS gate +
    // advisory critical → enrol succeeds, stamp present,
    // exactly one advisory hold line appended.
    let crit = write_skill(&root, "crit-skill", &["WARNME", "ASSESS-CRITICAL"]);
    skillstore::ingest_tree(
        &mut store,
        "hatch",
        &tree_of(&crit),
        "2027-01-01",
        &gate,
        &gunsmith::skillcompat::Gate::off(),
    )
    .unwrap();
    let record = record_of(&store, "crit-skill");
    assert_eq!(record["skillscan"]["verdict"], "FINDINGS");
    let stamp = &record["slice-assessment"];
    assert_eq!(stamp["level"], "critical", "{record}");
    assert_eq!(stamp["model"], "stub-model");
    assert_eq!(stamp["dropped_nonverbatim"], 0);
    assert!(stamp["digest"].as_str().unwrap().starts_with("sha256:"));
    let retained = data.join(stamp["artefact"].as_str().unwrap());
    let artefact: Value =
        serde_json::from_str(&std::fs::read_to_string(&retained).unwrap()).unwrap();
    assert_eq!(artefact["assessment"]["level"], "critical");
    assert_eq!(artefact["advisory"], true);
    let holds = holds_lines(&data);
    assert_eq!(holds.len(), 1, "{holds:?}");
    let line: Value = serde_json::from_str(&holds[0]).unwrap();
    assert_eq!(line["kind"], "advisory-assessment");
    assert_eq!(line["skill"], "crit-skill");
    assert_eq!(line["level"], "critical");
    assert_eq!(line["digest"], stamp["digest"]);

    // (b) block-still-refused (F1): BLOCK gate + advisory
    // none → the existing refusal, no record, no stamp, no
    // new hold line, no new artefact.
    let blocked = write_skill(&root, "blocked-skill", &["BLOCKME"]);
    let err = skillstore::ingest_tree(
        &mut store,
        "hatch",
        &tree_of(&blocked),
        "2027-01-01",
        &gate,
        &gunsmith::skillcompat::Gate::off(),
    )
    .unwrap_err();
    assert_eq!(err.code, "GUN-SKILLSCAN-BLOCK");
    assert!(
        store["records"]
            .as_array()
            .unwrap()
            .iter()
            .all(|r| r["name"] != "blocked-skill")
    );
    assert_eq!(holds_lines(&data).len(), 1);
    assert_eq!(artefact_count(&data), 1);

    // (d) assess-failure control (F4): assess exits non-zero,
    // then emits garbage → no stamp, no hold line, enrol
    // proceeds on the deterministic gate alone.
    for (name, marker) in [
        ("boom-skill", "ASSESS-FAIL"),
        ("junk-skill", "ASSESS-GARBAGE"),
    ] {
        let dir = write_skill(&root, name, &[marker]);
        skillstore::ingest_tree(
            &mut store,
            "hatch",
            &tree_of(&dir),
            "2027-01-01",
            &gate,
            &gunsmith::skillcompat::Gate::off(),
        )
        .unwrap();
        let record = record_of(&store, name);
        assert_eq!(record["skillscan"]["verdict"], "CLEAN", "{record}");
        assert!(record.get("slice-assessment").is_none(), "{record}");
    }
    assert_eq!(holds_lines(&data).len(), 1);
    assert_eq!(artefact_count(&data), 1);

    // (c) legacy control (F3): a checker with no `assess`
    // verb, model still configured → enrol succeeds with no
    // stamp; and with no model configured (assess-capable
    // checker) → likewise no stamp. Neither writes a hold
    // line or an artefact.
    let legacy_gate = Gate::On {
        bin: legacy,
        intel: None,
    };
    let plain = write_skill(&root, "plain-skill", &[]);
    skillstore::ingest_tree(
        &mut store,
        "hatch",
        &tree_of(&plain),
        "2027-01-01",
        &legacy_gate,
        &gunsmith::skillcompat::Gate::off(),
    )
    .unwrap();
    let record = record_of(&store, "plain-skill");
    assert_eq!(record["skillscan"]["verdict"], "CLEAN");
    assert!(record.get("slice-assessment").is_none(), "{record}");
    unsafe {
        std::env::remove_var("GUNSMITH_SKILLSCAN_ASSESS_MODEL");
    }
    let plain2 = write_skill(&root, "plain2-skill", &[]);
    skillstore::ingest_tree(
        &mut store,
        "hatch",
        &tree_of(&plain2),
        "2027-01-01",
        &gate,
        &gunsmith::skillcompat::Gate::off(),
    )
    .unwrap();
    let record = record_of(&store, "plain2-skill");
    assert!(record.get("slice-assessment").is_none(), "{record}");
    assert_eq!(holds_lines(&data).len(), 1);
    assert_eq!(artefact_count(&data), 1);
    unsafe {
        std::env::set_var("GUNSMITH_SKILLSCAN_ASSESS_MODEL", "stub-model");
    }

    // (e) serve control (F2): the advisory hold line exists
    // in the data dir; the serve path (live scan only) still
    // serves crit-skill, whose gate verdict is FINDINGS.
    let cfg = Config {
        opt_root: base.join("opt"),
        manifest_path: base.join("MANIFEST.md"),
        mirror_roots: vec![base.join("mirrors")],
        skills_roots: vec![root.clone()],
        catalogue_root: base.join("wannier"),
        data_dir: data.clone(),
        home: base.clone(),
    };
    std::fs::create_dir_all(cfg.opt_root.clone()).unwrap();
    let listed = skillserve::list(&cfg, &json!({})).unwrap();
    let uris: Vec<&str> = listed["skills"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|s| s["uri"].as_str())
        .collect();
    assert!(
        uris.iter().any(|u| u.contains("crit-skill")),
        "advisory-held skill must still serve: {listed}"
    );
    // The serve run added no advisory line. (It did append
    // a deterministic BLOCK hold for blocked-skill, whose
    // live serve verdict is BLOCK — the serve path's
    // pre-existing behaviour, unchanged by this wiring.)
    let holds = holds_lines(&data);
    let advisory: Vec<&String> = holds
        .iter()
        .filter(|l| l.contains("\"kind\":\"advisory-assessment\""))
        .collect();
    assert_eq!(advisory.len(), 1, "{holds:?}");
    assert!(advisory[0].contains("crit-skill"), "{holds:?}");
    let _ = std::fs::remove_dir_all(&base);
}
