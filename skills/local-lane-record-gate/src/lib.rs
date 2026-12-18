//! Record-gate classification for commissioned lanes.
//!
//! A lane is complete only when its record exists at the brief-named
//! path and carries its gate verdicts. This library classifies one
//! record path (or a manifest of expected records) as:
//!
//! - [`Verdict::Present`] — the record file exists and carries gate
//!   verdicts (and every required section, when sections are named).
//! - [`Verdict::Missing`] — no regular file exists at the path.
//! - [`Verdict::Hollow`] — a file exists but carries no gate verdicts,
//!   or lacks a required section: the silent-completion failure shape.
//!
//! Contract: inputs are filesystem paths supplied by the coordinator
//! who holds the briefs. Work is bounded by [`RECORD_BYTES_MAX`],
//! [`RECORD_LINES_MAX`], and [`MANIFEST_ENTRIES_MAX`]; scanning stops
//! at the first bound reached and the classification says so. No
//! input is executed, parsed as code, or followed through symlinks
//! beyond the record file itself.

#![forbid(unsafe_code)]

use std::fmt;
use std::fs::File;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};

/// Maximum bytes scanned from one record file.
pub const RECORD_BYTES_MAX: u64 = 64 * 1024 * 1024;
/// Maximum lines scanned from one record file.
pub const RECORD_LINES_MAX: usize = 200_000;
/// Maximum entries accepted from one manifest.
pub const MANIFEST_ENTRIES_MAX: usize = 10_000;
/// Maximum lines read from one manifest file.
pub const MANIFEST_LINES_MAX: usize = 100_000;

/// Verdict tokens a record's gate section is expected to carry. Matched
/// case-insensitively on word boundaries, so "passage" is not "pass".
const VERDICT_TOKENS: &[&str] = &[
    "pass",
    "passed",
    "fail",
    "failed",
    "not run",
    "held-untested",
    "held",
    "tripped",
    "unverified",
    "invalid",
    "agree",
    "disagree",
    "succeeded",
];

/// The classification of one expected record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// Record exists and carries its gate verdicts.
    Present,
    /// No regular file exists at the record path.
    Missing,
    /// A file exists but carries no gate verdicts (or lacks a
    /// required section): artefacts without a claimable record.
    Hollow,
}

impl Verdict {
    /// The stable uppercase spelling used in checker output.
    pub fn as_str(self) -> &'static str {
        match self {
            Verdict::Present => "PRESENT",
            Verdict::Missing => "MISSING",
            Verdict::Hollow => "HOLLOW",
        }
    }
}

/// One record check: the path as given, its verdict, and the reason
/// for any non-PRESENT verdict (empty when PRESENT).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordCheck {
    /// The record path that was checked.
    pub path: PathBuf,
    /// The classification.
    pub verdict: Verdict,
    /// Why the record is not PRESENT; empty when it is.
    pub detail: String,
}

/// One manifest entry: an expected record and the section strings its
/// brief requires it to carry (possibly empty).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManifestEntry {
    /// Absolute or manifest-relative record path, resolved at parse.
    pub record_path: PathBuf,
    /// Required section strings for this record.
    pub required_sections: Vec<String>,
}

/// Why a manifest could not be read as expectations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ManifestError {
    /// The manifest names more entries than the accepted bound.
    TooManyEntries {
        /// The bound that was exceeded.
        limit: usize,
    },
    /// A line names sections but no record path.
    EmptyPath {
        /// 1-based line number in the manifest.
        line_number: usize,
    },
}

impl fmt::Display for ManifestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ManifestError::TooManyEntries { limit } => {
                write!(f, "manifest exceeds the {limit}-entry bound")
            }
            ManifestError::EmptyPath { line_number } => {
                write!(f, "manifest line {line_number} names no record path")
            }
        }
    }
}

impl std::error::Error for ManifestError {}

/// Classify one record path against its required sections.
///
/// `required_sections` is the brief's contract for this record: each
/// string must appear (case-insensitively) somewhere in the record.
/// When it is empty, the default contract applies instead: the record
/// must carry a gate/verdict section heading. In both cases the
/// record must carry at least one verdict token — a record that names
/// sections but records no outcome is HOLLOW.
pub fn check_record(record_path: &Path, required_sections: &[String]) -> RecordCheck {
    let metadata = match std::fs::metadata(record_path) {
        Ok(metadata) => metadata,
        Err(error) => {
            return RecordCheck {
                path: record_path.to_path_buf(),
                verdict: Verdict::Missing,
                detail: format!("no file at path ({error})"),
            };
        }
    };
    if !metadata.is_file() {
        return RecordCheck {
            path: record_path.to_path_buf(),
            verdict: Verdict::Missing,
            detail: String::from("path exists but is not a regular file"),
        };
    }
    let file = match File::open(record_path) {
        Ok(file) => file,
        Err(error) => {
            return RecordCheck {
                path: record_path.to_path_buf(),
                verdict: Verdict::Hollow,
                detail: format!("record exists but is unreadable ({error})"),
            };
        }
    };
    classify_contents(record_path, file, required_sections)
}

/// Parse manifest text into expected records.
///
/// Format, one entry per line: `PATH` or `PATH :: SECTION, SECTION`.
/// Blank lines and lines starting with `#` are skipped. Relative
/// paths resolve against `base_dir` (the manifest's own directory).
pub fn parse_manifest(text: &str, base_dir: &Path) -> Result<Vec<ManifestEntry>, ManifestError> {
    let mut entries: Vec<ManifestEntry> = Vec::new();
    for (index, raw_line) in text.lines().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if entries.len() >= MANIFEST_ENTRIES_MAX {
            return Err(ManifestError::TooManyEntries {
                limit: MANIFEST_ENTRIES_MAX,
            });
        }
        entries.push(parse_manifest_line(line, index + 1, base_dir)?);
    }
    Ok(entries)
}

/// Read a manifest file and parse it, resolving relative record paths
/// against the manifest's directory. The read is bounded by
/// [`MANIFEST_LINES_MAX`] lines.
pub fn load_manifest(manifest_path: &Path) -> Result<Vec<ManifestEntry>, ManifestLoadError> {
    let file = File::open(manifest_path).map_err(ManifestLoadError::Io)?;
    let base_dir = manifest_path.parent().unwrap_or_else(|| Path::new("."));
    let reader = BufReader::new(file);
    let mut text = String::new();
    for line in reader.lines().take(MANIFEST_LINES_MAX) {
        let line = line.map_err(ManifestLoadError::Io)?;
        text.push_str(&line);
        text.push('\n');
    }
    parse_manifest(&text, base_dir).map_err(ManifestLoadError::Parse)
}

/// Why a manifest file could not be loaded at all.
#[derive(Debug)]
pub enum ManifestLoadError {
    /// The manifest file itself could not be read.
    Io(std::io::Error),
    /// The manifest text is not valid expectations.
    Parse(ManifestError),
}

impl fmt::Display for ManifestLoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ManifestLoadError::Io(error) => write!(f, "cannot read manifest ({error})"),
            ManifestLoadError::Parse(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for ManifestLoadError {}

fn parse_manifest_line(
    line: &str,
    line_number: usize,
    base_dir: &Path,
) -> Result<ManifestEntry, ManifestError> {
    let (path_text, sections_text) = match line.split_once("::") {
        Some((path, sections)) => (path.trim(), sections),
        None => (line, ""),
    };
    if path_text.is_empty() {
        return Err(ManifestError::EmptyPath { line_number });
    }
    let required_sections: Vec<String> = sections_text
        .split(',')
        .map(|section| section.trim().to_string())
        .filter(|section| !section.is_empty())
        .collect();
    let raw_path = Path::new(path_text);
    let record_path = if raw_path.is_absolute() {
        raw_path.to_path_buf()
    } else {
        base_dir.join(raw_path)
    };
    Ok(ManifestEntry {
        record_path,
        required_sections,
    })
}

/// What the bounded scan of one record file found.
struct ScanFindings {
    saw_any_content: bool,
    saw_verdict_token: bool,
    saw_gate_heading: bool,
    sections_found: Vec<bool>,
    truncated: bool,
}

fn classify_contents(path: &Path, file: File, required_sections: &[String]) -> RecordCheck {
    let findings = scan_record(file, required_sections);
    let hollow = |detail: String| RecordCheck {
        path: path.to_path_buf(),
        verdict: Verdict::Hollow,
        detail,
    };
    if !findings.saw_any_content {
        return hollow(String::from("record file is empty"));
    }
    let missing_sections: Vec<&str> = required_sections
        .iter()
        .zip(findings.sections_found.iter())
        .filter(|(_, found)| !**found)
        .map(|(section, _)| section.as_str())
        .collect();
    if !missing_sections.is_empty() {
        return hollow(format!(
            "missing required section(s): {}",
            missing_sections.join(", ")
        ));
    }
    if !findings.saw_verdict_token {
        return hollow(String::from("no verdict token recorded"));
    }
    if required_sections.is_empty() && !findings.saw_gate_heading {
        return hollow(String::from("no gate/verdict section heading"));
    }
    RecordCheck {
        path: path.to_path_buf(),
        verdict: Verdict::Present,
        detail: if findings.truncated {
            String::from("present within the scan bound; file continues past it")
        } else {
            String::new()
        },
    }
}

fn scan_record(file: File, required_sections: &[String]) -> ScanFindings {
    let limited = file.take(RECORD_BYTES_MAX);
    let reader = BufReader::new(limited);
    let sections_lower: Vec<String> = required_sections
        .iter()
        .map(|section| section.to_lowercase())
        .collect();
    let mut findings = ScanFindings {
        saw_any_content: false,
        saw_verdict_token: false,
        saw_gate_heading: false,
        sections_found: vec![false; sections_lower.len()],
        truncated: false,
    };
    let mut lines_scanned: usize = 0;
    for line_result in reader.lines() {
        if lines_scanned >= RECORD_LINES_MAX {
            findings.truncated = true;
            break;
        }
        // An unreadable line (invalid UTF-8, I/O error) cannot carry a
        // verdict; the scan records what it could read and moves on.
        let Ok(line) = line_result else {
            continue;
        };
        lines_scanned += 1;
        if !line.trim().is_empty() {
            findings.saw_any_content = true;
        }
        let lower = line.to_lowercase();
        if !findings.saw_verdict_token && contains_verdict_token(&lower) {
            findings.saw_verdict_token = true;
        }
        if !findings.saw_gate_heading && is_gate_heading(&lower) {
            findings.saw_gate_heading = true;
        }
        for (index, section) in sections_lower.iter().enumerate() {
            if !findings.sections_found[index] && lower.contains(section.as_str()) {
                findings.sections_found[index] = true;
            }
        }
    }
    findings
}

/// A Markdown heading line that names a gate or verdict section.
fn is_gate_heading(lower_line: &str) -> bool {
    let trimmed = lower_line.trim_start();
    trimmed.starts_with('#') && (trimmed.contains("gate") || trimmed.contains("verdict"))
}

/// Whether the (already lowercased) line carries a verdict token on a
/// word boundary, so substrings of longer words never count.
fn contains_verdict_token(lower_line: &str) -> bool {
    VERDICT_TOKENS
        .iter()
        .any(|token| contains_bounded(lower_line, token))
}

fn contains_bounded(haystack: &str, needle: &str) -> bool {
    let bytes = haystack.as_bytes();
    let mut search_from: usize = 0;
    while let Some(offset) = haystack[search_from..].find(needle) {
        let start = search_from + offset;
        let end = start + needle.len();
        let before_ok = start == 0 || !is_word_byte(bytes[start - 1]);
        let after_ok = end == bytes.len() || !is_word_byte(bytes[end]);
        if before_ok && after_ok {
            return true;
        }
        search_from = start + 1;
        if search_from >= haystack.len() {
            return false;
        }
    }
    false
}

fn is_word_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

#[cfg(test)]
mod tests {
    use super::{contains_verdict_token, is_gate_heading, parse_manifest};
    use std::path::Path;

    #[test]
    fn verdict_token_matches_on_word_boundaries() {
        assert!(contains_verdict_token("g1 — pass"));
        assert!(contains_verdict_token("verdict: not run"));
        assert!(contains_verdict_token("delivery: succeeded"));
    }

    #[test]
    fn verdict_token_ignores_substrings_of_longer_words() {
        assert!(!contains_verdict_token(
            "the passage describes a failure mode"
        ));
        assert!(!contains_verdict_token("passwords and bypasses"));
    }

    #[test]
    fn gate_heading_needs_a_heading_line() {
        assert!(is_gate_heading("## gates"));
        assert!(is_gate_heading("### verdict"));
        assert!(!is_gate_heading("the gates are described here"));
        assert!(!is_gate_heading("## results"));
    }

    #[test]
    fn manifest_parses_paths_sections_and_comments() {
        let text = "# expected records\n\n/records/a.md :: Gates, Coverage\nrecords/b.md\n";
        let entries = parse_manifest(text, Path::new("/base")).expect("manifest parses");
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].record_path, Path::new("/records/a.md"));
        assert_eq!(entries[0].required_sections, vec!["Gates", "Coverage"]);
        assert_eq!(entries[1].record_path, Path::new("/base/records/b.md"));
        assert!(entries[1].required_sections.is_empty());
    }

    #[test]
    fn manifest_rejects_a_nameless_entry() {
        let result = parse_manifest(" :: Gates\n", Path::new("/base"));
        assert!(result.is_err());
    }
}
