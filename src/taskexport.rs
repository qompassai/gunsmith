//! The cron-task census export (`cron-task-census-export/1`) —
//! the census of the estate's cron task definitions, folded
//! into gunsmith from the registry task-surface lane's
//! `export-cron-tasks.py` (qompass.ai `scripts/`; Owner ruling
//! 2026-12-14: "Fold the census tool into gunsmith as a
//! subcommand").
//!
//! The census of record for tasks is the scheduled-job
//! definition files under `~/workspace/cron.d/` on hatch — the
//! definition adopted by the fleet merge audit's registry
//! census (P0b: the estate's task definitions of record). This
//! export follows the gunsmith census export's envelope
//! discipline exactly — one document, a `source_snapshot_id`
//! that is `sha256:<hex>` over the canonical JSON (object keys
//! sorted recursively) of `{entries}`, the timestamp carried
//! as envelope, not content — so the registry's snapshot
//! adapter (`build-task-snapshot-from-export.py`) consumes it
//! the way it consumed the Python export: the registry is a
//! consumer of the census, not its owner.
//!
//! Byte compatibility with the Python exporter is this
//! module's contract, not a hope. The document is emitted by
//! the ordered JSON writer below (insertion-ordered objects;
//! the Python `json.dumps(indent=2, ensure_ascii=False)`
//! layout and string escaping), the canonical form sorts keys
//! recursively under the same escaping, and the frontmatter
//! reader is a line-for-line port of the estate scalar rule
//! the Python implements (folded continuation lines joined
//! with a single space; one pair of matching outer quotes
//! stripped). The lane record carries the A/B diff proof
//! against the Python tool over the same trees.
//!
//! Per definition file, the census carries the facts the
//! registry asserts against, all read mechanically from the
//! file itself: the top-level frontmatter scalars (`id`,
//! `title`, `mode`, `enabled`, `owner`); `schedule` as the
//! raw scalar map filtered to its keys of record, with list
//! scalars carried as their comma-joined items;
//! `content_sha256` over the file's bytes; and
//! `content_label` — an explicit `metadata.content_label` when
//! the frontmatter carries one, else the home rule (cron.d on
//! hatch is the qompassai lane's own task store, labelled
//! `sfw`), with `label_source` recording which produced it.
//!
//! Identity: a task definition's identity of record is its
//! file (the P0b rule), because the frontmatter `id` is not
//! unique — archived re-dispatch copies share ids (118
//! distinct ids over 136 files at the 2026-12-14 census). An
//! entry's `name` is the file name minus a trailing `.md`;
//! archive copies renamed with a `.md.<epoch>` suffix keep
//! that suffix in their name, so every name is unique.
//!
//! The `verify` block is this census's own verdict surface
//! (the `skill_verify` analogue): `well-formed` iff the
//! frontmatter parses to a mapping, `id` is present and
//! equals the filename stem before `__`, `mode` is present,
//! and `schedule.kind` is present. One derivation produces
//! the issue list, so `census.issues` and `verify.issues` are
//! identical by construction. A missing `title` is an issue,
//! not a malformation — the definition system runs title-less
//! definitions of record.
//!
//! The exporter is read-only over the definition tree: it
//! writes nothing but the export document it is asked for,
//! and it never runs a definition.

use std::path::{Path, PathBuf};

use crate::hash;

/// The export format of record.
pub const TASK_EXPORT_FORMAT: &str = "cron-task-census-export/1";

/// The census-tool name of record, carried in the envelope
/// exactly as the Python exporter of record emits it — the
/// registry adapter keys its derivation record on the name,
/// so the fold keeps it rather than renaming the tool.
pub const TASK_CENSUS_TOOL: &str = "export-cron-tasks";

/// The census version of record (the Python exporter's).
pub const TASK_CENSUS_VERSION: &str = "1";

/// The home label carried by every entry.
pub const TASK_HOME: &str = "cron.d";

/// Bound on exported entries, named as the Python exporter
/// names its own: a runaway census fails typed instead of
/// emitting without limit.
pub const TASK_ENTRIES_MAX: usize = 100_000;

/// Bound on directory descent depth while enumerating the
/// definition tree (the tree of record is two levels deep;
/// the bound exists so a pathological tree fails bounded
/// rather than walking forever).
pub const DIR_DEPTH_MAX: usize = 128;

/// The schedule keys carried, in the order of record.
const SCHEDULE_KEYS: [&str; 7] = ["kind", "timezone", "at", "every", "time", "dow", "dom"];

/// A failed export. The message is the bare text the Python
/// exporter fails with; the CLI renders it in the exporter's
/// own failure shape (`export-cron-tasks: FAIL: <message>`).
#[derive(Debug)]
pub struct TaskExportFailure {
    /// The failure message, verbatim in the original's terms.
    pub message: String,
}

impl std::fmt::Display for TaskExportFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for TaskExportFailure {}

/// The outcome of a completed export.
#[derive(Debug)]
pub struct TaskExportOutcome {
    /// The summary line the Python exporter prints to stdout,
    /// carried back for the CLI to print verbatim.
    pub summary_line: String,
    /// Entries carried in the export.
    pub entry_count: usize,
    /// Entries whose verify verdict is not `well-formed`.
    pub malformed_count: usize,
    /// The export's `source_snapshot_id` (`sha256:<hex>`).
    pub source_snapshot_id: String,
}

type TaskResult<T> = Result<T, TaskExportFailure>;

fn failure(message: String) -> TaskExportFailure {
    TaskExportFailure { message }
}

// ----------------------------------------------------------------
// Ordered JSON with the Python layout of record
// ----------------------------------------------------------------

/// An insertion-ordered JSON value. The export document's key
/// order is part of its byte identity (the Python exporter
/// emits dict insertion order), so the document does not ride
/// `serde_json::Value` — without the preserve-order feature
/// its map is key-sorted, which would rewrite every object.
#[derive(Debug, Clone, PartialEq)]
enum Json {
    Null,
    Bool(bool),
    Int(i64),
    Str(String),
    List(Vec<Json>),
    Object(Vec<(String, Json)>),
}

fn obj(pairs: Vec<(&str, Json)>) -> Json {
    Json::Object(
        pairs
            .into_iter()
            .map(|(key, value)| (key.to_string(), value))
            .collect(),
    )
}

fn str_list(items: &[String]) -> Json {
    Json::List(items.iter().map(|s| Json::Str(s.clone())).collect())
}

/// Python `json` string escaping with `ensure_ascii=False`:
/// the two structural characters and the short forms for the
/// named control characters, `\u00xx` for the remaining C0
/// controls, everything else (including non-ASCII) raw.
fn escape_json_string(out: &mut String, s: &str) {
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0c}' => out.push_str("\\f"),
            ch if (ch as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", ch as u32));
            }
            ch => out.push(ch),
        }
    }
    out.push('"');
}

fn push_indent(out: &mut String, depth: usize) {
    for _ in 0..depth {
        out.push_str("  ");
    }
}

impl Json {
    /// The canonical JSON of record: object keys sorted
    /// recursively (byte order over UTF-8, which is
    /// code-point order), no insignificant whitespace.
    fn canonical(&self) -> String {
        let mut out = String::new();
        self.write_canonical(&mut out);
        out
    }

    fn write_canonical(&self, out: &mut String) {
        match self {
            Json::Null => out.push_str("null"),
            Json::Bool(true) => out.push_str("true"),
            Json::Bool(false) => out.push_str("false"),
            Json::Int(n) => out.push_str(&n.to_string()),
            Json::Str(s) => escape_json_string(out, s),
            Json::List(items) => {
                out.push('[');
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    item.write_canonical(out);
                }
                out.push(']');
            }
            Json::Object(pairs) => {
                let mut sorted: Vec<&(String, Json)> = pairs.iter().collect();
                sorted.sort_by(|a, b| a.0.cmp(&b.0));
                out.push('{');
                for (i, (key, value)) in sorted.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    escape_json_string(out, key);
                    out.push(':');
                    value.write_canonical(out);
                }
                out.push('}');
            }
        }
    }

    /// The document layout of record: Python
    /// `json.dumps(indent=2)` — two spaces per level, `": "`
    /// after each key, items one per line, empty containers
    /// as `{}` / `[]`.
    fn pretty(&self) -> String {
        let mut out = String::new();
        self.write_pretty(&mut out, 0);
        out
    }

    fn write_pretty(&self, out: &mut String, depth: usize) {
        match self {
            Json::List(items) if !items.is_empty() => {
                out.push_str("[\n");
                for (i, item) in items.iter().enumerate() {
                    push_indent(out, depth + 1);
                    item.write_pretty(out, depth + 1);
                    if i + 1 < items.len() {
                        out.push(',');
                    }
                    out.push('\n');
                }
                push_indent(out, depth);
                out.push(']');
            }
            Json::Object(pairs) if !pairs.is_empty() => {
                out.push_str("{\n");
                for (i, (key, value)) in pairs.iter().enumerate() {
                    push_indent(out, depth + 1);
                    escape_json_string(out, key);
                    out.push_str(": ");
                    value.write_pretty(out, depth + 1);
                    if i + 1 < pairs.len() {
                        out.push(',');
                    }
                    out.push('\n');
                }
                push_indent(out, depth);
                out.push('}');
            }
            // Scalars and empty containers share the compact form.
            _ => self.write_canonical(out),
        }
    }

    /// The value of `key` in an object value, if present.
    fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Object(pairs) => pairs.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    fn as_str(&self) -> Option<&str> {
        match self {
            Json::Str(s) => Some(s),
            _ => None,
        }
    }
}

// ----------------------------------------------------------------
// The Python text rules the port answers to
// ----------------------------------------------------------------

/// Python `str.strip()` whitespace: the Unicode White_Space
/// set Rust trims, plus the C0 separators U+001C..=U+001F
/// that Python's `str.isspace` also counts. Every trim in
/// this module goes through here so the port trims what the
/// original trims.
fn py_trim(s: &str) -> &str {
    s.trim_matches(|ch: char| ch.is_whitespace() || matches!(ch, '\u{1c}'..='\u{1f}'))
}

fn py_is_blank(s: &str) -> bool {
    py_trim(s).is_empty()
}

/// Leading ASCII-space count (Python `len(line) -
/// len(line.lstrip(" "))` — only the space character counts).
fn leading_spaces(line: &str) -> usize {
    line.len() - line.trim_start_matches(' ').len()
}

/// Python `repr()` of a string, for the id-mismatch issue
/// message: single quotes unless the value carries a single
/// quote and no double quote; the backslash, the quote
/// character, and the named control characters escaped;
/// non-printable characters as `\xXX` / `\uXXXX` /
/// `\UXXXXXXXX`; printable characters (including non-ASCII)
/// raw.
fn py_repr(value: &str) -> String {
    let quote = if value.contains('\'') && !value.contains('"') {
        '"'
    } else {
        '\''
    };
    let mut out = String::with_capacity(value.len() + 2);
    out.push(quote);
    for ch in value.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            ch if ch == quote => {
                out.push('\\');
                out.push(ch);
            }
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            ch if py_is_printable(ch) => out.push(ch),
            ch => {
                let n = ch as u32;
                if n < 0x100 {
                    out.push_str(&format!("\\x{n:02x}"));
                } else if n < 0x1_0000 {
                    out.push_str(&format!("\\u{n:04x}"));
                } else {
                    out.push_str(&format!("\\U{n:08x}"));
                }
            }
        }
    }
    out.push(quote);
    out
}

/// Python `str.isprintable()` for one character: printable
/// unless it is a Unicode "other" or separator character
/// other than the ASCII space. Std Rust exposes no Unicode
/// category tables, so the non-ASCII exclusions are the
/// named separator/format characters; the ASCII range is
/// exact. (The id-mismatch message this serves never fires
/// on the corpus of record — every censused id equals its
/// filename stem.)
fn py_is_printable(ch: char) -> bool {
    if ch == ' ' {
        return true;
    }
    if ch.is_ascii() {
        return ('!'..='~').contains(&ch);
    }
    !matches!(ch,
        '\u{00a0}' | '\u{00ad}' | '\u{061c}' | '\u{1680}'
        | '\u{2000}'..='\u{200a}' | '\u{200b}'..='\u{200f}'
        | '\u{2028}' | '\u{2029}' | '\u{202a}'..='\u{202e}'
        | '\u{202f}' | '\u{205f}' | '\u{2060}'..='\u{2064}'
        | '\u{3000}' | '\u{feff}')
}

// ----------------------------------------------------------------
// Frontmatter (a line-for-line port of the estate scalar rule)
// ----------------------------------------------------------------

/// The frontmatter block per the estate split: a leading
/// `---` block. `None` when there is no block.
fn split_frontmatter(text: &str) -> Option<&str> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let rest = text.strip_prefix("---\n")?;
    let end = rest.find("\n---")?;
    Some(&rest[..end])
}

/// Resolve one scalar value starting at line index `i` (the
/// line the key was on): a block indicator (`>`, `>-`, `|`,
/// `|-`) or an empty value folds the following lines that
/// are indented deeper than the key in, joined with a single
/// space; the joined value is trimmed and unquoted once.
/// Returns (value, next_i). Lines at or above the key's own
/// indent are never consumed — they are siblings, not
/// continuations.
fn scalar_value(lines: &[&str], i: usize, raw: &str, key_indent: usize) -> (String, usize) {
    let mut value = py_trim(raw).to_string();
    if matches!(value.as_str(), ">" | ">-" | "|" | "|-") {
        value = String::new();
    }
    let mut parts: Vec<String> = vec![value.clone()];
    let mut j = i + 1;
    while j < lines.len() {
        let line = lines[j];
        if py_is_blank(line) {
            break;
        }
        if leading_spaces(line) <= key_indent {
            break;
        }
        parts.push(py_trim(line).to_string());
        j += 1;
    }
    let joined = if value.is_empty() {
        parts
            .iter()
            .filter(|p| !p.is_empty())
            .cloned()
            .collect::<Vec<_>>()
            .join(" ")
    } else {
        parts.join(" ")
    };
    let joined = py_trim(&joined).to_string();
    (strip_one_quote_pair(&joined), j)
}

/// Strip one pair of matching outer quotes, when the value
/// is at least two characters and opens and closes with the
/// same quote character (the estate unquote rule).
fn strip_one_quote_pair(value: &str) -> String {
    let mut chars = value.chars();
    let (Some(first), Some(last)) = (chars.next(), chars.next_back()) else {
        return value.to_string();
    };
    if value.chars().count() >= 2 && first == last && (first == '"' || first == '\'') {
        value[first.len_utf8()..value.len() - last.len_utf8()].to_string()
    } else {
        value.to_string()
    }
}

/// One top-level scalar by the estate rule, or `None`.
fn top_scalar(frontmatter: &str, key: &str) -> Option<String> {
    let lines: Vec<&str> = frontmatter.split('\n').collect();
    let prefix = format!("{key}:");
    for (i, line) in lines.iter().enumerate() {
        if let Some(raw) = line.strip_prefix(&prefix) {
            let (value, _) = scalar_value(&lines, i, raw, 0);
            return Some(value);
        }
    }
    None
}

/// Insert into an insertion-ordered pair map: a repeated key
/// keeps its first position and takes the later value (the
/// Python dict rule).
fn map_insert(map: &mut Vec<(String, String)>, key: String, value: String) {
    if let Some(existing) = map.iter_mut().find(|(k, _)| *k == key) {
        existing.1 = value;
    } else {
        map.push((key, value));
    }
}

fn map_get<'a>(map: &'a [(String, String)], key: &str) -> Option<&'a str> {
    map.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
}

/// A list scalar (`[a, b]`) carried as its comma-joined
/// items: each item trimmed, then stripped of quote
/// characters at its edges (the Python `strip("\"'")` rule);
/// items that trim to nothing are dropped before the quote
/// strip, exactly as the original filters.
fn join_list_items(value: &str) -> String {
    // The caller has checked the value opens with '[' and
    // closes with ']' — both single-byte, so the inner slice
    // is on char boundaries.
    let inner = py_trim(&value[1..value.len() - 1]);
    inner
        .split(',')
        .filter(|part| !py_trim(part).is_empty())
        .map(|part| py_trim(part).trim_matches(|ch| ch == '"' || ch == '\''))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The raw scalar map of one top-level block (`schedule:`,
/// `metadata:`): its keys are the block's least-indented
/// entries; values are raw scalars by the same rule, with
/// list scalars carried as comma-joined items.
fn block_map(frontmatter: &str, block: &str) -> Vec<(String, String)> {
    let lines: Vec<&str> = frontmatter.split('\n').collect();
    let exact = format!("{block}:");
    let spaced = format!("{block}: ");
    let mut start: Option<usize> = None;
    for (i, line) in lines.iter().enumerate() {
        if *line == exact || line.starts_with(&spaced) {
            if *line == exact {
                start = Some(i);
            }
            break;
        }
    }
    let Some(start) = start else {
        return Vec::new();
    };
    let mut out: Vec<(String, String)> = Vec::new();
    let mut base_indent: Option<usize> = None;
    let mut i = start + 1;
    while i < lines.len() {
        let line = lines[i];
        if py_is_blank(line) {
            i += 1;
            continue;
        }
        let indent = leading_spaces(line);
        if indent == 0 {
            break;
        }
        if base_indent.is_none() {
            base_indent = Some(indent);
        }
        let base = base_indent.unwrap_or(indent);
        if indent == base
            && let Some((key_raw, raw)) = py_trim(line).split_once(':')
        {
            let (mut value, next_i) = scalar_value(&lines, i, raw, base);
            if value.starts_with('[') && value.ends_with(']') {
                value = join_list_items(&value);
            }
            map_insert(&mut out, py_trim(key_raw).to_string(), value);
            i = next_i;
            continue;
        }
        i += 1;
    }
    out
}

// ----------------------------------------------------------------
// Census
// ----------------------------------------------------------------

/// The census fields for one definition, in the key order of
/// record (both census constructions in the original emit
/// this order).
struct CensusFields {
    id: Option<String>,
    title: Option<String>,
    mode: Option<String>,
    enabled: Option<bool>,
    schedule: Vec<(String, String)>,
    owner: String,
    content_label: Option<String>,
    label_source: Option<String>,
    format_ok: bool,
    issues: Vec<String>,
}

fn opt_str(value: &Option<String>) -> Json {
    match value {
        Some(s) => Json::Str(s.clone()),
        None => Json::Null,
    }
}

fn census_json(fields: &CensusFields, display_path: &str, file_name: &str, sha256: &str) -> Json {
    obj(vec![
        ("id", opt_str(&fields.id)),
        ("title", opt_str(&fields.title)),
        ("mode", opt_str(&fields.mode)),
        (
            "enabled",
            match fields.enabled {
                Some(b) => Json::Bool(b),
                None => Json::Null,
            },
        ),
        (
            "schedule",
            Json::Object(
                fields
                    .schedule
                    .iter()
                    .map(|(k, v)| (k.clone(), Json::Str(v.clone())))
                    .collect(),
            ),
        ),
        ("owner", Json::Str(fields.owner.clone())),
        ("path", Json::Str(display_path.to_string())),
        ("file_name", Json::Str(file_name.to_string())),
        ("home", Json::Str(TASK_HOME.to_string())),
        ("content_sha256", Json::Str(sha256.to_string())),
        ("content_label", opt_str(&fields.content_label)),
        ("label_source", opt_str(&fields.label_source)),
        ("format_ok", Json::Bool(fields.format_ok)),
        ("issues", str_list(&fields.issues)),
    ])
}

fn entry_json(name: &str, census: Json, verdict: &str, issues: &[String]) -> Json {
    obj(vec![
        ("kind", Json::Str("task".to_string())),
        ("name", Json::Str(name.to_string())),
        ("census", census),
        (
            "verify",
            obj(vec![
                ("verdict", Json::Str(verdict.to_string())),
                ("issues", str_list(issues)),
            ]),
        ),
    ])
}

/// The census + verify entry for one definition file.
/// `path` is the file's real path (bytes and hash are read
/// from it); `display_path` is the path string the census
/// carries (the census root as passed, joined with the
/// relative path — the original's `str(path)` of the joined
/// path).
fn census_entry(path: &Path, display_path: &str) -> TaskResult<Json> {
    let file_name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let name = file_name
        .strip_suffix(".md")
        .unwrap_or(&file_name)
        .to_string();
    let stem = file_name.split("__").next().unwrap_or("").to_string();
    let raw = std::fs::read(path).map_err(|e| failure(format!("read {}: {e}", path.display())))?;
    let content_sha256 = hash::sha256_hex(&raw);
    // The original decodes UTF-8 with replacement; the corpus
    // of record is valid UTF-8, and lossy decoding is the
    // same rule for every valid input.
    let text = String::from_utf8_lossy(&raw).into_owned();

    let Some(frontmatter) = split_frontmatter(&text) else {
        let issues = vec!["no frontmatter block".to_string()];
        let fields = CensusFields {
            id: None,
            title: None,
            mode: None,
            enabled: None,
            schedule: Vec::new(),
            owner: String::new(),
            content_label: None,
            label_source: None,
            format_ok: false,
            issues: issues.clone(),
        };
        let census = census_json(&fields, display_path, &file_name, &content_sha256);
        return Ok(entry_json(&name, census, "malformed", &issues));
    };

    let fid = top_scalar(frontmatter, "id");
    let mut title = top_scalar(frontmatter, "title");
    let mode = top_scalar(frontmatter, "mode");
    let enabled_raw = top_scalar(frontmatter, "enabled");
    let owner = top_scalar(frontmatter, "owner").unwrap_or_default();
    let schedule_all = block_map(frontmatter, "schedule");
    let schedule: Vec<(String, String)> = SCHEDULE_KEYS
        .iter()
        .filter_map(|k| map_get(&schedule_all, k).map(|v| (k.to_string(), v.to_string())))
        .collect();
    let metadata = block_map(frontmatter, "metadata");

    let mut issues: Vec<String> = Vec::new();
    let mut format_ok = true;
    if fid.as_deref().is_none_or(|v| v.is_empty()) {
        issues.push("frontmatter carries no id".to_string());
        format_ok = false;
    }
    if mode.as_deref().is_none_or(|v| v.is_empty()) {
        issues.push("frontmatter carries no mode".to_string());
        format_ok = false;
    }
    if map_get(&schedule, "kind").is_none() {
        issues.push("frontmatter schedule carries no kind".to_string());
        format_ok = false;
    }
    if title.as_deref().is_none_or(|v| v.is_empty()) {
        title = None;
        issues.push("frontmatter carries no title".to_string());
    }
    if let Some(fid_value) = &fid
        && fid_value != &stem
    {
        issues.push(format!(
            "frontmatter id {} != filename stem {}",
            py_repr(fid_value),
            py_repr(&stem)
        ));
    }
    let enabled = match enabled_raw.as_deref().unwrap_or("").to_lowercase().as_str() {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    };
    let (content_label, label_source) = match map_get(&metadata, "content_label") {
        Some(label) => (Some(label.to_string()), Some("frontmatter".to_string())),
        None => (Some("sfw".to_string()), Some("home-default".to_string())),
    };
    let well_formed = format_ok && fid.as_deref() == Some(stem.as_str());

    let fields = CensusFields {
        id: fid,
        title,
        mode,
        enabled,
        schedule,
        owner,
        content_label,
        label_source,
        format_ok,
        issues: issues.clone(),
    };
    let census = census_json(&fields, display_path, &file_name, &content_sha256);
    Ok(entry_json(
        &name,
        census,
        if well_formed {
            "well-formed"
        } else {
            "malformed"
        },
        &issues,
    ))
}

/// The display form of the census root (the original's
/// `str(Path(...))` shape): trailing separators trimmed, the
/// root itself kept.
fn root_display(cron_dir: &Path) -> String {
    let raw = cron_dir.display().to_string();
    let trimmed = raw.trim_end_matches('/');
    if trimmed.is_empty() {
        "/".to_string()
    } else {
        trimmed.to_string()
    }
}

/// Join a relative POSIX path onto the census root's display
/// form, as the original's path join renders it.
fn join_display(base: &str, rel: &str) -> String {
    if base == "/" {
        format!("/{rel}")
    } else if base == "." {
        rel.to_string()
    } else {
        format!("{base}/{rel}")
    }
}

/// Every file under `cron_dir`, recursively — the original's
/// `rglob("*")` set under the current interpreter's semantics:
/// dotfiles included; a symlink to a file counts as a file;
/// symlinked directories are not descended into. Returned as
/// (real path, relative POSIX path) pairs sorted by the
/// relative path's bytes — the original's enumeration order.
fn collect_definition_files(cron_dir: &Path) -> Vec<(PathBuf, String)> {
    let mut out: Vec<(PathBuf, String)> = Vec::new();
    let mut stack: Vec<(PathBuf, String, usize)> = vec![(cron_dir.to_path_buf(), String::new(), 0)];
    while let Some((dir, rel_prefix, depth)) = stack.pop() {
        if depth > DIR_DEPTH_MAX {
            continue;
        }
        let Ok(read) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in read.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            let rel = if rel_prefix.is_empty() {
                name.clone()
            } else {
                format!("{rel_prefix}/{name}")
            };
            if path.is_file() {
                out.push((path, rel));
            } else if path.is_dir() && entry.file_type().map(|t| !t.is_symlink()).unwrap_or(false) {
                stack.push((path, rel, depth + 1));
            }
        }
    }
    out.sort_by(|a, b| a.1.as_bytes().cmp(b.1.as_bytes()));
    out
}

/// Run the cron-task census over `cron_dir` and write the
/// export document to `out_path` (parent directories are
/// created, as the original creates them). `generated_at` is
/// the envelope timestamp — pinned by the caller for
/// reproducible exports, else the current UTC time, resolved
/// by the CLI.
pub fn task_census_export(
    cron_dir: &Path,
    out_path: &Path,
    generated_at: &str,
) -> TaskResult<TaskExportOutcome> {
    let display_root = root_display(cron_dir);
    if !cron_dir.is_dir() {
        return Err(failure(format!("{display_root} is not a directory")));
    }
    let files = collect_definition_files(cron_dir);
    if files.is_empty() {
        return Err(failure(format!("{display_root} holds no definition files")));
    }
    if files.len() > TASK_ENTRIES_MAX {
        return Err(failure(format!(
            "census would carry {} entries (bound {TASK_ENTRIES_MAX})",
            files.len()
        )));
    }

    let mut entries: Vec<Json> = Vec::with_capacity(files.len());
    for (path, rel) in &files {
        let display = join_display(&display_root, rel);
        entries.push(census_entry(path, &display)?);
    }
    entries.sort_by(|a, b| {
        a.get("name")
            .and_then(Json::as_str)
            .unwrap_or("")
            .cmp(b.get("name").and_then(Json::as_str).unwrap_or(""))
    });
    let mut dupes: Vec<&str> = Vec::new();
    for pair in entries.windows(2) {
        let name = pair[1].get("name").and_then(Json::as_str).unwrap_or("");
        if pair[0].get("name").and_then(Json::as_str) == Some(name) && !dupes.contains(&name) {
            dupes.push(name);
        }
    }
    if !dupes.is_empty() {
        return Err(failure(format!(
            "entry names are not unique: {}",
            dupes.join(", ")
        )));
    }

    let core = obj(vec![("entries", Json::List(entries.clone()))]);
    let source_snapshot_id = format!("sha256:{}", hash::sha256_hex(core.canonical().as_bytes()));
    let entry_count = entries.len();
    let malformed_count = entries
        .iter()
        .filter(|e| {
            e.get("verify")
                .and_then(|v| v.get("verdict"))
                .and_then(Json::as_str)
                != Some("well-formed")
        })
        .count();
    let document = obj(vec![
        ("format", Json::Str(TASK_EXPORT_FORMAT.to_string())),
        (
            "snapshot",
            obj(vec![
                ("generated_at", Json::Str(generated_at.to_string())),
                ("census_tool", Json::Str(TASK_CENSUS_TOOL.to_string())),
                ("census_version", Json::Str(TASK_CENSUS_VERSION.to_string())),
                ("source_snapshot_id", Json::Str(source_snapshot_id.clone())),
            ]),
        ),
        ("entries", Json::List(entries)),
        (
            "summary",
            obj(vec![("task_count", Json::Int(entry_count as i64))]),
        ),
    ]);
    let text = format!("{}\n", document.pretty());
    if let Some(parent) = out_path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)
            .map_err(|e| failure(format!("write {}: {e}", out_path.display())))?;
    }
    std::fs::write(out_path, text)
        .map_err(|e| failure(format!("write {}: {e}", out_path.display())))?;
    Ok(TaskExportOutcome {
        summary_line: format!(
            "export-cron-tasks: {entry_count} task definitions censused \
             ({malformed_count} malformed), snapshot {source_snapshot_id}"
        ),
        entry_count,
        malformed_count,
        source_snapshot_id,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_sorts_keys_recursively() {
        let value = obj(vec![
            ("b", Json::Int(2)),
            ("a", obj(vec![("z", Json::Null), ("m", Json::Bool(true))])),
        ]);
        assert_eq!(value.canonical(), "{\"a\":{\"m\":true,\"z\":null},\"b\":2}");
    }

    #[test]
    fn pretty_matches_the_python_indent_layout() {
        let value = obj(vec![
            ("format", Json::Str("x/1".to_string())),
            (
                "entries",
                Json::List(vec![obj(vec![("kind", Json::Str("task".to_string()))])]),
            ),
            ("empty", obj(vec![])),
            ("issues", str_list(&["one".to_string()])),
        ]);
        let expected = "{\n  \"format\": \"x/1\",\n  \"entries\": [\n    {\n      \"kind\": \"task\"\n    }\n  ],\n  \"empty\": {},\n  \"issues\": [\n    \"one\"\n  ]\n}";
        assert_eq!(value.pretty(), expected);
    }

    #[test]
    fn escaping_uses_python_short_forms() {
        let mut out = String::new();
        escape_json_string(&mut out, "a\"b\\c\nd\u{08}e\u{0c}f\u{01}gé");
        assert_eq!(out, "\"a\\\"b\\\\c\\nd\\be\\ff\\u0001gé\"");
    }

    #[test]
    fn scalar_folds_continuations_and_unquotes() {
        let fm = "title: >\n  A folded\n  title here\nnext: 1";
        assert_eq!(
            top_scalar(fm, "title"),
            Some("A folded title here".to_string())
        );
        let fm2 = "owner: 'goal:some-slug'";
        assert_eq!(top_scalar(fm2, "owner"), Some("goal:some-slug".to_string()));
        // A sibling line is never a continuation at indent 0.
        let fm3 = "id: abc\ntitle: later";
        assert_eq!(top_scalar(fm3, "id"), Some("abc".to_string()));
    }

    #[test]
    fn block_map_carries_lists_and_filters_nothing() {
        let fm = "id: x\nschedule:\n  kind: weekly\n  dow: [Tue, Fri]\n  time: '09:30'\nmetadata:\n  content_label: nsfw";
        let schedule = block_map(fm, "schedule");
        assert_eq!(map_get(&schedule, "kind"), Some("weekly"));
        assert_eq!(map_get(&schedule, "dow"), Some("Tue, Fri"));
        assert_eq!(map_get(&schedule, "time"), Some("09:30"));
        let metadata = block_map(fm, "metadata");
        assert_eq!(map_get(&metadata, "content_label"), Some("nsfw"));
    }

    #[test]
    fn block_map_with_an_inline_value_is_empty() {
        // `schedule: something` never opens a block in the
        // original; the map is empty.
        let fm = "schedule: daily\n  kind: daily";
        assert!(block_map(fm, "schedule").is_empty());
    }

    #[test]
    fn repr_quote_choice_matches_python() {
        assert_eq!(py_repr("plain"), "'plain'");
        assert_eq!(py_repr("it's"), "\"it's\"");
        assert_eq!(py_repr("say \"hi\""), "'say \"hi\"'");
        assert_eq!(py_repr("back\\slash"), "'back\\\\slash'");
    }

    #[test]
    fn split_frontmatter_requires_the_leading_block() {
        assert_eq!(split_frontmatter("---\nid: x\n---\nbody"), Some("id: x"));
        assert_eq!(split_frontmatter("id: x\n---\nbody"), None);
        assert_eq!(
            split_frontmatter("\u{feff}---\nid: x\n---\n"),
            Some("id: x")
        );
    }
}
