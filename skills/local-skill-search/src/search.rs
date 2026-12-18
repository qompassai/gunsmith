//! Catalog search: implements the two-read protocol mechanically.
//!
//! 1. Read the scope's `_index.md`; route the task to ONE catalog
//!    unit by weighted, idf-scored overlap with the index's lines.
//! 2. Read that one shard; rank its entries against the task.
//! 3. Read a second shard ONLY via an `also in:` link from a top
//!    entry when the first shard's best is weak, or the routing
//!    runner-up when the first shard convinces nobody.
//!
//! Output is a ranked nomination list with the catalog's own
//! metadata. This tool never loads, executes, or edits a skill.
//! Token cost is accounted over exactly the files read
//! (est_tokens = ceil(chars/4)).

use crate::json::{self, Value};
use crate::text::{est_tokens, hit, read_text, toks, word_set};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

#[derive(Clone, Default)]
pub struct ShardEntry {
    pub name: String,
    pub description: String,
    pub member: Option<String>,
    pub side: Option<String>,
    pub keys: Vec<String>,
    pub also_in: Vec<String>,
    pub desc_hash: Option<String>,
    pub triggers: Vec<String>,
    pub head_rel: Option<String>,
}

pub struct SearchResult {
    pub scope: String,
    pub task: String,
    pub shards_read: Vec<String>,
    pub est_tokens: usize,
    pub nominations: Vec<(f64, ShardEntry, Option<String>)>, // (score, entry, path)
    /// Parallel to `nominations`: the entry's head artefact path
    /// (the default load), when the catalog carries one.
    pub head_paths: Vec<Option<String>>,
    /// Parallel to `nominations`: Some(true) when the live
    /// SKILL.md description no longer matches the hash the
    /// catalog was generated from (STALE), Some(false) when it
    /// matches, None when the live file could not be read.
    pub stale: Vec<Option<bool>>,
}

fn parse_index(text: &str) -> Vec<(String, HashMap<String, HashSet<String>>)> {
    let mut units: Vec<(String, HashMap<String, HashSet<String>>)> = Vec::new();
    for ln in text.lines() {
        if let Some(rest) = ln.strip_prefix("## ") {
            if let Some(id) = rest.split(" — ").next() {
                units.push((id.trim().to_string(), HashMap::new()));
            }
            continue;
        }
        if let Some((_, kinds)) = units.last_mut() {
            for kind in ["Intent", "Cues"] {
                if let Some(v) = ln.strip_prefix(&format!("{kind}:")) {
                    kinds.insert(kind.to_string(), word_set(v));
                }
            }
            if let Some(v) = ln.strip_prefix("Terms:") {
                // Starred tokens are skill-name tokens ("Names",
                // routed at double weight); the rest are derived
                // description terms.
                let mut names = HashSet::new();
                let mut plain = HashSet::new();
                for tok in v.split_whitespace() {
                    match tok.strip_suffix('*') {
                        Some(base) => {
                            names.extend(word_set(base));
                        }
                        None => plain.extend(word_set(tok)),
                    }
                }
                kinds.insert("Names".to_string(), names);
                kinds.insert("Terms".to_string(), plain);
            }
        }
    }
    units
}

/// Rank catalog units for the query, best first, with scores (the
/// caller uses the margin between the top two to judge routing
/// ambiguity). Name tokens are the strong signal; Intent is weak.
/// All signals idf-weighted across units so words every unit
/// carries cannot dominate.
fn route(q: &[String], units: &[(String, HashMap<String, HashSet<String>>)]) -> Vec<(f64, String)> {
    let mut df: HashMap<String, usize> = HashMap::new();
    for (_, kinds) in units {
        let mut all: HashSet<&String> = HashSet::new();
        for v in kinds.values() {
            all.extend(v.iter());
        }
        for t in all {
            *df.entry(t.clone()).or_insert(0) += 1;
        }
    }
    let n = units.len().max(1) as f64;
    let weight = |kind: &str| -> f64 {
        match kind {
            "Names" => 3.0,
            "Terms" => 1.5,
            _ => 1.0,
        }
    };
    let mut scored: Vec<(f64, String)> = units
        .iter()
        .map(|(id, kinds)| {
            let mut sc = 0.0;
            for t in q.iter().collect::<HashSet<_>>() {
                let idf = 1.0 + (n + 1.0) / (df.get(t.as_str()).copied().unwrap_or(0) as f64 + 1.0);
                let idf = idf.ln() + 1.0;
                // Each query token counts ONCE per unit, at its best
                // line-kind — otherwise a word echoed across Intent,
                // Cues, and Terms (e.g. 'registry') stacks fuzzy
                // prefix hits and outvotes a discriminating term.
                let best = kinds
                    .iter()
                    .map(|(kind, vocab)| weight(kind) * hit(t, vocab))
                    .fold(0.0f64, f64::max);
                if std::env::var_os("SKILL_CATALOG_DEBUG_ROUTE").is_some() && best > 0.0 {
                    eprintln!("  tok {t} -> {id}: {:.2} (idf {idf:.2})", idf * best);
                }
                sc += idf * best;
            }
            (sc, id.clone())
        })
        .collect();
    scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    if std::env::var_os("SKILL_CATALOG_DEBUG_ROUTE").is_some() {
        for (s, id) in &scored {
            eprintln!("route {id}: {s:.2}");
        }
    }
    scored
}

pub fn parse_shard(text: &str) -> Vec<ShardEntry> {
    let mut entries = Vec::new();
    let mut cur: Option<ShardEntry> = None;
    for ln in text.lines() {
        if let Some(name) = ln.strip_prefix("## ") {
            if let Some(e) = cur.take() {
                entries.push(e);
            }
            cur = Some(ShardEntry {
                name: name.trim().to_string(),
                ..Default::default()
            });
            continue;
        }
        if let Some(e) = cur.as_mut() {
            if let Some(meta) = ln.strip_prefix("— ") {
                for part in meta.split(" · ") {
                    let (k, v) = match part.split_once(": ") {
                        Some((k, v)) => (k, v),
                        None => continue,
                    };
                    match k {
                        "member" => {
                            e.member = if v == "—" {
                                None
                            } else {
                                Some(v.to_string())
                            }
                        }
                        "side" => e.side = Some(v.to_string()),
                        "keys" => e.keys = v.split(", ").map(|x| x.trim().to_string()).collect(),
                        "also in" => {
                            e.also_in = v.split(", ").map(|x| x.trim().to_string()).collect()
                        }
                        _ => {}
                    }
                }
            } else if !ln.is_empty() && !ln.starts_with('#') {
                if !e.description.is_empty() {
                    e.description.push(' ');
                }
                e.description.push_str(ln.trim());
            }
        }
    }
    if let Some(e) = cur.take() {
        entries.push(e);
    }
    entries
}

/// Rank entries against the query: name/member hits dominate,
/// `keys:` hits are strong, description hits are idf-weighted over
/// the read pool so a word every entry uses cannot swamp the one
/// entry it discriminates.
fn score_entries(q: &[String], entries: &[ShardEntry]) -> Vec<(f64, ShardEntry)> {
    let desc_sets: Vec<HashSet<String>> =
        entries.iter().map(|e| word_set(&e.description)).collect();
    let mut df: HashMap<String, usize> = HashMap::new();
    for ds in &desc_sets {
        for t in ds {
            *df.entry(t.clone()).or_insert(0) += 1;
        }
    }
    let n = entries.len().max(1) as f64;
    // Pool-level name-token frequency: a name token borne by many
    // entries in the pool ('video', 'game') cannot discriminate,
    // so the distinctive-name bonus is gated on pool rarity.
    let mut name_df: HashMap<String, usize> = HashMap::new();
    for e in entries {
        let mut v: HashSet<String> = word_set(&e.name.replace('-', " "));
        v.insert(e.name.to_lowercase());
        for t in v {
            *name_df.entry(t).or_insert(0) += 1;
        }
    }
    let name_cap = (entries.len() / 8).max(2);
    let generic: HashSet<&str> = ["local", "tiger", "style", "skill"].into_iter().collect();
    entries
        .iter()
        .zip(desc_sets.iter())
        .map(|(e, ds)| {
            let mut name_vocab: HashSet<String> = word_set(&e.name.replace('-', " "));
            name_vocab.insert(e.name.to_lowercase());
            let member_vocab: HashSet<String> = word_set(e.member.as_deref().unwrap_or(" "));
            let keys_vocab: HashSet<String> = e.keys.iter().cloned().collect();
            let mut sc = 0.0;
            let mut desc_sc = 0.0;
            for t in q.iter().collect::<HashSet<_>>() {
                let nh = hit(t, &name_vocab);
                sc += 4.0 * nh;
                if nh > 0.0
                    && !generic.contains(t.as_str())
                    && name_df.get(t.as_str()).copied().unwrap_or(0) <= name_cap
                {
                    sc += 2.0 * nh; // distinctive name token
                }
                sc += 3.0 * hit(t, &member_vocab);
                sc += 2.0 * hit(t, &keys_vocab);
                if ds.contains(t.as_str()) {
                    desc_sc += 1.0
                        + ((n + 1.0) / (df.get(t.as_str()).copied().unwrap_or(0) as f64 + 1.0))
                            .ln();
                } else if ds.contains(&format!("{t}s")) {
                    // Plural in the text, singular in the query
                    // ("check" ~ "checks"): near-exact, 0.85 weight.
                    desc_sc += 0.85
                        * (1.0
                            + ((n + 1.0)
                                / (df.get(&format!("{t}s")).copied().unwrap_or(0) as f64 + 1.0))
                                .ln());
                } else if hit(t, ds) > 0.0 {
                    desc_sc += 0.5;
                }
                if std::env::var("SKILL_CATALOG_DEBUG_SCORE")
                    .map(|want| want == e.name)
                    .unwrap_or(false)
                {
                    eprintln!(
                        "  score {} tok {t}: name {:.2} member {:.2} keys {:.2}",
                        e.name,
                        4.0 * nh,
                        3.0 * hit(t, &member_vocab),
                        2.0 * hit(t, &keys_vocab)
                    );
                }
            }
            // Description evidence is capped: a long description
            // must not out-shout a skill whose NAME matches the
            // task (the owner-voice vs eigenstyle lesson — the
            // fingerprint server's prose beat the voice skill's
            // name until the cap).
            (sc + desc_sc.min(10.0), e.clone())
        })
        .collect()
}

/// Sidecar rows: (unit id, entry, canonical path). One row per
/// shard placement, so routing votes come from the entries each
/// unit actually contains.
fn load_sidecar_entries(
    catalog_dir: &Path,
    scope: &str,
) -> Vec<(String, ShardEntry, Option<String>)> {
    let mut out = Vec::new();
    let p = catalog_dir.join(scope).join("catalog.json");
    if let Ok(raw) = read_text(&p)
        && let Ok(v) = json::parse(&raw)
        && let Some(entries) = v.get("entries").and_then(|x| x.as_arr())
    {
        for e in entries {
            let (Some(unit), Some(name)) = (e.str_or("unit"), e.str_or("name")) else {
                continue;
            };
            let str_list = |key: &str| -> Vec<String> {
                e.get(key)
                    .and_then(|k| k.as_arr())
                    .map(|a| {
                        a.iter()
                            .filter_map(|x| x.as_str().map(|s| s.to_string()))
                            .collect()
                    })
                    .unwrap_or_default()
            };
            out.push((
                unit,
                ShardEntry {
                    name,
                    description: e.str_or("description").unwrap_or_default(),
                    member: e.str_or("member"),
                    side: e.str_or("side"),
                    keys: str_list("keys"),
                    also_in: str_list("also_in"),
                    desc_hash: e.str_or("desc_hash"),
                    triggers: str_list("triggers"),
                    head_rel: e.str_or("head_path"),
                },
                e.str_or("canonical_path"),
            ));
        }
    }
    out
}

/// Query expansion through the skills' own declared triggers
/// (T2.1 part 3): each sidecar entry carries alias phrases mined
/// at generation from its "use when" / "trigger when" clause. When
/// every content token of one of an entry's phrases hits the query
/// (fuzzy `hit`, so "reviewing" reaches "review"), the entry's
/// name tokens join the query — a declared trigger is the skill
/// itself saying "a task phrased like this is mine". Expansion is
/// bounded by the phrase count (≤8 per skill, generation-capped)
/// and adds name tokens only. SKILL_CATALOG_NO_EXPAND=1 disables
/// it (the A/B control for the recall battery).
pub fn expand_query(q: &[String], side: &[(String, ShardEntry, Option<String>)]) -> Vec<String> {
    if std::env::var_os("SKILL_CATALOG_NO_EXPAND").is_some() {
        return q.to_vec();
    }
    let qset: HashSet<String> = q.iter().cloned().collect();
    let mut out: Vec<String> = q.to_vec();
    for (_, e, _) in side {
        let matched = e.triggers.iter().any(|phrase| {
            let ptoks: Vec<&str> = phrase.split(' ').collect();
            ptoks.len() >= 2 && ptoks.iter().all(|t| hit(t, &qset) > 0.0)
        });
        if matched {
            for t in toks(&e.name.replace('-', " ")) {
                if !out.contains(&t) {
                    out.push(t);
                }
            }
            let full = e.name.to_lowercase();
            if !out.contains(&full) {
                out.push(full);
            }
        }
    }
    out
}

/// Run one protocol search. Errors are input failures (missing
/// catalog files, unreadable shards) — reported, never faked.
pub fn search(
    catalog_dir: &Path,
    scope: &str,
    task: &str,
    top: usize,
) -> Result<SearchResult, String> {
    let sdir: PathBuf = catalog_dir.join(scope);
    let idx_text = read_text(&sdir.join("_index.md"))?;
    let mut read: Vec<(String, String)> = vec![("index".into(), idx_text.clone())];
    let units = parse_index(&idx_text);
    if units.is_empty() {
        return Err(format!("{}: index has no units", sdir.display()));
    }
    // Routing: score every sidecar placement against the query
    // (the same scoring the nominations use) and let each unit's
    // best entry vote for it. Index-Terms routing was tried first
    // and kept losing to plausible-but-wrong units — a unit's
    // sampled vocabulary cannot carry 30 skills' discriminators,
    // but its entries can speak for themselves. The index route
    // remains as the fallback for a catalog with no sidecar.
    let side = load_sidecar_entries(catalog_dir, scope);
    let q = expand_query(&toks(task), &side);
    let mut side_scores: Vec<f64> = Vec::new();
    let routing: Vec<String> = if side.is_empty() {
        route(&q, &units).into_iter().map(|(_, id)| id).collect()
    } else {
        let flat: Vec<ShardEntry> = side.iter().map(|(_, e, _)| e.clone()).collect();
        let scored = score_entries(&q, &flat);
        side_scores = scored.iter().map(|(s, _)| *s).collect();
        let mut vote: HashMap<String, f64> = HashMap::new();
        for ((unit, _, _), (s, _)) in side.iter().zip(scored.iter()) {
            let v = vote.entry(unit.clone()).or_insert(0.0);
            if *s > *v {
                *v = *s;
            }
        }
        let mut order: Vec<String> = units.iter().map(|(id, _)| id.clone()).collect();
        order.sort_by(|a, b| {
            let va = vote.get(a).copied().unwrap_or(0.0);
            let vb = vote.get(b).copied().unwrap_or(0.0);
            vb.partial_cmp(&va).unwrap_or(std::cmp::Ordering::Equal)
        });
        order
    };
    if std::env::var_os("SKILL_CATALOG_DEBUG_ROUTE").is_some() {
        eprintln!("order: {}", routing.join(", "));
    }
    let first = routing[0].clone();

    // Scoring uses the sidecar's FULL descriptions (the shard
    // carries a 200-char display truncation; a skill's trigger
    // vocabulary often lives in its description tail, and its
    // shard `keys:` — derived from the full text — are the
    // by-hand reader's compensation). Nominations still come
    // from the shard pool; only the scored text is completed.
    let full_desc: HashMap<String, String> = side
        .iter()
        .map(|(_, e, _)| (e.name.clone(), e.description.clone()))
        .collect();
    let mut pool_entries: Vec<ShardEntry> = Vec::new();
    let load = |unit: &str,
                pool: &mut Vec<ShardEntry>,
                read: &mut Vec<(String, String)>|
     -> Result<(), String> {
        let text = read_text(&sdir.join(format!("{unit}.md")))?;
        read.push((format!("shard:{unit}"), text.clone()));
        // Cross-listed entries appear in two shards; the pool holds
        // each skill once (first copy wins — copies are identical).
        for mut e in parse_shard(&text) {
            if !pool.iter().any(|x| x.name == e.name) {
                if let Some(d) = full_desc.get(&e.name) {
                    e.description = d.clone();
                }
                pool.push(e);
            }
        }
        Ok(())
    };
    load(&first, &mut pool_entries, &mut read)?;
    let mut pool = score_entries(&q, &pool_entries);
    pool.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));

    // Bounded extra reads (at most 3 shards total). A strong top
    // score does NOT end the search when an unread entry rivals
    // it (within 25%): a plausible-but-wrong winner and the right
    // skill are indistinguishable from inside one shard — the
    // tiger-style chunks taught this, where a code-review skill
    // outscored the language guides in their own query. Weak
    // absolute tops (< 10) also keep reading. Next unit = routing
    // order (each unit is the home of the best-scoring entries
    // not yet read; cross-listed entries vote for every unit
    // they appear in, subsuming also-in links and siblings).
    let mut shards_read = 1usize;
    loop {
        if shards_read >= 3 {
            break;
        }
        let pool_top = pool.first().map(|p| p.0).unwrap_or(0.0);
        let best_unread = side
            .iter()
            .zip(side_scores.iter())
            .filter(|((unit, _, _), _)| !read.iter().any(|(l, _)| l == &format!("shard:{unit}")))
            .map(|(_, s)| *s)
            .fold(0.0f64, f64::max);
        if !(pool_top < 10.0 || best_unread > pool_top * 0.75) {
            break;
        }
        let next = routing
            .iter()
            .find(|id| **id != first && !read.iter().any(|(l, _)| l == &format!("shard:{id}")));
        match next {
            Some(unit) => {
                let unit = unit.clone();
                load(&unit, &mut pool_entries, &mut read)?;
                shards_read += 1;
                pool = score_entries(&q, &pool_entries);
                pool.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
            }
            None => break,
        }
    }

    let est: usize = read.iter().map(|(_, t)| est_tokens(t)).sum();
    let paths: HashMap<String, String> = side
        .iter()
        .filter_map(|(_, e, p)| p.clone().map(|p| (e.name.clone(), p)))
        .collect();
    let nominations: Vec<(f64, ShardEntry, Option<String>)> = pool
        .into_iter()
        .filter(|(s, _)| *s > 0.0)
        .take(top)
        .map(|(s, e)| {
            let p = paths.get(&e.name).cloned();
            (s, e, p)
        })
        .collect();
    // T2.1: per-nomination head path + description staleness. The
    // staleness check reads only the nominated skills' live files
    // (≤ top), never the whole census — cheap by construction.
    let side_meta: HashMap<String, (Option<String>, Option<String>)> = side
        .iter()
        .map(|(_, e, _)| (e.name.clone(), (e.desc_hash.clone(), e.head_rel.clone())))
        .collect();
    let mut head_paths: Vec<Option<String>> = Vec::new();
    let mut stale: Vec<Option<bool>> = Vec::new();
    for (_, e, p) in &nominations {
        let (hash, head_rel) = side_meta.get(&e.name).cloned().unwrap_or((None, None));
        head_paths.push(head_rel.map(|r| sdir.join(r).to_string_lossy().into_owned()));
        stale.push(match (hash, p) {
            (Some(h), Some(path)) => {
                crate::generate::desc_is_stale(&crate::generate::expand_home(path), &h)
            }
            _ => None,
        });
    }
    Ok(SearchResult {
        scope: scope.to_string(),
        task: task.to_string(),
        shards_read: read.into_iter().map(|(label, _)| label).collect(),
        est_tokens: est,
        nominations,
        head_paths,
        stale,
    })
}

pub fn result_json(r: &SearchResult) -> Value {
    Value::Obj(vec![
        ("scope".into(), Value::Str(r.scope.clone())),
        ("task".into(), Value::Str(r.task.clone())),
        (
            "shards_read".into(),
            Value::Arr(
                r.shards_read
                    .iter()
                    .map(|s| Value::Str(s.clone()))
                    .collect(),
            ),
        ),
        ("est_tokens".into(), Value::Num(r.est_tokens as f64)),
        (
            "nominations".into(),
            Value::Arr(
                r.nominations
                    .iter()
                    .enumerate()
                    .map(|(i, (s, e, p))| {
                        Value::Obj(vec![
                            ("rank".into(), Value::Num((i + 1) as f64)),
                            ("name".into(), Value::Str(e.name.clone())),
                            ("score".into(), Value::Num((s * 100.0).round() / 100.0)),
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
                                "path".into(),
                                p.clone().map(Value::Str).unwrap_or(Value::Null),
                            ),
                            (
                                "head_path".into(),
                                r.head_paths
                                    .get(i)
                                    .cloned()
                                    .flatten()
                                    .map(Value::Str)
                                    .unwrap_or(Value::Null),
                            ),
                            (
                                "stale".into(),
                                match r.stale.get(i).copied().flatten() {
                                    Some(b) => Value::Bool(b),
                                    None => Value::Null,
                                },
                            ),
                        ])
                    })
                    .collect(),
            ),
        ),
    ])
}
