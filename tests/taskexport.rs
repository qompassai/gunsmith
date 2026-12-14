//! Integration tests for the cron-task census export
//! (`gunsmith::taskexport`): a fixture definition tree, the
//! export run over it, and the document's shape — entry
//! facts, verdicts, determinism under a pinned timestamp.

use std::path::{Path, PathBuf};

use gunsmith::taskexport::{TASK_CENSUS_TOOL, TASK_EXPORT_FORMAT, task_census_export};

fn fixture_root(tag: &str) -> PathBuf {
    let root =
        std::env::temp_dir().join(format!("gunsmith-taskexport-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    root
}

fn write_def(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

const ALPHA: &str = "---\nid: alpha\ntitle: Alpha task\nmode: task\nenabled: true\nschedule:\n  kind: weekly\n  timezone: America/Los_Angeles\n  dow: [Tue, Fri]\n  time: '09:30'\nowner: goal:alpha\n---\nBody.\n";

const BETA_NO_FRONTMATTER: &str = "Just a body, no frontmatter.\n";

const GAMMA_NO_TITLE: &str =
    "---\nid: gamma\nmode: task\nenabled: false\nschedule:\n  kind: daily\n  time: '06:00'\n---\n";

const DELTA_LABELLED: &str = "---\nid: delta\ntitle: Delta\nmode: task\nschedule:\n  kind: runonce\n  at: '2027-01-01T00:00:00Z'\nmetadata:\n  content_label: nsfw\n---\n";

const EPSILON_ID_MISMATCH: &str = "---\nid: not-epsilon\ntitle: Epsilon\nmode: task\nschedule:\n  kind: interval\n  every: 30m\n---\n";

fn build_fixture(root: &Path) {
    write_def(root, "daily/alpha__weekly@Tue.md", ALPHA);
    write_def(root, "runonce/beta.md", BETA_NO_FRONTMATTER);
    write_def(root, "daily/gamma__daily@06:00.md", GAMMA_NO_TITLE);
    write_def(
        root,
        "_archive/delta__runonce@x.md.1700000000",
        DELTA_LABELLED,
    );
    write_def(
        root,
        "minutely/epsilon__interval@30m.md",
        EPSILON_ID_MISMATCH,
    );
}

#[test]
fn export_carries_every_definition_with_its_verdict() {
    let root = fixture_root("census");
    let tree = root.join("tree");
    build_fixture(&tree);
    let out = root.join("export.json");
    let outcome = task_census_export(&tree, &out, "2026-12-14T00:00:00Z").unwrap();
    assert_eq!(outcome.entry_count, 5);
    // beta (no frontmatter) and epsilon (id mismatch) are malformed.
    assert_eq!(outcome.malformed_count, 2);
    assert!(outcome.source_snapshot_id.starts_with("sha256:"));
    assert_eq!(
        outcome.summary_line,
        format!(
            "export-cron-tasks: 5 task definitions censused (2 malformed), snapshot {}",
            outcome.source_snapshot_id
        )
    );

    let text = std::fs::read_to_string(&out).unwrap();
    let doc: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(doc["format"], TASK_EXPORT_FORMAT);
    assert_eq!(doc["snapshot"]["census_tool"], TASK_CENSUS_TOOL);
    assert_eq!(doc["snapshot"]["generated_at"], "2026-12-14T00:00:00Z");
    assert_eq!(
        doc["snapshot"]["source_snapshot_id"],
        outcome.source_snapshot_id
    );
    assert_eq!(doc["summary"]["task_count"], 5);

    let entries = doc["entries"].as_array().unwrap();
    let by_name = |name: &str| {
        entries
            .iter()
            .find(|e| e["name"] == name)
            .unwrap_or_else(|| panic!("entry {name} present"))
    };
    let alpha = by_name("alpha__weekly@Tue");
    assert_eq!(alpha["verify"]["verdict"], "well-formed");
    assert_eq!(alpha["census"]["schedule"]["dow"], "Tue, Fri");
    assert_eq!(alpha["census"]["schedule"]["time"], "09:30");
    assert_eq!(alpha["census"]["content_label"], "sfw");
    assert_eq!(alpha["census"]["label_source"], "home-default");
    assert_eq!(alpha["census"]["enabled"], true);

    let beta = by_name("beta");
    assert_eq!(beta["verify"]["verdict"], "malformed");
    assert_eq!(beta["census"]["issues"][0], "no frontmatter block");
    assert_eq!(beta["census"]["content_label"], serde_json::Value::Null);

    let gamma = by_name("gamma__daily@06:00");
    assert_eq!(gamma["verify"]["verdict"], "well-formed");
    assert_eq!(gamma["census"]["issues"][0], "frontmatter carries no title");
    assert_eq!(gamma["census"]["title"], serde_json::Value::Null);
    assert_eq!(gamma["census"]["enabled"], false);

    // The archive copy keeps its `.md.<epoch>` suffix in its
    // name; its explicit label rides through (the scope filter
    // is the adapter's, not the exporter's).
    let delta = by_name("delta__runonce@x.md.1700000000");
    assert_eq!(delta["verify"]["verdict"], "well-formed");
    assert_eq!(delta["census"]["content_label"], "nsfw");
    assert_eq!(delta["census"]["label_source"], "frontmatter");

    let epsilon = by_name("epsilon__interval@30m");
    assert_eq!(epsilon["verify"]["verdict"], "malformed");
    assert_eq!(
        epsilon["census"]["issues"][0],
        "frontmatter id 'not-epsilon' != filename stem 'epsilon'"
    );

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn export_is_byte_identical_across_runs_with_a_pinned_timestamp() {
    let root = fixture_root("determinism");
    let tree = root.join("tree");
    build_fixture(&tree);
    let out_a = root.join("a.json");
    let out_b = root.join("b.json");
    task_census_export(&tree, &out_a, "2026-12-14T00:00:00Z").unwrap();
    task_census_export(&tree, &out_b, "2026-12-14T00:00:00Z").unwrap();
    assert_eq!(
        std::fs::read(&out_a).unwrap(),
        std::fs::read(&out_b).unwrap()
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn export_fails_typed_on_a_missing_tree() {
    let root = fixture_root("missing");
    let out = root.join("export.json");
    let failure = task_census_export(&root.join("nope"), &out, "2026-12-14T00:00:00Z").unwrap_err();
    assert!(failure.message.ends_with("is not a directory"));
    let _ = std::fs::remove_dir_all(&root);
}
