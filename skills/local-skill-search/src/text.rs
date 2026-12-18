//! Shared text machinery: tokenisation, stopwords, fuzzy token
//! matching, and the token-cost estimator (est_tokens = ceil(chars/4)).

use std::collections::HashSet;

pub fn stopwords() -> HashSet<&'static str> {
    [
        "the", "a", "an", "and", "or", "of", "to", "for", "in", "on", "with", "this", "that", "my",
        "me", "i", "we", "it", "is", "are", "be", "do", "does", "should", "use", "using", "used",
        "when", "want", "need", "please", "make", "get",
    ]
    .into_iter()
    .collect()
}

pub fn toks(text: &str) -> Vec<String> {
    let stop = stopwords();
    let mut out = Vec::new();
    let mut cur = String::new();
    let push = |cur: &mut String, out: &mut Vec<String>| {
        if cur.len() > 1 && !stop.contains(cur.as_str()) {
            out.push(cur.clone());
        }
        cur.clear();
    };
    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() || matches!(ch, '.' | '+' | '#' | '-') {
            cur.push(ch.to_ascii_lowercase());
        } else {
            push(&mut cur, &mut out);
        }
    }
    push(&mut cur, &mut out);
    out
}

/// Terms for index/shard discrimination: like `toks` but keeps
/// shorter words and uses the generator's own stopword list.
pub fn terms(text: &str) -> Vec<String> {
    const STOP: &[&str] = &[
        "the", "a", "an", "and", "or", "of", "to", "for", "in", "on", "with", "this", "that",
        "use", "used", "using", "when", "your", "you", "it", "is", "are", "be", "as", "at", "by",
        "from", "its", "his", "her", "their", "our", "they", "them", "then", "than", "into",
        "over", "under", "per", "via", "any", "all", "each", "other", "such", "only", "also",
    ];
    let mut out = Vec::new();
    let mut cur = String::new();
    let push = |cur: &mut String, out: &mut Vec<String>| {
        // Fragment guard: tokens like "r-" (from "R-6") are split
        // debris, not terms.
        if cur.len() > 2 && !cur.ends_with('-') && !STOP.contains(&cur.as_str()) {
            out.push(cur.clone());
        }
        cur.clear();
    };
    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() || matches!(ch, '.' | '+' | '#' | '-') {
            cur.push(ch.to_ascii_lowercase());
        } else {
            push(&mut cur, &mut out);
        }
    }
    push(&mut cur, &mut out);
    // Letter/digit-boundary parts: "img2video" also yields img, video —
    // skill names fuse words around digits and queries spell them out.
    let extra: Vec<String> = out
        .iter()
        .filter(|t| t.chars().any(|c| c.is_ascii_digit()) && t.chars().any(|c| c.is_alphabetic()))
        .flat_map(|t| digit_parts(t))
        .filter(|p| !out.contains(p))
        .collect();
    out.extend(extra);
    out
}

/// Split a token at letter<->digit boundaries: "img2video" -> img,
/// video (a lone digit run between letters is dropped).
pub fn digit_parts(tok: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut cur = String::new();
    let mut prev_digit: Option<bool> = None;
    for c in tok.chars() {
        let d = c.is_ascii_digit();
        if prev_digit == Some(!d) && !cur.is_empty() {
            if cur.len() > 1 {
                parts.push(std::mem::take(&mut cur));
            } else {
                cur.clear();
            }
        }
        cur.push(c);
        prev_digit = Some(d);
    }
    if cur.len() > 1 {
        parts.push(cur);
    }
    parts
}

/// Word set for matching: split on ANY non-alphanumeric (hyphens
/// split, unlike `toks`), drop stopwords and 1-char tokens, and add
/// letter/digit-boundary parts. Used for entry names/descriptions
/// and index lines at search time, so a query word can exact-match
/// one half of a hyphenated compound ("image-to-video" -> image).
pub fn word_set(text: &str) -> HashSet<String> {
    // Wider stop set than `toks`: discourse glue ('into', 'through',
    // 'over'…) must not earn description hits — it is not signal.
    let stop: HashSet<&str> = stopwords()
        .into_iter()
        .chain([
            "into", "through", "over", "under", "per", "via", "any", "all", "each", "other",
            "such", "only", "also", "his", "her", "their", "our", "they", "them", "then", "than",
            "from", "its", "your", "you",
        ])
        .collect();
    let mut out: HashSet<String> = HashSet::new();
    let mut cur = String::new();
    let flush = |cur: &mut String, out: &mut HashSet<String>| {
        if cur.len() > 1 && !stop.contains(cur.as_str()) {
            out.insert(cur.clone());
        }
        cur.clear();
    };
    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() {
            cur.push(ch.to_ascii_lowercase());
        } else {
            flush(&mut cur, &mut out);
        }
    }
    flush(&mut cur, &mut out);
    let extra: Vec<String> = out
        .iter()
        .filter(|t| t.chars().any(|c| c.is_ascii_digit()) && t.chars().any(|c| c.is_alphabetic()))
        .flat_map(|t| digit_parts(t))
        .collect();
    out.extend(extra);
    out
}

pub fn squash(t: &str) -> String {
    t.chars().filter(|c| *c != '-' && *c != '.').collect()
}

/// Fuzzy token match: 1.0 exact, 0.9 squashed-equal (f-droid == fdroid),
/// 0.5 shared 4-char prefix with same 3-char head (spine ~ spina), else 0.
pub fn hit(t: &str, vocab: &HashSet<String>) -> f64 {
    if vocab.contains(t) {
        return 1.0;
    }
    if t.len() > 3 && t.ends_with('s') && vocab.contains(&t[..t.len() - 1]) {
        return 0.9; // plural query token, singular vocab ("names" ~ "name")
    }
    let sq = squash(t);
    for v in vocab {
        if squash(v) == sq {
            return 0.9;
        }
        if t.len() >= 4
            && v.len() >= 4
            && v.as_bytes()[..3] == t.as_bytes()[..3]
            && v.starts_with(&t[..4.min(t.len())])
        {
            return 0.5;
        }
    }
    0.0
}

pub fn est_tokens(text: &str) -> usize {
    text.chars().count().div_ceil(4)
}

/// Maximum bytes accepted for any single input file (census manifest,
/// SKILL.md, catalog shard). Inputs over the cap are rejected with an
/// error, never truncated silently.
pub const FILE_BYTES_MAX: u64 = 16 * 1024 * 1024;

/// Read a UTF-8 text file with the FILE_BYTES_MAX bound enforced
/// before allocation of the full contents.
pub fn read_text(path: &std::path::Path) -> Result<String, String> {
    let meta = std::fs::metadata(path).map_err(|e| format!("stat {}: {e}", path.display()))?;
    if meta.len() > FILE_BYTES_MAX {
        return Err(format!(
            "{}: {} bytes exceeds FILE_BYTES_MAX {}",
            path.display(),
            meta.len(),
            FILE_BYTES_MAX
        ));
    }
    std::fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))
}

pub fn collapse_ws(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn oneline(desc: &str, limit: usize) -> String {
    let d = collapse_ws(desc);
    if d.chars().count() <= limit {
        return d;
    }
    let cut: String = d.chars().take(limit).collect();
    match cut.rfind(' ') {
        Some(i) => format!("{}…", &cut[..i]),
        None => format!("{cut}…"),
    }
}
