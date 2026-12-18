//! census-reconcile library: an independent file-count enumeration,
//! external-count parsing, and the hostile-name fixture generator.
//!
//! The enumeration handles filenames as data end to end (no shell),
//! so a name containing spaces, a newline, a leading dash, or
//! trailing whitespace is counted exactly like any other name.
//! Count = non-directory entries under the root, enumerated without
//! following symlinked directories.
//!
//! This is the Rust port of `census_reconcile.py` (Owner ruling
//! 2026-12-08: everything in Rust). Verdicts and counts must agree
//! with the Python original on the same tree.

#![forbid(unsafe_code)]

pub mod json;

use std::fs;
use std::path::{Component, Path, PathBuf};

/// The hostile fixture: (relative name, why it is in the set). Every
/// name breaks at least one naive enumeration habit while being a
/// legal filename on Linux.
pub const FIXTURE_FILES: &[&str] = &[
    "plain.txt",
    "name with spaces.txt",
    "two  double  spaces.txt",
    "-leading-dash.txt",
    "--output=looks-like-a-flag.txt",
    "embedded\nnewline.txt",
    "trailing space ",
    "café ünïcode ☃.txt",
    "sub dir/inner file.txt",
    "sub dir/plain.txt",
    "sub dir/-nested-dash.txt",
];

/// Content planted in every fixture file.
pub const FIXTURE_CONTENT: &[u8] = b"census-reconcile hostile fixture\n";

/// Count non-directory entries under `root`. Returns (count, errors).
/// Symlinked directories are not followed. Iterative: no recursion
/// over filesystem depth.
pub fn enumerate_count(root: &Path) -> (u64, Vec<String>) {
    let mut count: u64 = 0;
    let mut errors: Vec<String> = Vec::new();
    let mut stack: Vec<PathBuf> = vec![root.to_path_buf()];
    while let Some(current) = stack.pop() {
        let read_dir = match fs::read_dir(&current) {
            Ok(read_dir) => read_dir,
            Err(error) => {
                errors.push(format!("{}: {error}", current.display()));
                continue;
            }
        };
        for item in read_dir {
            let item = match item {
                Ok(item) => item,
                Err(error) => {
                    errors.push(format!("{}: {error}", current.display()));
                    continue;
                }
            };
            match item.file_type() {
                Ok(file_type) if file_type.is_dir() => stack.push(item.path()),
                Ok(_) => count += 1,
                Err(error) => errors.push(format!("{}: {error}", item.path().display())),
            }
        }
    }
    (count, errors)
}

/// Parse one token the way CPython `int()` does: optional sign,
/// digits, single underscores between digits. `None` if not an int.
pub fn parse_py_int(token: &str) -> Option<i64> {
    let text = token.trim();
    let (sign, digits) = match text.strip_prefix('-') {
        Some(rest) => (-1i64, rest),
        None => (1i64, text.strip_prefix('+').unwrap_or(text)),
    };
    if digits.is_empty()
        || !digits.chars().all(|c| c.is_ascii_digit() || c == '_')
        || digits.starts_with('_')
        || digits.ends_with('_')
        || digits.contains("__")
    {
        return None;
    }
    let cleaned: String = digits.chars().filter(|c| *c != '_').collect();
    cleaned.parse::<i64>().ok().map(|value| sign * value)
}

/// Return the last integer token in `text`, or `None` (mirrors the
/// Python `parse_last_int`: commas become spaces, then whitespace
/// tokenisation).
pub fn parse_last_int(text: &str) -> Option<i64> {
    let mut found: Option<i64> = None;
    for token in text.replace(',', " ").split_whitespace() {
        if let Some(value) = parse_py_int(token) {
            found = Some(value);
        }
    }
    found
}

/// CPython `repr()` of a string, for error messages that mirror the
/// Python original's formats.
pub fn py_repr(text: &str) -> String {
    let mut out = String::from("'");
    for ch in text.chars() {
        match ch {
            '\'' => out.push_str("\\'"),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            ch if (ch as u32) < 0x20 || (ch as u32) == 0x7f => {
                out.push_str(&format!("\\x{:02x}", ch as u32));
            }
            ch => out.push(ch),
        }
    }
    out.push('\'');
    out
}

/// Absolute, lexically normalised form of `path` (mirrors
/// `os.path.abspath`: join with the cwd if relative, then normpath).
pub fn abspath(path: &Path) -> String {
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("/"))
            .join(path)
    };
    let mut parts: Vec<String> = Vec::new();
    for component in absolute.components() {
        match component {
            Component::RootDir => {}
            Component::CurDir => {}
            Component::ParentDir => {
                parts.pop();
            }
            Component::Normal(name) => parts.push(name.to_string_lossy().into_owned()),
            Component::Prefix(_) => {}
        }
    }
    format!("/{}", parts.join("/"))
}

/// The fixture manifest: root, expected count (ground truth by
/// construction), and the planted relative names.
pub struct FixtureManifest {
    pub root: String,
    pub expected_count: usize,
    pub files: Vec<String>,
}

/// Plant the hostile-name tree in `target`. Fails if the target
/// exists and is not empty (mirrors the Python `make_fixture`).
pub fn make_fixture(target: &Path) -> Result<FixtureManifest, String> {
    if target.exists() {
        match fs::read_dir(target) {
            Ok(mut entries) => {
                if entries.next().is_some() {
                    return Err(format!(
                        "fixture target {} exists and is not empty",
                        py_repr(&target.to_string_lossy())
                    ));
                }
            }
            Err(error) => return Err(format!("{error}")),
        }
    }
    fs::create_dir_all(target).map_err(|error| format!("{error}"))?;
    let mut planted: Vec<String> = Vec::new();
    for name in FIXTURE_FILES {
        let path = target.join(name);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|error| format!("{error}"))?;
        }
        fs::write(&path, FIXTURE_CONTENT).map_err(|error| format!("{error}"))?;
        planted.push((*name).to_string());
    }
    Ok(FixtureManifest {
        root: abspath(target),
        expected_count: planted.len(),
        files: planted,
    })
}
