//! Catalog generation: census JSON in, sharded Markdown catalog out.
//!
//! Input is a census of the fleet-skills-audit shape (today the
//! skills audit's SKILLS-MANIFEST.json; a gunsmith skill_census
//! export of the same shape drops in unchanged). Output per scope
//! (`sfw`, `nsfw` — separate artefacts, never merged, Bloch law):
//! `_index.md` + one shard per category present (sub-sharded over
//! SHARD_MAX entries), plus a `catalog.json` machine sidecar.
//! The catalog is a DERIVED artefact: regenerate, never hand-edit.

use crate::json::{self, Value};
use crate::sha256::sha256_hex;
use crate::text::{collapse_ws, oneline, terms};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

pub const SHARD_MAX: usize = 32;
const DESC_LIMIT: usize = 140;

// Frozen intent taxonomy v1. Order is the assignment tie-break order.
// (id, title, index blurb, index cues, assignment keywords)
/// One frozen-taxonomy category: (id, title, index blurb, index cues,
/// assignment keywords).
pub type TaxonomyEntry = (
    &'static str,
    &'static str,
    &'static str,
    &'static [&'static str],
    &'static [&'static str],
);

pub const TAXONOMY: &[TaxonomyEntry] = &[
    (
        "fleet-members",
        "Fleet members & MCP tools",
        "estate MCP servers & fleet tools by name (fathom, spina, bloch, bunker…): installs, cards, gates",
        &[
            "mcp",
            "server",
            "fleet",
            "install of record",
            "agent card",
            "tools/list",
        ],
        &[
            "mcp",
            "server",
            "fleet",
            "trim",
            "freeze",
            "token",
            "nanolize",
            "sizecensus",
        ],
    ),
    (
        "code-craft",
        "Code craft & language style",
        "writing/reviewing code in a named language or stack: tiger-style, API design, clippy, LSP, Salesforce/Firebase",
        &[
            "code",
            "style",
            "rust",
            "python",
            "lua",
            "typescript",
            "review",
            "clippy",
            "lsp",
            "api",
            "salesforce",
            "firebase",
        ],
        &[
            "tiger-style",
            "clippy",
            "lsp",
            "salesforce",
            "firebase",
            "firestore",
            "apex",
            "agentscript",
            "soql",
            "visualforce",
            "code review",
            "formal verification",
            "programming",
            "language",
            "codebase",
            "slimming",
            "ui motion",
            "slint",
        ],
    ),
    (
        "extraction-corpus",
        "Extraction, RE & corpus census",
        "extracting/decoding/censusing game files & corpora: intake, rungs, bundle readers, counts, reconciliation",
        &[
            "extract", "corpus", "census", "intake", "rung", "pak", "bundle", "decrypt", "count",
        ],
        &[
            "extract",
            "corpus",
            "census",
            "intake",
            "rung",
            "decrypt",
            "bundle",
            "pak",
            "serializedfile",
            "unity",
            "il2cpp",
            "iostore",
            "mdl",
            "reconcile",
            "count",
        ],
    ),
    (
        "character-animation",
        "Character & animation",
        "characters & motion: rigs, skeletons, animation grammar, cadence, poses, faces, identity lock",
        &[
            "character",
            "rig",
            "animation",
            "animate",
            "pose",
            "skeleton",
            "face",
            "sprite",
            "idle",
            "motion",
        ],
        &[
            "character",
            "rig",
            "animation",
            "animate",
            "pose",
            "skeleton",
            "facial",
            "face",
            "idle",
            "cadence",
            "sprite",
            "bones",
            "blend shape",
            "deformer",
        ],
    ),
    (
        "media-production",
        "Media production pipelines",
        "making media: image/video generation, voice/TTS, transcription, music, manga, stock-asset sourcing",
        &[
            "video",
            "image",
            "voice",
            "audio",
            "transcription",
            "music",
            "midi",
            "manga",
            "generate",
            "sourcing",
        ],
        &[
            "video",
            "image",
            "voice",
            "audio",
            "transcri",
            "music",
            "midi",
            "manga",
            "img2video",
            "tts",
            "sourcing",
            "kenney",
            "polyhaven",
            "openverse",
            "stock",
            "trailer",
            "render",
        ],
    ),
    (
        "game-building",
        "Game building & studio workflow",
        "building games: levels, game feel, UI motion, engines, studio epic/story workflow, playtests",
        &[
            "game",
            "level",
            "godot",
            "engine",
            "ui motion",
            "playtest",
            "epic",
            "story",
            "slint",
        ],
        &[
            "game",
            "level",
            "godot",
            "engine",
            "playtest",
            "epic",
            "stories",
            "juice",
            "scene",
            "slint",
            "ui motion",
            "workbench",
            "jam",
        ],
    ),
    (
        "publishing-release",
        "Publishing & release",
        "shipping: F-Droid, Google Play, crates.io, LuaRocks, MCP registry, publish gates",
        &[
            "publish",
            "release",
            "f-droid",
            "fdroid",
            "google play",
            "crates",
            "luarocks",
            "registry",
            "ship",
        ],
        &[
            "publish",
            "release",
            "f-droid",
            "fdroid",
            "google play",
            "crates.io",
            "luarocks",
            "registry",
            "submission",
            "ship",
        ],
    ),
    (
        "research-writing",
        "Research, writing & voice",
        "named text: drafting in the Owner's voice, stylometry, manuscripts, peer review, writing plans",
        &[
            "write",
            "writing",
            "draft",
            "voice",
            "manuscript",
            "paper",
            "review",
            "research",
            "stylometr",
            "fingerprint",
        ],
        &[
            "writing",
            "draft",
            "voice",
            "manuscript",
            "peer review",
            "stylometr",
            "fingerprint",
            "eigenstyle",
            "paper",
            "journal",
            "author",
        ],
    ),
    (
        "life-and-learning",
        "Life, learning & personal ops",
        "personal ops & learning: courses, teaching, LinkedIn learning, expert signals",
        &["learn", "course", "teach", "lesson", "expert", "linkedin"],
        &[
            "learn",
            "course",
            "teach",
            "linkedin",
            "expert signal",
            "curriculum",
        ],
    ),
    (
        "knowledge-meta",
        "Knowledge, memory & meta",
        "knowledge machinery: memory curation, repo standard, skill trust/authoring, guardrails, process guards",
        &[
            "memory",
            "skill",
            "repo",
            "standard",
            "trust",
            "brainstorm",
            "guard",
            "card",
            "knowledge",
        ],
        &[
            "memory",
            "skill-trust",
            "skill trust",
            "repo standard",
            "brainstorm",
            "guardrail",
            "agent card",
            "curation",
            "knowledge",
            "writing skills",
            "wip guard",
            "job guard",
            "domain name",
            "rdap",
            "registered",
            "markdown table",
            "github",
            "hyperfine",
            "benchmark",
        ],
    ),
];

fn cat_index(id: &str) -> usize {
    TAXONOMY
        .iter()
        .position(|c| c.0 == id)
        .unwrap_or(usize::MAX)
}
fn cat_title(id: &str) -> &str {
    TAXONOMY
        .iter()
        .find(|c| c.0 == id)
        .map(|c| c.1)
        .unwrap_or(id)
}
fn cat_blurb(id: &str) -> &str {
    TAXONOMY
        .iter()
        .find(|c| c.0 == id)
        .map(|c| c.2)
        .unwrap_or(id)
}
pub fn scope_of(skill: &Value) -> &'static str {
    let side = skill.str_or("side").unwrap_or_default();
    let label = skill.str_or("content_label").unwrap_or_default();
    if side == "NTRanch" || label == "nsfw" || label == "nsfw-pure" {
        "nsfw"
    } else {
        "sfw"
    }
}

// ---------------------------------------------------------- frontmatter
/// Parse a YAML scalar whose `key:` is on lines[i]. Handles plain,
/// quoted, folded (>, >-, >+) and literal (|) styles — the subset
/// estate SKILL.md files actually use. Returns (text, next_line).
pub(crate) fn scalar(lines: &[&str], i: usize) -> (String, usize) {
    let raw = lines[i]
        .split_once(':')
        .map(|(_, v)| v)
        .unwrap_or("")
        .trim()
        .to_string();
    if matches!(raw.as_str(), ">" | ">-" | ">+" | "|" | "|-" | "|+") {
        let folded = raw.starts_with('>');
        let mut parts = Vec::new();
        let mut j = i + 1;
        while j < lines.len() && (lines[j].starts_with([' ', '\t']) || lines[j].trim().is_empty()) {
            parts.push(lines[j].trim().to_string());
            j += 1;
        }
        let joined = parts
            .iter()
            .filter(|p| !p.is_empty())
            .cloned()
            .collect::<Vec<_>>()
            .join(if folded { " " } else { "\n" });
        return (joined, j);
    }
    if (raw.starts_with('"') || raw.starts_with('\'')) && raw.len() >= 2 {
        let q = raw.chars().next().unwrap();
        if raw.ends_with(q) && raw.len() > 1 {
            return (raw[1..raw.len() - 1].to_string(), i + 1);
        }
        let mut parts = vec![raw[1..].to_string()];
        let mut j = i + 1;
        while j < lines.len() {
            parts.push(lines[j].trim().to_string());
            if lines[j].trim().ends_with(q) {
                break;
            }
            j += 1;
        }
        let joined = parts.join(" ");
        return (joined.trim_end_matches(q).to_string(), j + 1);
    }
    let mut parts = vec![raw];
    let mut j = i + 1;
    while j < lines.len() && lines[j].starts_with([' ', '\t']) && !lines[j].trim().is_empty() {
        parts.push(lines[j].trim().to_string());
        j += 1;
    }
    (parts.join(" "), j)
}

/// (description, source) from a SKILL.md; source is "frontmatter",
/// "fallback" (first substantive paragraph / heading), or "none".
pub fn read_description(path: &Path) -> (String, &'static str) {
    let text = match crate::text::read_text(path) {
        Ok(t) => t,
        Err(_) => return (String::new(), "none"),
    };
    if let Some(rest) = text.strip_prefix("---")
        && let Some(end) = rest.find("\n---")
    {
        {
            let block = &rest[..end];
            let lines: Vec<&str> = block.lines().collect();
            for (i, ln) in lines.iter().enumerate() {
                let t = ln.trim_start();
                if t.starts_with("description") && t[11..].trim_start().starts_with(':') {
                    let (desc, _) = scalar(&lines, i);
                    let desc = collapse_ws(&desc);
                    if !desc.is_empty() {
                        return (desc, "frontmatter");
                    }
                }
            }
        }
    }
    // Fallback for the no-frontmatter skills: the first prose
    // paragraph of the body (up to ~400 chars). A single tagline
    // line starved the catalog for these skills — their entries
    // carried almost no searchable description.
    let mut heading = String::new();
    let mut para = String::new();
    for ln in text.lines() {
        let s = ln.trim();
        if s.starts_with("```") {
            break;
        }
        if s.is_empty() {
            if !para.is_empty() {
                break;
            }
            continue;
        }
        if s.starts_with("---")
            || s.starts_with("name:")
            || s.starts_with("description:")
            || s.starts_with('|')
            || s.starts_with('-')
            || s.starts_with('>')
        {
            continue;
        }
        if s.starts_with('#') {
            if heading.is_empty() {
                heading = s.trim_start_matches('#').trim().to_string();
            }
            continue;
        }
        if !para.is_empty() {
            para.push(' ');
        }
        para.push_str(s);
        if para.chars().count() >= 400 {
            break;
        }
    }
    let para: String = collapse_ws(&para).chars().take(400).collect();
    if para.chars().count() >= 40 {
        (para, "fallback")
    } else if heading.is_empty() {
        (String::new(), "none")
    } else {
        (heading, "fallback")
    }
}

/// The catalog's description hash: first 12 hex chars of the
/// SHA-256 of the description text an entry was generated from.
/// One definition, used at generation and at lookup (staleness).
pub fn desc_hash_of(desc: &str) -> String {
    sha256_hex(desc.as_bytes())[..12].to_string()
}

/// Staleness predicate for one catalog entry: re-read the live
/// SKILL.md at `path`, recompute its description hash, compare
/// against the hash the catalog was generated from. None when the
/// live file cannot be read (the check itself is unavailable —
/// reported as unknown, never as fresh).
pub fn desc_is_stale(path: &Path, stored_hash: &str) -> Option<bool> {
    if crate::text::read_text(path).is_err() {
        return None;
    }
    let (desc, _) = read_description(path);
    Some(desc_hash_of(&desc) != stored_hash)
}

/// The `description:` scalar of a sibling skill.yaml, when the file
/// exists and carries one. skill.yaml descriptions are a second,
/// sometimes divergent text from the SKILL.md frontmatter — the
/// trigger mining reads both.
fn read_yaml_description(path: &Path) -> Option<String> {
    let text = crate::text::read_text(path).ok()?;
    let lines: Vec<&str> = text.lines().collect();
    for (i, ln) in lines.iter().enumerate() {
        let t = ln.trim_start();
        if t.starts_with("description") && t[11..].trim_start().starts_with(':') {
            let (desc, _) = scalar(&lines, i);
            let desc = collapse_ws(&desc);
            if !desc.is_empty() {
                return Some(desc);
            }
        }
    }
    None
}

/// Trigger-frame glue: words that frame a trigger clause ("the Owner
/// asks to…", "the user wants…") without naming the task itself.
/// Removed before a sub-phrase can become an alias.
const TRIGGER_GLUE: &[&str] = &[
    "matt", "owner", "user", "asks", "ask", "asked", "wants", "want", "working", "work", "says",
    "say", "said", "requests", "request", "needs", "need", "make", "makes", "gets", "get", "goes",
    "going", "feels", "feel",
];

/// Extract alias phrases from one description's "use when" /
/// "trigger when" clause. The clause runs from the marker to the
/// next sentence break (a period followed by an uppercase letter)
/// or the end of the text; it is split into sub-phrases on commas,
/// semicolons, "or", and slashes. A sub-phrase becomes an alias
/// when at least two content tokens survive glue removal. Output
/// is deterministic (source order, deduplicated).
fn triggers_from(desc: &str) -> Vec<String> {
    let lower = desc.to_lowercase();
    let start = ["trigger when", "use when"]
        .iter()
        .filter_map(|m| lower.find(m).map(|i| i + m.len()))
        .min();
    let Some(start) = start else {
        return Vec::new();
    };
    let clause = &desc[start.min(desc.len())..];
    let mut end = clause.len();
    let bytes = clause.as_bytes();
    let mut i = 0;
    while i + 1 < bytes.len() {
        if bytes[i] == b'.' && bytes[i + 1] == b' ' {
            let next = clause[i + 2..].chars().next();
            if next.map(|c| c.is_ascii_uppercase()).unwrap_or(false) {
                end = i;
                break;
            }
        }
        i += 1;
    }
    let mut out: Vec<String> = Vec::new();
    for sub in clause[..end].split([',', ';', '/']) {
        for piece in sub.split(" or ") {
            let piece = piece.trim().trim_end_matches('.');
            let toks: Vec<String> = crate::text::terms(piece)
                .into_iter()
                .filter(|t| !TRIGGER_GLUE.contains(&t.as_str()))
                .collect();
            if toks.len() >= 2 {
                let phrase = toks.join(" ");
                if !out.contains(&phrase) {
                    out.push(phrase);
                }
            }
        }
    }
    out
}

/// Alias phrases for one skill, mined from the catalog description
/// of record and (when present) the skill.yaml description — the
/// two texts diverge on most skills that carry both, and trigger
/// language lives in either. Bounded: at most TRIGGER_PHRASES_MAX
/// phrases per skill.
pub const TRIGGER_PHRASES_MAX: usize = 8;

fn extract_triggers(desc: &str, yaml_desc: Option<&str>) -> Vec<String> {
    let mut out = triggers_from(desc);
    if let Some(y) = yaml_desc {
        for p in triggers_from(y) {
            if !out.contains(&p) {
                out.push(p);
            }
        }
    }
    out.truncate(TRIGGER_PHRASES_MAX);
    out
}

// ------------------------------------------------------------- heads
/// A skill's progressive-disclosure HEAD: its own frontmatter
/// verbatim, the body through the end of its first `## ` section,
/// and a generated index of everything deeper (the full text, the
/// references/, the scripts). The default load of a found skill is
/// its head; the full SKILL.md is one explicit step deeper via the
/// index's first line. Body text is capped at HEAD_BODY_CHARS_MAX
/// chars; a truncation is always marked in the head, never silent.
pub const HEAD_BODY_CHARS_MAX: usize = 6000;
pub const INDEX_ENTRIES_MAX: usize = 96;
pub const INDEX_DEPTH_MAX: usize = 4;

/// Traversal budget for one skill directory: at most
/// INDEX_VISIT_MAX entries are ever examined, however big the tree.
pub const INDEX_VISIT_MAX: usize = 4096;

/// Recursive bounded listing of a skill directory: counts every
/// file seen (up to the visit budget) and keeps the first
/// INDEX_ENTRIES_MAX (relative path, bytes) pairs. Directories
/// named `target`/`.git` are build artefacts, not skill content,
/// and are not descended into.
fn dir_index(
    dir: &Path,
    prefix: &str,
    depth: usize,
    kept: &mut Vec<(String, u64)>,
    total: &mut usize,
    visited: &mut usize,
) {
    if depth > INDEX_DEPTH_MAX || *visited >= INDEX_VISIT_MAX {
        return;
    }
    let Ok(rd) = fs::read_dir(dir) else {
        return;
    };
    let mut names: Vec<(String, PathBuf, bool)> = rd
        .filter_map(|e| e.ok())
        .map(|e| {
            (
                e.file_name().to_string_lossy().into_owned(),
                e.path(),
                e.file_type().map(|t| t.is_dir()).unwrap_or(false),
            )
        })
        .collect();
    names.sort();
    for (name, path, is_dir) in names {
        if *visited >= INDEX_VISIT_MAX {
            return;
        }
        *visited += 1;
        let rel = if prefix.is_empty() {
            name.clone()
        } else {
            format!("{prefix}/{name}")
        };
        if is_dir {
            if name != "target" && name != ".git" {
                dir_index(&path, &rel, depth + 1, kept, total, visited);
            }
        } else if rel != "SKILL.md" {
            *total += 1;
            if kept.len() < INDEX_ENTRIES_MAX {
                let size = fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
                kept.push((rel, size));
            }
        }
    }
}

/// Build the head artefact text for one skill from its SKILL.md
/// text. Pure over the text plus the directory listing, so the
/// shape is unit-testable without a census.
pub fn build_head(text: &str, dir: &Path, canonical_path: &str) -> String {
    let (fm, body) = match text.strip_prefix("---") {
        Some(rest) => match rest.find("\n---") {
            Some(end) => {
                let close = end + 4;
                let after = if rest[close..].starts_with('\n') {
                    &rest[close + 1..]
                } else {
                    &rest[close..]
                };
                (format!("---{}", &rest[..close]), after.to_string())
            }
            None => (String::new(), text.to_string()),
        },
        None => (String::new(), text.to_string()),
    };
    // Body head: through the end of the first `## ` section (the
    // second `## ` heading starts the deeper material).
    let mut kept: Vec<&str> = Vec::new();
    let mut h2_seen = 0usize;
    for ln in body.lines() {
        if ln.starts_with("## ") {
            h2_seen += 1;
            if h2_seen == 2 {
                break;
            }
        }
        kept.push(ln);
    }
    let mut body_head = kept.join("\n");
    let mut truncated = false;
    if body_head.chars().count() > HEAD_BODY_CHARS_MAX {
        body_head = body_head.chars().take(HEAD_BODY_CHARS_MAX).collect();
        truncated = true;
    }
    let full_tokens = crate::text::est_tokens(text);
    let mut lines: Vec<String> = Vec::new();
    if !fm.is_empty() {
        lines.push(fm);
        lines.push(String::new());
    }
    if !body_head.is_empty() {
        lines.push(body_head);
    }
    if truncated {
        lines.push(format!(
            "<!-- head truncated at {HEAD_BODY_CHARS_MAX} body chars — the full text is one step deeper -->"
        ));
    }
    lines.push(String::new());
    lines.push("## Deeper in this skill (generated index)".to_string());
    lines.push(String::new());
    lines.push(format!(
        "- full text: {canonical_path} (~{full_tokens} est. tokens)"
    ));
    let mut files: Vec<(String, u64)> = Vec::new();
    let mut total_files = 0usize;
    let mut visited = 0usize;
    dir_index(dir, "", 0, &mut files, &mut total_files, &mut visited);
    files.sort();
    for (rel, size) in &files {
        lines.push(format!("- {rel} — {size} bytes"));
    }
    if total_files > files.len() {
        lines.push(format!(
            "- … and {} more files (index keeps {INDEX_ENTRIES_MAX})",
            total_files - files.len()
        ));
    }
    lines.push(String::new());
    lines.join("\n")
}

// ------------------------------------------------------------ assignment
fn assign(skill: &Value, desc: &str) -> (String, Vec<String>, bool) {
    let name = skill.str_or("name").unwrap_or_default();
    // Negation guard: several stdlib convention skills declare
    // "Explicitly not an MCP tool" — without this, the fleet 'mcp'
    // key claims them. Break the substring before scoring.
    let hay = format!("{} {}", name.replace('-', " "), desc)
        .to_lowercase()
        .replace("not an mcp", "notanmcp")
        .replace("not a mcp", "notamcp");
    let name_hay = name.replace('-', " ");
    let mut scores: Vec<(String, i64)> = Vec::new();
    for (id, _, _, _, keys) in TAXONOMY {
        let mut sc = 0i64;
        for kw in *keys {
            if hay.contains(kw) {
                sc += if name_hay.contains(kw) { 3 } else { 1 };
            }
        }
        scores.push((id.to_string(), sc));
    }
    if skill.str_or("documents").is_some()
        && let Some(s) = scores.iter_mut().find(|(id, _)| id == "fleet-members")
    {
        s.1 += 6;
    }
    let mut best = "knowledge-meta".to_string();
    let mut best_sc = 0i64;
    for (id, sc) in &scores {
        if *sc > best_sc || (*sc == best_sc && sc > &0 && cat_index(id) < cat_index(&best)) {
            best = id.clone();
            best_sc = *sc;
        }
    }
    let unassigned = best_sc == 0;
    if unassigned {
        best = "knowledge-meta".to_string();
    }
    let also: Vec<String> = scores
        .iter()
        .filter(|(id, sc)| *id != best && *sc >= 2 && 3 * *sc >= best_sc)
        .map(|(id, _)| id.clone())
        .take(2)
        .collect();
    (best, also, unassigned)
}

// ------------------------------------------------------------- terms/keys
fn tf_idf_rank(
    tf: &HashMap<String, usize>,
    df: &HashMap<String, usize>,
    n_units: usize,
) -> Vec<String> {
    let mut scored: Vec<(f64, String)> = tf
        .iter()
        .map(|(t, c)| {
            let d = df.get(t).copied().unwrap_or(0) as f64;
            (
                *c as f64 * (1.0 + ((n_units + 1) as f64 / (d + 1.0)).ln()),
                t.clone(),
            )
        })
        .collect();
    scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    scored.into_iter().map(|(_, t)| t).collect()
}

/// Per-unit index Terms, as (name tokens, description terms): the
/// writer stars the name tokens in the index, and routing weights
/// them above description terms — a skill's name is the strongest
/// routing signal there is.
fn unit_terms(units: &[Vec<Entry>]) -> Vec<(Vec<String>, Vec<String>)> {
    let n = units.len();
    let mut name_dfs: HashMap<String, usize> = HashMap::new();
    let mut desc_dfs: HashMap<String, usize> = HashMap::new();
    let mut per: Vec<(HashMap<String, usize>, HashMap<String, usize>)> = Vec::new();
    for u in units {
        let mut ntf = HashMap::new();
        let mut dtf = HashMap::new();
        for e in u {
            for t in HashSet::<String>::from_iter(terms(&e.name.replace('-', " "))) {
                *ntf.entry(t).or_insert(0) += 1;
            }
            for t in HashSet::<String>::from_iter(terms(&e.description)) {
                *dtf.entry(t).or_insert(0) += 1;
            }
        }
        for t in ntf.keys() {
            *name_dfs.entry(t.clone()).or_insert(0) += 1;
        }
        for t in dtf.keys() {
            *desc_dfs.entry(t.clone()).or_insert(0) += 1;
        }
        per.push((ntf, dtf));
    }
    let cap = (n / 2).max(2);
    per.iter()
        .map(|(ntf, dtf)| {
            // Name tokens rank by document frequency FIRST (ascending):
            // a token borne by one unit (a language name in one
            // tiger-style chunk, 'gguf' in one fleet chunk) is exactly
            // what routing must find, and tf-first ranking drowns it
            // under family tokens ('tiger', 'style') borne by all.
            let mut name_ranked: Vec<&String> = ntf
                .keys()
                .filter(|t| name_dfs.get(*t).copied().unwrap_or(0) <= cap)
                .collect();
            name_ranked.sort_by(|a, b| {
                let da = name_dfs.get(*a).copied().unwrap_or(0);
                let db = name_dfs.get(*b).copied().unwrap_or(0);
                da.cmp(&db)
                    .then_with(|| ntf[*b].cmp(&ntf[*a]))
                    .then_with(|| a.cmp(b))
            });
            let names: Vec<String> = name_ranked.into_iter().take(20).cloned().collect();
            let mut descs: Vec<String> = Vec::new();
            for t in tf_idf_rank(dtf, &desc_dfs, n) {
                if descs.len() >= 6 {
                    break;
                }
                if desc_dfs.get(&t).copied().unwrap_or(0) <= cap && !names.contains(&t) {
                    descs.push(t);
                }
            }
            (names, descs)
        })
        .collect()
}

/// Per-entry shard `keys:` — the entry's own distinctive terms
/// (scope-level idf over name+full description), excluding its name
/// tokens: the discriminating vocabulary a searcher can match on.
fn entry_keys(entries: &[Entry]) -> Vec<Vec<String>> {
    let n = entries.len();
    let mut dfs: HashMap<String, usize> = HashMap::new();
    let mut tfs: Vec<HashMap<String, usize>> = Vec::new();
    for e in entries {
        let mut tf = HashMap::new();
        for t in terms(&format!("{} {}", e.name.replace('-', " "), e.description)) {
            *tf.entry(t).or_insert(0) += 1;
        }
        for t in tf.keys() {
            *dfs.entry(t.clone()).or_insert(0) += 1;
        }
        tfs.push(tf);
    }
    entries
        .iter()
        .zip(tfs.iter())
        .map(|(e, tf)| {
            let name_toks: HashSet<String> = terms(&e.name.replace('-', " ")).into_iter().collect();
            tf_idf_rank(tf, &dfs, n)
                .into_iter()
                .filter(|t| {
                    !name_toks.contains(t)
                        && t.chars().filter(|c| c.is_alphanumeric()).count() >= 2
                        && !t.ends_with('-')
                        && !t.ends_with('.')
                })
                .take(7)
                .collect()
        })
        .collect()
}

#[derive(Clone)]
pub struct Entry {
    pub name: String,
    pub description: String,
    pub member: Option<String>,
    pub side: Option<String>,
    pub content_label: Option<String>,
    pub canonical_path: String,
    pub sha256: Option<String>,
    pub desc_hash: String,
    pub desc_source: String,
    pub category: String,
    pub also_in: Vec<String>,
    pub keys: Vec<String>,
    pub triggers: Vec<String>,
    pub skill_dir: PathBuf,
}

pub(crate) fn expand_home(p: &str) -> PathBuf {
    if let Some(rest) = p.strip_prefix("~/")
        && let Some(home) = std::env::var_os("HOME")
    {
        return PathBuf::from(home).join(rest);
    }
    PathBuf::from(p)
}

/// Build catalog entries from the census skills array, grouped by
/// Bloch scope. Returns (by_scope, desc_fallback_count, unassigned_count).
fn build_entries(skills: &[Value]) -> (BTreeMap<&'static str, Vec<Entry>>, usize, usize) {
    let mut by_scope: BTreeMap<&str, Vec<Entry>> = BTreeMap::new();
    let mut fallbacks = 0usize;
    let mut unassigned = 0usize;
    for s in skills {
        let cpath = s.str_or("canonical_path").unwrap_or_default();
        let full_path = expand_home(&cpath);
        let (desc, src) = read_description(&full_path);
        if src != "frontmatter" {
            fallbacks += 1;
        }
        let (cat, also, un) = assign(s, &desc);
        unassigned += un as usize;
        let skill_dir = full_path
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_default();
        let yaml_desc = read_yaml_description(&skill_dir.join("skill.yaml"));
        let e = Entry {
            name: s.str_or("name").unwrap_or_default(),
            description: desc.clone(),
            member: s.str_or("documents"),
            side: s.str_or("side"),
            content_label: s.str_or("content_label"),
            canonical_path: cpath,
            sha256: s.str_or("sha256"),
            desc_hash: desc_hash_of(&desc),
            desc_source: src.to_string(),
            category: cat,
            also_in: also,
            keys: Vec::new(),
            triggers: extract_triggers(&desc, yaml_desc.as_deref()),
            skill_dir,
        };
        by_scope.entry(scope_of(s)).or_default().push(e);
    }
    (by_scope, fallbacks, unassigned)
}

/// Write one scope's shards, index, and sidecar under out_dir/<scope>/.
fn write_scope(
    scope: &str,
    ents: &mut [Entry],
    out_dir: &str,
    date: &str,
    manifest_path: &str,
) -> Result<(), String> {
    {
        let keys = entry_keys(ents);
        for (e, k) in ents.iter_mut().zip(keys) {
            e.keys = k;
        }
        let sdir = Path::new(out_dir).join(scope);
        fs::create_dir_all(&sdir).map_err(|e| format!("mkdir: {e}"))?;
        for old in fs::read_dir(&sdir).map_err(|e| e.to_string())? {
            let p = old.map_err(|e| e.to_string())?.path();
            if p.extension().map(|x| x == "md").unwrap_or(false) {
                fs::remove_file(&p).map_err(|e| e.to_string())?;
            }
        }
        // group into units (sub-shard over SHARD_MAX)
        let mut by_cat: BTreeMap<String, Vec<Entry>> = BTreeMap::new();
        for e in ents.iter() {
            by_cat
                .entry(e.category.clone())
                .or_default()
                .push(e.clone());
        }
        // Cross-listing: an entry also appears in each also-in
        // category's shard (its `also in:` line there points back to
        // the primary). Without the physical copy, following the
        // link could never nominate the skill — the link was a
        // promise the catalog didn't keep.
        let mut copies: Vec<(String, Entry)> = Vec::new();
        for e in ents.iter() {
            for a in &e.also_in {
                if *a != e.category {
                    let mut c = e.clone();
                    c.also_in = vec![e.category.clone()];
                    copies.push((a.clone(), c));
                }
            }
        }
        for (cat, c) in copies {
            by_cat.entry(cat).or_default().push(c);
        }
        let mut units: Vec<(String, String, Vec<Entry>)> = Vec::new();
        for (id, _, _, _, _) in TAXONOMY {
            if let Some(mut members) = by_cat.remove(*id) {
                members.sort_by(|a, b| a.name.cmp(&b.name));
                if members.len() <= SHARD_MAX {
                    units.push((id.to_string(), id.to_string(), members));
                } else {
                    for (i, chunk) in members.chunks(SHARD_MAX).enumerate() {
                        units.push((format!("{id}-{}", i + 1), id.to_string(), chunk.to_vec()));
                    }
                }
            }
        }
        let chunks: Vec<Vec<Entry>> = units.iter().map(|u| u.2.clone()).collect();
        let terms_per = unit_terms(&chunks);
        for ((uid, cat, members), _) in units.iter().zip(terms_per.iter()) {
            let mut lines = vec![
                format!(
                    "# {} — {} scope skill catalog",
                    cat_title(cat),
                    scope.to_uppercase()
                ),
                String::new(),
                "Derived artefact of the fleet skill census — regenerate, never hand-edit."
                    .to_string(),
                format!("Category intent: {}", cat_blurb(cat)),
                String::new(),
            ];
            for e in members {
                lines.push(format!("## {}", e.name));
                lines.push(if e.description.is_empty() {
                    "(no description in census)".to_string()
                } else {
                    oneline(&e.description, DESC_LIMIT)
                });
                let mut meta: Vec<String> = Vec::new();
                if let Some(m) = &e.member {
                    meta.push(format!("member: {m}"));
                }
                if let Some(s) = &e.side {
                    meta.push(format!("side: {s}"));
                }
                if !e.keys.is_empty() {
                    meta.push(format!("keys: {}", e.keys.join(", ")));
                }
                if !e.also_in.is_empty() {
                    meta.push(format!("also in: {}", e.also_in.join(", ")));
                }
                lines.push(format!("— {}", meta.join(" · ")));
                lines.push(String::new());
            }
            fs::write(sdir.join(format!("{uid}.md")), lines.join("\n"))
                .map_err(|e| e.to_string())?;
        }
        // index
        let mut idx = vec![
            format!("# Skill catalog — {} scope", scope.to_uppercase()),
            String::new(),
            "Derived artefact of the fleet skill census — regenerate, never hand-edit.".to_string(),
            format!(
                "Skills in scope: {}{}",
                ents.len(),
                if date.is_empty() {
                    String::new()
                } else {
                    format!(" · generated: {date}")
                }
            ),
            String::new(),
            "Protocol: choose ONE unit by Intent/Terms (Terms with * are skill-name tokens), read only that unit's shard (file <unit>.md),".to_string(),
            "nominate from it. A second shard only via an entry's `also in:` link.".to_string(),
            "Nominations only — never loads, executes, or edits a skill.".to_string(),
            String::new(),
        ];
        for ((uid, cat, members), (names, descs)) in units.iter().zip(terms_per.iter()) {
            idx.push(format!("## {uid} — {} ({})", cat_title(cat), members.len()));
            idx.push(format!("Intent: {}", cat_blurb(cat)));
            // Name tokens carry a '*' suffix: they are borne by an
            // actual skill name in this unit and route at 2x weight.
            let starred: Vec<String> = names.iter().map(|t| format!("{t}*")).collect();
            let mut all = starred;
            all.extend(descs.iter().cloned());
            idx.push(format!("Terms: {}", all.join(" ")));
            idx.push(String::new());
        }
        fs::write(sdir.join("_index.md"), idx.join("\n")).map_err(|e| e.to_string())?;
        // heads: one progressive-disclosure head per skill in this
        // scope, at heads/<name>.md — the default load artefact.
        // The heads tree is regenerated whole, like the shards.
        let hdir = sdir.join("heads");
        if hdir.exists() {
            fs::remove_dir_all(&hdir).map_err(|e| e.to_string())?;
        }
        fs::create_dir_all(&hdir).map_err(|e| format!("mkdir heads: {e}"))?;
        for e in ents.iter() {
            let text = crate::text::read_text(&expand_home(&e.canonical_path))?;
            let head = build_head(&text, &e.skill_dir, &e.canonical_path);
            fs::write(hdir.join(format!("{}.md", e.name)), head).map_err(|e| e.to_string())?;
        }
        // sidecar: one row per shard PLACEMENT (primary + cross-
        // listed copies), each carrying its unit id — the search
        // tool routes on these rows, so a unit's vote comes from
        // the entries it actually contains.
        let entries_json: Vec<Value> = units
            .iter()
            .flat_map(|(uid, _, members)| members.iter().map(move |e| (uid, e)))
            .map(|(uid, e)| {
                Value::Obj(vec![
                    ("name".into(), Value::Str(e.name.clone())),
                    ("unit".into(), Value::Str(uid.clone())),
                    ("description".into(), Value::Str(e.description.clone())),
                    (
                        "member".into(),
                        e.member.clone().map(Value::Str).unwrap_or(Value::Null),
                    ),
                    (
                        "side".into(),
                        e.side.clone().map(Value::Str).unwrap_or(Value::Null),
                    ),
                    (
                        "content_label".into(),
                        e.content_label
                            .clone()
                            .map(Value::Str)
                            .unwrap_or(Value::Null),
                    ),
                    (
                        "canonical_path".into(),
                        Value::Str(e.canonical_path.clone()),
                    ),
                    (
                        "sha256".into(),
                        e.sha256.clone().map(Value::Str).unwrap_or(Value::Null),
                    ),
                    ("desc_hash".into(), Value::Str(e.desc_hash.clone())),
                    ("desc_source".into(), Value::Str(e.desc_source.clone())),
                    ("category".into(), Value::Str(e.category.clone())),
                    (
                        "also_in".into(),
                        Value::Arr(e.also_in.iter().map(|a| Value::Str(a.clone())).collect()),
                    ),
                    (
                        "keys".into(),
                        Value::Arr(e.keys.iter().map(|a| Value::Str(a.clone())).collect()),
                    ),
                    (
                        "triggers".into(),
                        Value::Arr(e.triggers.iter().map(|a| Value::Str(a.clone())).collect()),
                    ),
                    (
                        "head_path".into(),
                        Value::Str(format!("heads/{}.md", e.name)),
                    ),
                ])
            })
            .collect();
        let sidecar = Value::Obj(vec![
            ("scope".into(), Value::Str(scope.to_string())),
            ("generated".into(), Value::Str(date.to_string())),
            (
                "source".into(),
                Value::Str(
                    Path::new(manifest_path)
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned(),
                ),
            ),
            ("entries".into(), Value::Arr(entries_json)),
        ]);
        fs::write(sdir.join("catalog.json"), json::write(&sidecar, 0))
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Generate the full catalog (both scopes) from a census manifest.
/// Contract: input is a census JSON with a `skills` array of the
/// fleet-skills-audit shape; output is the sharded catalog under
/// out_dir. Rejected inputs (unreadable/unparseable manifest, missing
/// skills array) return an error and write nothing.
pub fn run(manifest_path: &str, out_dir: &str, date: &str) -> Result<String, String> {
    let raw = crate::text::read_text(Path::new(manifest_path))?;
    let data = json::parse(&raw).map_err(|e| format!("parse manifest: {e}"))?;
    let skills = data
        .get("skills")
        .and_then(|v| v.as_arr())
        .ok_or("manifest has no skills array")?;
    let total = skills.len();
    let (mut by_scope, fallbacks, unassigned) = build_entries(skills);
    for (scope, ents) in by_scope.iter_mut() {
        write_scope(scope, ents, out_dir, date, manifest_path)?;
    }
    let sfw = by_scope.get("sfw").map(|v| v.len()).unwrap_or(0);
    let nsfw = by_scope.get("nsfw").map(|v| v.len()).unwrap_or(0);
    Ok(format!(
        "skills={total} sfw={sfw} nsfw={nsfw} desc_fallbacks={fallbacks} unassigned_fallback={unassigned}"
    ))
}

#[cfg(test)]
mod tests {
    use super::{build_head, desc_hash_of, extract_triggers, triggers_from};
    use std::path::Path;

    #[test]
    fn triggers_split_on_commas_and_or() {
        let d = "Do a thing. Use when the Owner asks to animate a character, build a clip, \
                 or add motion to any estate character in any medium.";
        let got = triggers_from(d);
        assert!(got.contains(&"animate character".to_string()), "{got:?}");
        assert!(got.contains(&"build clip".to_string()), "{got:?}");
        assert!(got.iter().all(|p| p.split(' ').count() >= 2));
    }

    #[test]
    fn triggers_stop_at_the_next_sentence() {
        let d = "Use when the user wants a rig fixed. Explicitly not a tool for rendering.";
        let got = triggers_from(d);
        assert_eq!(got, vec!["rig fixed".to_string()]);
    }

    #[test]
    fn triggers_absent_without_a_marker() {
        assert!(triggers_from("A plain description with no clause.").is_empty());
    }

    #[test]
    fn triggers_union_both_sources_and_cap() {
        let a = "Use when alpha beta, gamma delta.";
        let b = "Trigger when epsilon zeta.";
        let got = extract_triggers(a, Some(b));
        assert_eq!(got.len(), 3);
        assert!(got.contains(&"epsilon zeta".to_string()));
    }

    #[test]
    fn head_keeps_frontmatter_and_first_section_only() {
        let text = "---\nname: x\ndescription: \"d\"\n---\n# X\n\nintro\n\n## Purpose\n\np1\n\n## Deep\n\np2\n";
        let head = build_head(text, Path::new("/nonexistent-dir"), "~/x/SKILL.md");
        assert!(head.contains("description: \"d\""));
        assert!(head.contains("## Purpose"));
        assert!(!head.contains("## Deep\n"));
        assert!(head.contains("full text: ~/x/SKILL.md"));
    }

    #[test]
    fn head_truncation_is_marked() {
        let body = format!("# T\n\n{}\n", "word ".repeat(4000));
        let head = build_head(&body, Path::new("/nonexistent-dir"), "~/x/SKILL.md");
        assert!(head.contains("head truncated at"));
    }

    #[test]
    fn desc_hash_is_stable_and_sensitive() {
        assert_eq!(desc_hash_of("abc"), desc_hash_of("abc"));
        assert_ne!(desc_hash_of("abc"), desc_hash_of("abc planted"));
        assert_eq!(desc_hash_of("abc").len(), 12);
    }
}
