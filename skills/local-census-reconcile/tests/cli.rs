//! Test suite for the Rust census-reconcile port — mirrors the
//! Python suite test-for-test (5 validation / 5 adversarial),
//! driving the built binary, with the fixture self-guard checked
//! against the library manifest.

use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use census_reconcile::make_fixture;

const CORRECT_COUNTER: &str = "\
import os, sys
n = 0
for _dirpath, _dirnames, filenames in os.walk(sys.argv[1]):
    n += len(filenames)
print(n)
";

const NAIVE_WORD_SPLIT_COUNTER: &str = "\
#!/bin/sh
n=0
for f in $(find \"$1\" -type f); do
  if [ -f \"$f\" ]; then n=$((n+1)); fi
done
echo $n
";

const LINE_DROP_COUNTER: &str = "\
import os, subprocess, sys
out = subprocess.run([\"find\", sys.argv[1], \"-type\", \"f\"],
                     capture_output=True).stdout
n = 0
for line in out.split(b\"\\n\"):
    if line and os.path.isfile(line.decode(\"utf-8\", \"surrogateescape\")):
        n += 1
print(n)
";

struct Fixture {
    tmp: PathBuf,
    root: PathBuf,
    expected: i64,
}

fn run_driver(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_census-reconcile"))
        .args(args)
        .output()
        .expect("run driver")
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn setup(tag: &str) -> Fixture {
    let tmp = std::env::temp_dir().join(format!(
        "census-reconcile-test-{}-{tag}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).expect("create tmp");
    let root = tmp.join("fixture");
    let proc = run_driver(&["make-fixture", root.to_str().unwrap()]);
    assert!(
        proc.status.success(),
        "make-fixture failed: {}",
        stdout(&proc)
    );
    let text = stdout(&proc);
    let marker = "\"expected_count\": ";
    let start = text.find(marker).expect("expected_count in manifest") + marker.len();
    let digits: String = text[start..]
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    let expected: i64 = digits.parse().expect("parse expected_count");
    Fixture {
        tmp,
        root,
        expected,
    }
}

fn write_script(fixture: &Fixture, name: &str, body: &str) -> PathBuf {
    let path = fixture.tmp.join(name);
    fs::write(&path, body).expect("write script");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("chmod script");
    }
    path
}

fn touch(path: &Path) {
    fs::create_dir_all(path.parent().expect("parent")).expect("mkdirs");
    fs::write(path, "x\n").expect("write file");
}

// ---------------------------------------------------------- validation

#[test]
fn count_matches_planted_ground_truth() {
    let fixture = setup("count");
    let proc = run_driver(&["count", fixture.root.to_str().unwrap()]);
    assert!(proc.status.success());
    assert_eq!(
        stdout(&proc).trim().parse::<i64>().unwrap(),
        fixture.expected
    );
}

#[test]
fn reconcile_agree_with_correct_count() {
    let fixture = setup("agree-count");
    let proc = run_driver(&[
        "reconcile",
        fixture.root.to_str().unwrap(),
        "--count",
        &fixture.expected.to_string(),
    ]);
    assert!(proc.status.success(), "{}", stdout(&proc));
    assert!(stdout(&proc).contains("verdict=AGREE"));
}

#[test]
fn reconcile_agree_with_correct_cmd() {
    let fixture = setup("agree-cmd");
    let script = write_script(&fixture, "correct_counter.py", CORRECT_COUNTER);
    let proc = run_driver(&[
        "reconcile",
        fixture.root.to_str().unwrap(),
        "--cmd",
        "python3",
        script.to_str().unwrap(),
        fixture.root.to_str().unwrap(),
    ]);
    assert!(proc.status.success(), "{}", stdout(&proc));
    assert!(stdout(&proc).contains("verdict=AGREE"));
}

#[test]
fn plain_tree_counts_exactly() {
    let fixture = setup("plain");
    let plain = fixture.tmp.join("plain");
    for rel in ["a.txt", "b.txt", "sub/c.txt", "sub/deep/d.txt"] {
        touch(&plain.join(rel));
    }
    let proc = run_driver(&["count", plain.to_str().unwrap()]);
    assert!(proc.status.success());
    assert_eq!(stdout(&proc).trim(), "4");
    let proc = run_driver(&["reconcile", plain.to_str().unwrap(), "--count", "4"]);
    assert!(proc.status.success());
    assert!(stdout(&proc).contains("verdict=AGREE"));
}

#[test]
fn empty_tree_agrees_on_zero() {
    let fixture = setup("empty");
    let empty = fixture.tmp.join("empty");
    fs::create_dir_all(&empty).expect("mkdir empty");
    let proc = run_driver(&["reconcile", empty.to_str().unwrap(), "--count", "0"]);
    assert!(proc.status.success());
    assert!(stdout(&proc).contains("verdict=AGREE"));
}

// --------------------------------------------------------- adversarial

#[test]
fn word_splitting_counter_undercounts_and_is_flagged() {
    // Reproduction of the 2026-12-08 spina incident shape.
    let fixture = setup("word-split");
    let script = write_script(&fixture, "naive.sh", NAIVE_WORD_SPLIT_COUNTER);
    let naive = Command::new("sh")
        .args([script.to_str().unwrap(), fixture.root.to_str().unwrap()])
        .output()
        .expect("run naive counter");
    assert!(naive.status.success());
    let naive_count: i64 = stdout(&naive).trim().parse().expect("naive count");
    assert!(naive_count < fixture.expected);
    let proc = run_driver(&[
        "reconcile",
        fixture.root.to_str().unwrap(),
        "--cmd",
        "sh",
        script.to_str().unwrap(),
        fixture.root.to_str().unwrap(),
    ]);
    assert_eq!(proc.status.code(), Some(1), "{}", stdout(&proc));
    let text = stdout(&proc);
    assert!(text.contains("verdict=DISAGREE"));
    assert!(text.contains(&format!("external={naive_count}")));
    assert!(text.contains(&format!("independent={}", fixture.expected)));
}

#[test]
fn line_reader_dropping_newline_name_is_caught() {
    let fixture = setup("line-drop");
    let script = write_script(&fixture, "line_drop.py", LINE_DROP_COUNTER);
    let proc = run_driver(&[
        "reconcile",
        fixture.root.to_str().unwrap(),
        "--cmd",
        "python3",
        script.to_str().unwrap(),
        fixture.root.to_str().unwrap(),
    ]);
    assert_eq!(proc.status.code(), Some(1), "{}", stdout(&proc));
    let text = stdout(&proc);
    assert!(text.contains("verdict=DISAGREE"));
    assert!(text.contains(&format!("external={}", fixture.expected - 1)));
}

#[test]
fn wrong_external_count_disagrees() {
    let fixture = setup("wrong-count");
    let wrong = (fixture.expected + 1).to_string();
    let proc = run_driver(&[
        "reconcile",
        fixture.root.to_str().unwrap(),
        "--count",
        &wrong,
    ]);
    assert_eq!(proc.status.code(), Some(1));
    let text = stdout(&proc);
    assert!(text.contains("verdict=DISAGREE"));
    assert!(text.contains(&format!("external={}", fixture.expected + 1)));
    assert!(text.contains(&format!("independent={}", fixture.expected)));
}

#[test]
fn missing_root_is_an_error_not_an_agreement() {
    let fixture = setup("missing-root");
    let missing = fixture.tmp.join("nope");
    let proc = run_driver(&["reconcile", missing.to_str().unwrap(), "--count", "0"]);
    assert_eq!(proc.status.code(), Some(2));
    assert!(!stdout(&proc).contains("AGREE"));
}

#[test]
fn fixture_is_genuinely_hostile() {
    // Guards the control itself: if a future edit neuters the
    // fixture, this test fails instead of the control going soft.
    let tmp = std::env::temp_dir().join(format!(
        "census-reconcile-test-{}-guard",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&tmp);
    let target = tmp.join("fixture");
    let manifest = make_fixture(&target).expect("make fixture");
    let names = &manifest.files;
    assert!(names.iter().any(|n| n.contains('\n')), "{names:?}");
    assert!(names.iter().any(|n| n.starts_with('-')), "{names:?}");
    assert!(names.iter().any(|n| n.ends_with(' ')), "{names:?}");
    assert!(names.iter().any(|n| n.contains(' ')), "{names:?}");
    assert!(
        names.iter().any(|n| n.chars().any(|c| (c as u32) > 127)),
        "{names:?}"
    );
    let mut on_disk: Vec<Vec<u8>> = Vec::new();
    let mut stack = vec![target.clone()];
    while let Some(dir) = stack.pop() {
        for item in fs::read_dir(&dir).expect("read dir") {
            let item = item.expect("entry");
            let file_type = item.file_type().expect("file type");
            if file_type.is_dir() {
                stack.push(item.path());
            } else {
                let rel = item
                    .path()
                    .strip_prefix(&target)
                    .expect("strip")
                    .to_path_buf();
                let mut bytes: Vec<u8> = Vec::new();
                for (index, component) in rel.components().enumerate() {
                    if index > 0 {
                        bytes.push(b'/');
                    }
                    bytes.extend_from_slice(component.as_os_str().as_bytes());
                }
                on_disk.push(bytes);
            }
        }
    }
    let mut expected: Vec<Vec<u8>> = names.iter().map(|n| n.as_bytes().to_vec()).collect();
    on_disk.sort();
    expected.sort();
    assert_eq!(on_disk, expected);
}
