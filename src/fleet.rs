//! Fleet discovery: who the members are, what is installed,
//! and what their cards claim — from files only. Live truth is
//! [`crate::client`]'s job; this module never spawns a member.
//!
//! The roster is parsed from the fleet MANIFEST (per-member
//! section headings + the closing table), never hardcoded: a
//! member joins the roll by being recorded in the manifest and
//! installed under /opt, not by a code change here. Any /opt
//! directory carrying an agent card that the manifest does not
//! name is still reported, tagged `opt-card`, so the census
//! cannot silently miss a card-bearing install (gunsmith itself
//! appears this way until its manifest entry lands).
//!
//! A member root may also host CO-LOCATED servers: further
//! servers installed under the same /opt home, each declared
//! by its own card pair under the root's specs dir
//! (`<root>/specs/<name>/agent-card.json`). Discovery enrols
//! each as a full member hanging off the root (see
//! [`Member::root`]): its own invocation, card, and census,
//! the root's install home and repo of record. A specs
//! subdirectory without an agent card is not a declaration.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::Config;

/// One roster line parsed from the manifest.
#[derive(Debug, Clone, PartialEq)]
pub struct RosterEntry {
    pub name: String,
    pub commit: Option<String>,
    pub note: Option<String>,
    /// Named in the manifest's closing table — the fleet's own
    /// accounting of record, which lists members that are named
    /// but not (yet) installed; a table row anchors by itself.
    pub table_listed: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum InstallState {
    Installed,
    DirEmpty,
    NoDir,
}

impl InstallState {
    pub fn as_str(&self) -> &'static str {
        match self {
            InstallState::Installed => "installed",
            InstallState::DirEmpty => "dir-empty",
            InstallState::NoDir => "no-dir",
        }
    }
}

/// File-level facts about one member's agent card.
#[derive(Debug, Clone)]
pub struct CardFacts {
    pub path: Option<PathBuf>,
    /// present | stale-suspect | missing | malformed | disagreeing
    pub state: String,
    pub reasons: Vec<String>,
    pub value: Option<crate::card::AgentCard>,
    /// stdio | cli | socket-activated | … (from the card)
    pub interface: Option<String>,
    /// The interface class the card's extension params declare
    /// (`params.interface`: mcp | cli | lsp | …), when the card
    /// names one. Distinct from `interface` above, which is the
    /// launch transport of record: an LSP member's transport is
    /// stdio, but probing it with MCP stdio framing deadlocks —
    /// the server waits for an LSP header block, the probe waits
    /// for a response (beckett, 2026-12-21 stale-card sweep).
    pub declared_interface: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Member {
    pub name: String,
    /// manifest | opt-card | colocated
    pub roster_source: String,
    pub manifest_commit: Option<String>,
    pub manifest_note: Option<String>,
    pub opt_dir: PathBuf,
    pub install_state: InstallState,
    pub bins: Vec<String>,
    pub card: CardFacts,
    pub server_json: Option<Value>,
    pub server_json_path: Option<PathBuf>,
    /// The member root hosting this member, when this member
    /// is a co-located server declared under that root's specs
    /// dir; None for root members.
    pub root: Option<String>,
    /// The co-located servers this root hosts (root members
    /// only; empty for co-located members themselves).
    pub colocated: Vec<String>,
    /// The directory holding this member's card pair:
    /// `<opt_dir>/specs` for a root member,
    /// `<opt_dir>/specs/<name>` for a co-located server.
    pub specs_dir: PathBuf,
}

pub struct Fleet {
    pub manifest_found: bool,
    pub members: Vec<Member>,
}

/// Parse the roster out of the manifest text: per-member section
/// headings (`### name — …`, `### 7.2 name — …`, rename arrows)
/// plus the closing table's rows (which carry source commits).
pub fn parse_roster(manifest: &str) -> Vec<RosterEntry> {
    let mut entries: Vec<RosterEntry> = Vec::new();
    let mut in_closing_table = false;
    for line in manifest.lines() {
        if line.starts_with("## ") {
            in_closing_table = line.starts_with("## 2.");
        }
        if (line.starts_with("### ") || line.starts_with("#### ")) && !in_closing_table {
            if let Some((name, note)) = parse_heading(line) {
                upsert(&mut entries, name, None, note, false);
            }
            continue;
        }
        if in_closing_table
            && line.starts_with('|')
            && let Some((name, commit)) = parse_table_row(line)
        {
            upsert(&mut entries, name, commit, None, true);
        }
    }
    // The spine-transcode → spina rename: the old name's /opt home
    // is an empty shell; the roll carries the new name only.
    if entries.iter().any(|e| e.name == "spina") {
        entries.retain(|e| e.name != "spine-transcode");
    }
    entries
}

fn upsert(
    entries: &mut Vec<RosterEntry>,
    name: String,
    commit: Option<String>,
    note: Option<String>,
    table_listed: bool,
) {
    if let Some(e) = entries.iter_mut().find(|e| e.name == name) {
        if commit.is_some() {
            e.commit = commit;
        }
        if e.note.is_none() {
            e.note = note;
        }
        e.table_listed |= table_listed;
    } else {
        entries.push(RosterEntry {
            name,
            commit,
            note,
            table_listed,
        });
    }
}

/// A plausible member name: lowercase alnum + hyphens.
fn plausible(name: &str) -> bool {
    name.len() >= 3
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        && name.chars().next().is_some_and(|c| c.is_ascii_lowercase())
}

/// `### 10.1 buccaneer — AWAITING SUDO` → ("buccaneer", note).
/// `### spine-transcode → **spina** — QUEUED` → ("spina", note).
fn parse_heading(line: &str) -> Option<(String, Option<String>)> {
    let text = line.trim_start_matches('#').trim();
    // Drop leading numbering tokens ("7.2", "10.1", "9.").
    let mut rest = text;
    loop {
        let tok = rest.split_whitespace().next()?;
        let numeric = tok.contains(|c: char| c.is_ascii_digit())
            && tok.chars().all(|c| c.is_ascii_digit() || c == '.');
        if numeric {
            rest = rest[tok.len()..].trim_start();
        } else {
            break;
        }
    }
    // Rename arrows: the member is the name after the arrow.
    if let Some(idx) = rest.rfind('\u{2192}') {
        rest = rest[idx + '\u{2192}'.len_utf8()..].trim_start();
    }
    let raw = rest.split_whitespace().next()?;
    let name = raw
        .trim_matches(|c| c == '*' || c == '`' || c == '(' || c == ')')
        .to_lowercase();
    if !plausible(&name) {
        return None;
    }
    let note = rest[raw.len()..]
        .trim_start_matches(['\u{2014}', '-', ':', ' '])
        .trim()
        .to_string();
    Some((name, if note.is_empty() { None } else { Some(note) }))
}

/// `| mesmer | installed | mesmer | ef97f0a7 |` → ("mesmer", "ef97f0a7").
/// `| spine-transcode (spina) | …` → ("spina", commit).
fn parse_table_row(line: &str) -> Option<(String, Option<String>)> {
    let cells: Vec<&str> = line.split('|').collect();
    if cells.len() < 5 {
        return None;
    }
    let cell = cells[1].trim();
    if cell.eq_ignore_ascii_case("member") || cell.starts_with("---") {
        return None;
    }
    // "spine-transcode (spina)": the parenthetical is the live name.
    let name = if let Some(open) = cell.find('(') {
        cell[open + 1..].trim_end_matches(')').trim().to_lowercase()
    } else {
        cell.trim_matches(|c| c == '*' || c == '`').to_lowercase()
    };
    if !plausible(&name) {
        return None;
    }
    let commit = cells[4].trim().trim_matches('`').trim().to_string();
    let commit = if commit.is_empty() || commit == "\u{2014}" || commit == "-" {
        None
    } else {
        Some(commit)
    };
    Some((name, commit))
}

/// A member section's status note: the first word after any
/// leading marks is one of the manifest's status words.
fn note_is_status(note: Option<&str>) -> bool {
    const STATUS: &[&str] = &[
        "QUEUED",
        "INSTALLED",
        "AWAITING",
        "PENDING",
        "STOPPED",
        "FAILED",
        "NAMED",
        "HELD",
        "COMPLETE",
        "VERIFIED",
        "SMOKED",
        "CONFIRMED",
        "PRESENT",
        "RESOLVED",
        "MIGRATED",
    ];
    let Some(note) = note else { return false };
    let word = note
        .trim_start_matches(|c: char| !c.is_ascii_alphabetic())
        .split(|c: char| !c.is_ascii_alphabetic())
        .next()
        .unwrap_or("")
        .to_ascii_uppercase();
    STATUS.contains(&word.as_str())
}

/// Locate a member's repo mirror: exact name, then first-letter
/// capitalised (Diver), across the mirror roots.
pub fn find_mirror(cfg: &Config, name: &str) -> Option<PathBuf> {
    let mut variants = vec![name.to_string()];
    let mut cap = name.to_string();
    if let Some(first) = cap.get_mut(0..1) {
        first.make_ascii_uppercase();
    }
    if cap != name {
        variants.push(cap);
    }
    for root in &cfg.mirror_roots {
        for v in &variants {
            let p = root.join(v);
            if p.is_dir() {
                return Some(p);
            }
        }
    }
    None
}

fn read_json(path: &Path) -> Result<Value, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("read: {e}"))?;
    serde_json::from_str(&text).map_err(|e| format!("parse: {e}"))
}

fn file_mtime(path: &Path) -> Option<std::time::SystemTime> {
    std::fs::metadata(path).ok().and_then(|m| m.modified().ok())
}

/// File-level card checks (the census's view; live disagreement
/// is card_verify's deeper check).
fn card_facts(
    specs_dir: &Path,
    opt_dir: &Path,
    bins: &[String],
    server_json: &Option<Value>,
) -> CardFacts {
    let path = specs_dir.join("agent-card.json");
    if !path.exists() {
        return CardFacts {
            path: None,
            state: "missing".to_string(),
            reasons: vec!["no specs/agent-card.json".to_string()],
            value: None,
            interface: None,
            declared_interface: None,
        };
    }
    let raw = match read_json(&path) {
        Ok(v) => v,
        Err(e) => {
            return CardFacts {
                path: Some(path),
                state: "malformed".to_string(),
                reasons: vec![e],
                value: None,
                interface: None,
                declared_interface: None,
            };
        }
    };
    // The card is held in its typed form (the schema of
    // record): JSON that parses but does not fit the card
    // model is malformed as a card.
    let value = match crate::card::AgentCard::from_value(&raw) {
        Ok(c) => c,
        Err(e) => {
            return CardFacts {
                path: Some(path),
                state: "malformed".to_string(),
                reasons: vec![format!("card does not fit the typed card model: {e}")],
                value: None,
                interface: None,
                declared_interface: None,
            };
        }
    };
    let mut reasons: Vec<String> = Vec::new();
    let mut disagreeing = false;
    let params = crate::card::extension_params(&value);
    let interface = params
        .and_then(|p| p.invocation.as_ref())
        .and_then(|i| i.transport.clone())
        .filter(|t| !t.is_empty())
        .or_else(|| params.and_then(|p| p.interface.clone()));
    // Invocation paths named in the card must exist.
    if let Some(cmd) = params
        .and_then(|p| p.invocation.as_ref())
        .map(|i| i.command.as_str())
    {
        for tok in cmd.split_whitespace() {
            if tok.starts_with('/') && !Path::new(tok).exists() {
                disagreeing = true;
                reasons.push(format!("invocation path does not exist: {tok}"));
            }
        }
    }
    // Card version vs server.json version (the join invariant).
    if let (Some(cv), Some(sj)) = (value.version_opt(), server_json)
        && let Some(sv) = sj.get("version").and_then(Value::as_str)
        && cv != sv
    {
        disagreeing = true;
        reasons.push(format!("card version {cv} != server.json version {sv}"));
    }
    // Registry name vs server.json name.
    if let (Some(rn), Some(sj)) = (params.and_then(|p| p.registry_name.as_deref()), server_json)
        && let Some(sn) = sj.get("name").and_then(Value::as_str)
        && rn != sn
    {
        disagreeing = true;
        reasons.push(format!("card registryName {rn} != server.json name {sn}"));
    }
    // Staleness suspect: the card predates the newest binary.
    let mut state = if disagreeing {
        "disagreeing"
    } else {
        "present"
    };
    if state == "present"
        && let (Some(card_t), Some(bin_t)) = (
            file_mtime(&path),
            bins.iter()
                .filter_map(|b| file_mtime(&opt_dir.join("bin").join(b)))
                .max(),
        )
        && card_t < bin_t
    {
        state = "stale-suspect";
        reasons.push("card is older than the newest binary in bin/".to_string());
    }
    let declared_interface = params
        .and_then(|p| p.interface.clone())
        .filter(|s| !s.is_empty());
    CardFacts {
        path: Some(path),
        state: state.to_string(),
        reasons,
        value: Some(value),
        interface,
        declared_interface,
    }
}

/// Discover the whole fleet from files.
pub fn discover(cfg: &Config) -> Fleet {
    let manifest_text = std::fs::read_to_string(&cfg.manifest_path).ok();
    let mut roster: Vec<RosterEntry> = manifest_text
        .as_deref()
        .map(parse_roster)
        .unwrap_or_default();
    // Keep only roster names anchored in reality (an /opt dir, a
    // mirror, a source commit from the closing table, a row in
    // the closing table itself, or a status-bearing section
    // heading) — section prose is not a member. The manifest's
    // member sections all carry a status note ("— QUEUED",
    // "— ✅ INSTALLED + SMOKED", "— ⏳ AWAITING SUDO"); prose
    // subsections ("PATH wiring", "Final accounting") do not.
    let anchored: BTreeSet<String> = roster
        .iter()
        .filter(|e| {
            e.commit.is_some()
                || e.table_listed
                || note_is_status(e.note.as_deref())
                || cfg.opt_root.join(&e.name).is_dir()
                || find_mirror(cfg, &e.name).is_some()
        })
        .map(|e| e.name.clone())
        .collect();
    roster.retain(|e| anchored.contains(&e.name));

    let mut members: Vec<Member> = Vec::new();
    let mut rostered: BTreeSet<String> = BTreeSet::new();
    for entry in &roster {
        rostered.insert(entry.name.clone());
        members.push(member_facts(cfg, entry, "manifest"));
    }
    // Card-bearing /opt dirs the manifest does not name.
    if let Ok(read) = std::fs::read_dir(&cfg.opt_root) {
        let mut extra: Vec<String> = read
            .flatten()
            .filter_map(|d| {
                let name = d.file_name().to_string_lossy().to_string();
                if rostered.contains(&name) {
                    return None;
                }
                if d.path().join("specs").join("agent-card.json").exists() {
                    Some(name)
                } else {
                    None
                }
            })
            .collect();
        extra.sort();
        for name in extra {
            let entry = RosterEntry {
                name,
                commit: None,
                note: None,
                table_listed: false,
            };
            members.push(member_facts(cfg, &entry, "opt-card"));
        }
    }
    // Co-located servers declared under the enrolled roots'
    // specs dirs. A name already enrolled (any source) wins:
    // a co-located declaration of the same name is skipped,
    // never duplicated.
    let root_count = members.len();
    let mut enrolled: BTreeSet<String> = members.iter().map(|m| m.name.clone()).collect();
    let mut colocated: Vec<Member> = Vec::new();
    for root in members.iter().take(root_count) {
        if root.install_state == InstallState::NoDir {
            continue;
        }
        let specs = root.opt_dir.join("specs");
        let Ok(read) = std::fs::read_dir(&specs) else {
            continue;
        };
        let mut subs: Vec<String> = read
            .flatten()
            .filter_map(|d| {
                if !d.path().is_dir() {
                    return None;
                }
                let name = d.file_name().to_string_lossy().to_string();
                if !plausible(&name) || enrolled.contains(&name) {
                    return None;
                }
                if d.path().join("agent-card.json").exists() {
                    Some(name)
                } else {
                    None
                }
            })
            .collect();
        subs.sort();
        for name in subs {
            enrolled.insert(name.clone());
            colocated.push(colocated_facts(root, &name));
        }
    }
    // Roots name their co-located servers: the root is
    // enrolled once, the servers hang off it.
    for member in members.iter_mut().take(root_count) {
        let root_name = member.name.clone();
        member.colocated = colocated
            .iter()
            .filter(|m| m.root.as_deref() == Some(root_name.as_str()))
            .map(|m| m.name.clone())
            .collect();
    }
    members.extend(colocated);
    Fleet {
        manifest_found: manifest_text.is_some(),
        members,
    }
}

fn member_facts(cfg: &Config, entry: &RosterEntry, source: &str) -> Member {
    let opt_dir = cfg.opt_root.join(&entry.name);
    let dir_present = opt_dir.is_dir();
    let mut bins: Vec<String> = Vec::new();
    if dir_present && let Ok(read) = std::fs::read_dir(opt_dir.join("bin")) {
        bins = read
            .flatten()
            .filter(|d| d.path().is_file())
            .map(|d| d.file_name().to_string_lossy().to_string())
            .collect();
        bins.sort();
    }
    let install_state = if !dir_present {
        InstallState::NoDir
    } else if bins.is_empty() {
        InstallState::DirEmpty
    } else {
        InstallState::Installed
    };
    let specs_dir = opt_dir.join("specs");
    let server_json_path = specs_dir.join("server.json");
    let server_json = if server_json_path.exists() {
        read_json(&server_json_path).ok()
    } else {
        None
    };
    let card = card_facts(&specs_dir, &opt_dir, &bins, &server_json);
    Member {
        name: entry.name.clone(),
        roster_source: source.to_string(),
        manifest_commit: entry.commit.clone(),
        manifest_note: entry.note.clone(),
        opt_dir,
        install_state,
        bins,
        card,
        server_json,
        server_json_path: if server_json_path.exists() {
            Some(server_json_path)
        } else {
            None
        },
        root: None,
        colocated: Vec::new(),
        specs_dir,
    }
}

/// Facts for one co-located server: a server declared by a
/// card pair under a member root's specs dir
/// (`<root>/specs/<name>/`). It shares the root's install home
/// (opt_dir, bin/) but carries its own card, server.json, and
/// invocation; its repo of record is the root's repo.
fn colocated_facts(root: &Member, name: &str) -> Member {
    let specs_dir = root.opt_dir.join("specs").join(name);
    let server_json_path = specs_dir.join("server.json");
    let server_json = if server_json_path.exists() {
        read_json(&server_json_path).ok()
    } else {
        None
    };
    // The server's own binary: the basename of its card's
    // invocation command, when that file sits in the root's
    // bin/. No binary -> no bins -> dir-empty, so regeneration
    // refuses by name and the card facts flag the missing
    // invocation path: a declaration pointing at a missing
    // binary fails closed at both gates.
    let mut bins: Vec<String> = Vec::new();
    if let Ok(raw) = read_json(&specs_dir.join("agent-card.json"))
        && let Ok(card) = crate::card::AgentCard::from_value(&raw)
        && let Some(base) = crate::card::extension_params(&card)
            .and_then(|p| p.invocation.as_ref())
            .and_then(|i| Path::new(&i.command).file_name())
    {
        let base = base.to_string_lossy().to_string();
        if root.opt_dir.join("bin").join(&base).is_file() {
            bins.push(base);
        }
    }
    let install_state = if bins.is_empty() {
        InstallState::DirEmpty
    } else {
        InstallState::Installed
    };
    let card = card_facts(&specs_dir, &root.opt_dir, &bins, &server_json);
    Member {
        name: name.to_string(),
        roster_source: "colocated".to_string(),
        manifest_commit: None,
        manifest_note: None,
        opt_dir: root.opt_dir.clone(),
        install_state,
        bins,
        card,
        server_json,
        server_json_path: if server_json_path.exists() {
            Some(server_json_path)
        } else {
            None
        },
        root: Some(root.name.clone()),
        colocated: Vec::new(),
        specs_dir,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE_MANIFEST: &str = "\
# OPT FLEET INSTALL — MANIFEST

## 1. Per-member sections

### alpha — QUEUED (chain 2)
### spine-transcode → **spina** — QUEUED (chain 2, last Rust step)
### 7.2 beta — INSTALLED + VERIFIED
## 2. Closing table

| Member | State | Binary(ies) in /opt | Source commit |
|---|---|---|---|
| alpha | installed + smoked | alpha | aaaa1111 |
| spina | installed | spina | bbbb2222 |
| beta | installed | beta | cccc3333 |

## 3. Smoke method
";

    #[test]
    fn roster_parses_headings_arrows_and_table() {
        let roster = parse_roster(FIXTURE_MANIFEST);
        let names: Vec<&str> = roster.iter().map(|e| e.name.as_str()).collect();
        assert!(names.contains(&"alpha"), "{names:?}");
        assert!(names.contains(&"beta"), "{names:?}");
        assert!(names.contains(&"spina"), "{names:?}");
        assert!(!names.contains(&"spine-transcode"), "{names:?}");
        let alpha = roster.iter().find(|e| e.name == "alpha").unwrap();
        assert_eq!(alpha.commit.as_deref(), Some("aaaa1111"));
    }

    #[test]
    fn plausible_rejects_prose() {
        assert!(!plausible("Harvest"));
        assert!(!plausible("two words"));
        assert!(plausible("gguf-radar"));
    }
}
