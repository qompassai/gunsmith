//! move-library-check: validate an estate move-library file against the
//! motion-library data model (`references/MOVE-FORMAT.md` in the owning
//! skill). Zero dependencies, no state: the file is parsed by the small
//! strict JSON reader below and every move is checked for schema shape
//! and provenance completeness. Defects are reported by named class so a
//! lane can fix exactly what was refused and nothing else.
//!
//! Contract:
//! - Input: one move-library JSON document, at most `FILE_BYTES_MAX`.
//! - Output: a list of defects (empty = valid). Parse-level failures are
//!   a separate error type and exit differently at the CLI (2 vs 1):
//!   a file that cannot be parsed has no moves to validate.
//! - Bounds: nesting depth, move count, and string lengths are capped
//!   by the named constants below; nothing grows unboundedly.

use std::collections::BTreeSet;
use std::fmt;

// ---------------------------------------------------------------------------
// Bounds (named, with units).

pub const FILE_BYTES_MAX: usize = 16 * 1024 * 1024; // bytes
pub const MOVES_MAX: usize = 4096; // moves per library
pub const JSON_DEPTH_MAX: usize = 64; // nesting levels
pub const ID_CHARS_MAX: usize = 64; // characters in a slug
pub const NAME_CHARS_MAX: usize = 200; // characters in a display name
pub const TAG_CHARS_MAX: usize = 48; // characters in a job tag
pub const FIELD_CHARS_MAX: usize = 1024; // characters in a provenance field
pub const LIST_ITEMS_MAX: usize = 64; // entries in uses/jobs/principles/remix

// ---------------------------------------------------------------------------
// Canonical vocabularies (references/TAXONOMY.md is the prose of record).

pub const FORMAT_TAG: &str = "motion-library/1";

pub const USES: [&str; 5] = ["hook", "feature", "explainer", "social-proof", "end-card"];

pub const PRINCIPLES: [&str; 10] = [
    "continuity",
    "clarity",
    "restraint",
    "contrast",
    "anticipation-payoff",
    "rhythm",
    "character",
    "concrete-metaphor",
    "proof",
    "sound-sync",
];

pub const OPERATORS: [&str; 8] = [
    "swap-actor",
    "swap-scale",
    "make-literal",
    "reverse",
    "constrain",
    "combine-families",
    "move-medium",
    "give-cost",
];

pub const FAMILIES: [&str; 45] = [
    "accent-one",
    "alternation",
    "assembly",
    "bookend",
    "character-acting",
    "colour-system",
    "confirm",
    "cursor",
    "dark-light",
    "data",
    "easing",
    "element-wipe",
    "endcard",
    "expressive-type",
    "fast-montage",
    "flight",
    "framing",
    "gag",
    "hold",
    "inline-object",
    "lineup-spec",
    "logo-build",
    "macro",
    "mascot-cameo",
    "match-relay",
    "metaphor",
    "one-word",
    "orbit",
    "palette-section",
    "prompt-ui",
    "pullback",
    "push-in",
    "rings",
    "scale-play",
    "sentence-split",
    "small-type",
    "sound",
    "texture",
    "type-object",
    "typed",
    "ui-hero",
    "ui-planes",
    "whip",
    "word-swap",
    "zero-cut",
];

/// Measurement keys the estate instruments produce. A key outside this
/// set is accepted only with the `x_` extension prefix, so a typo in a
/// known key cannot pass silently as an extension.
pub const MEASUREMENT_KEYS: [&str; 12] = [
    "cuts_per_10s",
    "duration_s",
    "ease_overshoot_frac",
    "hold_frames",
    "loudness_lufs",
    "mean_luma",
    "onset_sync_chance_frac",
    "onset_sync_frac",
    "period_s",
    "scale_factor",
    "span_frames",
    "tempo_bpm",
];

pub const PROVENANCE_KINDS: [&str; 3] = ["film", "clip", "intake-frames"];
pub const RIGHTS_REQUIRED: &str = "analysis-only";
pub const BASES: [&str; 2] = ["measured", "visual-read"];

// ---------------------------------------------------------------------------
// Minimal strict JSON reader (objects keep insertion order; duplicate
// keys are a parse error, never last-wins).

#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl Json {
    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Obj(pairs) => pairs.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn as_obj(&self) -> Option<&Vec<(String, Json)>> {
        match self {
            Json::Obj(pairs) => Some(pairs),
            _ => None,
        }
    }
    pub fn as_arr(&self) -> Option<&Vec<Json>> {
        match self {
            Json::Arr(items) => Some(items),
            _ => None,
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Json::Str(s) => Some(s),
            _ => None,
        }
    }
    pub fn as_num(&self) -> Option<f64> {
        match self {
            Json::Num(n) => Some(*n),
            _ => None,
        }
    }
}

#[derive(Debug)]
pub struct ParseError {
    pub detail: String,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.detail)
    }
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn err(&self, msg: &str) -> ParseError {
        ParseError {
            detail: format!("{msg} at byte {}", self.pos),
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn skip_ws(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.pos += 1;
        }
    }

    fn value(&mut self, depth: usize) -> Result<Json, ParseError> {
        if depth > JSON_DEPTH_MAX {
            return Err(self.err("nesting deeper than JSON_DEPTH_MAX"));
        }
        self.skip_ws();
        match self.peek() {
            Some(b'{') => self.object(depth),
            Some(b'[') => self.array(depth),
            Some(b'"') => Ok(Json::Str(self.string()?)),
            Some(b't') => self.literal("true", Json::Bool(true)),
            Some(b'f') => self.literal("false", Json::Bool(false)),
            Some(b'n') => self.literal("null", Json::Null),
            Some(b'-' | b'0'..=b'9') => self.number(),
            _ => Err(self.err("unexpected character")),
        }
    }

    fn literal(&mut self, word: &str, value: Json) -> Result<Json, ParseError> {
        if self.bytes.len() - self.pos >= word.len()
            && &self.bytes[self.pos..self.pos + word.len()] == word.as_bytes()
        {
            self.pos += word.len();
            Ok(value)
        } else {
            Err(self.err("invalid literal"))
        }
    }

    fn number(&mut self) -> Result<Json, ParseError> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        while matches!(
            self.peek(),
            Some(b'0'..=b'9' | b'.' | b'e' | b'E' | b'+' | b'-')
        ) {
            self.pos += 1;
        }
        let text = std::str::from_utf8(&self.bytes[start..self.pos])
            .map_err(|_| self.err("invalid number encoding"))?;
        let n: f64 = text.parse().map_err(|_| self.err("invalid number"))?;
        if !n.is_finite() {
            return Err(self.err("non-finite number"));
        }
        Ok(Json::Num(n))
    }

    fn string(&mut self) -> Result<String, ParseError> {
        // Caller has peeked the opening quote.
        self.pos += 1;
        let mut out = String::new();
        loop {
            let byte = self.peek().ok_or_else(|| self.err("unterminated string"))?;
            self.pos += 1;
            match byte {
                b'"' => return Ok(out),
                b'\\' => {
                    let esc = self.peek().ok_or_else(|| self.err("unterminated escape"))?;
                    self.pos += 1;
                    match esc {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000C}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let hi = self.hex4()?;
                            if (0xD800..0xDC00).contains(&hi) {
                                // High surrogate: a low surrogate must follow.
                                if self.peek() == Some(b'\\') {
                                    self.pos += 1;
                                    if self.peek() == Some(b'u') {
                                        self.pos += 1;
                                        let lo = self.hex4()?;
                                        if !(0xDC00..0xE000).contains(&lo) {
                                            return Err(self.err("invalid low surrogate"));
                                        }
                                        let cp = 0x10000 + ((hi - 0xD800) << 10) + (lo - 0xDC00);
                                        out.push(
                                            char::from_u32(cp)
                                                .ok_or_else(|| self.err("invalid code point"))?,
                                        );
                                    } else {
                                        return Err(self.err("lone high surrogate"));
                                    }
                                } else {
                                    return Err(self.err("lone high surrogate"));
                                }
                            } else if (0xDC00..0xE000).contains(&hi) {
                                return Err(self.err("lone low surrogate"));
                            } else {
                                out.push(
                                    char::from_u32(hi)
                                        .ok_or_else(|| self.err("invalid code point"))?,
                                );
                            }
                        }
                        _ => return Err(self.err("invalid escape")),
                    }
                }
                0x00..=0x1F => return Err(self.err("raw control character in string")),
                _ => {
                    // Re-decode one UTF-8 scalar from the byte stream.
                    let rest = &self.bytes[self.pos - 1..];
                    let s = std::str::from_utf8(rest)
                        .map_err(|_| self.err("invalid UTF-8 in string"))?;
                    let ch = s.chars().next().ok_or_else(|| self.err("empty char"))?;
                    out.push(ch);
                    self.pos += ch.len_utf8() - 1;
                }
            }
        }
    }

    fn hex4(&mut self) -> Result<u32, ParseError> {
        let mut value: u32 = 0;
        for _ in 0..4 {
            let byte = self.peek().ok_or_else(|| self.err("short \\u escape"))?;
            self.pos += 1;
            let digit = match byte {
                b'0'..=b'9' => u32::from(byte - b'0'),
                b'a'..=b'f' => u32::from(byte - b'a') + 10,
                b'A'..=b'F' => u32::from(byte - b'A') + 10,
                _ => return Err(self.err("invalid hex digit")),
            };
            value = value * 16 + digit;
        }
        Ok(value)
    }

    fn array(&mut self, depth: usize) -> Result<Json, ParseError> {
        self.pos += 1; // '['
        let mut items = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return Ok(Json::Arr(items));
        }
        loop {
            items.push(self.value(depth + 1)?);
            self.skip_ws();
            match self.peek() {
                Some(b',') => {
                    self.pos += 1;
                }
                Some(b']') => {
                    self.pos += 1;
                    return Ok(Json::Arr(items));
                }
                _ => return Err(self.err("expected ',' or ']' in array")),
            }
        }
    }

    fn object(&mut self, depth: usize) -> Result<Json, ParseError> {
        self.pos += 1; // '{'
        let mut pairs: Vec<(String, Json)> = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Ok(Json::Obj(pairs));
        }
        loop {
            self.skip_ws();
            if self.peek() != Some(b'"') {
                return Err(self.err("expected string key in object"));
            }
            let key = self.string()?;
            if pairs.iter().any(|(k, _)| *k == key) {
                return Err(self.err("duplicate object key"));
            }
            self.skip_ws();
            if self.peek() != Some(b':') {
                return Err(self.err("expected ':' in object"));
            }
            self.pos += 1;
            let value = self.value(depth + 1)?;
            pairs.push((key, value));
            self.skip_ws();
            match self.peek() {
                Some(b',') => {
                    self.pos += 1;
                }
                Some(b'}') => {
                    self.pos += 1;
                    return Ok(Json::Obj(pairs));
                }
                _ => return Err(self.err("expected ',' or '}' in object")),
            }
        }
    }
}

pub fn parse_json(text: &str) -> Result<Json, ParseError> {
    let mut parser = Parser {
        bytes: text.as_bytes(),
        pos: 0,
    };
    let value = parser.value(0)?;
    parser.skip_ws();
    if parser.pos != parser.bytes.len() {
        return Err(parser.err("trailing data after document"));
    }
    Ok(value)
}

// ---------------------------------------------------------------------------
// Validation. A defect names its class and the move it belongs to; the
// three classes a lane must never argue with are `missing-provenance`,
// `unmeasured-move`, and `unknown-family`.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Defect {
    pub move_id: String,
    pub class: &'static str,
    pub detail: String,
}

impl fmt::Display for Defect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "DEFECT move={} class={} detail={}",
            self.move_id, self.class, self.detail
        )
    }
}

fn is_slug(text: &str, max_chars: usize) -> bool {
    !text.is_empty()
        && text.chars().count() <= max_chars
        && text
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        && !text.starts_with('-')
        && !text.ends_with('-')
        && !text.contains("--")
}

fn non_empty_field<'a>(obj: &'a Json, field: &str) -> Option<&'a str> {
    obj.get(field)
        .and_then(Json::as_str)
        .filter(|s| !s.trim().is_empty() && s.chars().count() <= FIELD_CHARS_MAX)
}

fn check_string_list(
    defects: &mut Vec<Defect>,
    move_id: &str,
    move_obj: &Json,
    field: &str,
    canonical: Option<&[&str]>,
    unknown_class: &'static str,
) -> Vec<String> {
    let mut values = Vec::new();
    let Some(raw) = move_obj.get(field) else {
        defects.push(Defect {
            move_id: move_id.to_string(),
            class: "malformed-move",
            detail: format!("missing field: {field}"),
        });
        return values;
    };
    let Some(items) = raw.as_arr() else {
        defects.push(Defect {
            move_id: move_id.to_string(),
            class: "malformed-move",
            detail: format!("field {field} is not an array"),
        });
        return values;
    };
    if items.is_empty() || items.len() > LIST_ITEMS_MAX {
        defects.push(Defect {
            move_id: move_id.to_string(),
            class: "malformed-move",
            detail: format!("field {field} must hold 1..={LIST_ITEMS_MAX} entries"),
        });
        return values;
    }
    for item in items {
        let Some(text) = item.as_str() else {
            defects.push(Defect {
                move_id: move_id.to_string(),
                class: "malformed-move",
                detail: format!("field {field} holds a non-string entry"),
            });
            continue;
        };
        if !is_slug(text, TAG_CHARS_MAX) {
            defects.push(Defect {
                move_id: move_id.to_string(),
                class: "malformed-move",
                detail: format!("field {field} entry is not a slug: {text}"),
            });
            continue;
        }
        if let Some(set) = canonical
            && !set.contains(&text)
        {
            defects.push(Defect {
                move_id: move_id.to_string(),
                class: unknown_class,
                detail: format!("{field}: {text}"),
            });
            continue;
        }
        values.push(text.to_string());
    }
    values
}

fn check_measured(defects: &mut Vec<Defect>, move_id: &str, move_obj: &Json) {
    let Some(raw) = move_obj.get("measured") else {
        defects.push(Defect {
            move_id: move_id.to_string(),
            class: "unmeasured-move",
            detail: "no measured block".to_string(),
        });
        return;
    };
    let Some(entries) = raw.as_obj() else {
        defects.push(Defect {
            move_id: move_id.to_string(),
            class: "unmeasured-move",
            detail: "measured block is not an object".to_string(),
        });
        return;
    };
    if entries.is_empty() {
        defects.push(Defect {
            move_id: move_id.to_string(),
            class: "unmeasured-move",
            detail: "measured block is empty".to_string(),
        });
        return;
    }
    let mut has_measured_basis = false;
    for (key, entry) in entries {
        if !MEASUREMENT_KEYS.contains(&key.as_str()) && !key.starts_with("x_") {
            defects.push(Defect {
                move_id: move_id.to_string(),
                class: "unmeasured-move",
                detail: format!("unknown measurement key: {key}"),
            });
            continue;
        }
        let value_ok = entry
            .get("value")
            .and_then(Json::as_num)
            .is_some_and(|n| n.is_finite());
        let unit_ok = non_empty_field(entry, "unit").is_some();
        let method_ok = non_empty_field(entry, "method").is_some();
        let basis = entry.get("basis").and_then(Json::as_str);
        if !value_ok || !unit_ok || !method_ok || !BASES.contains(&basis.unwrap_or("")) {
            defects.push(Defect {
                move_id: move_id.to_string(),
                class: "unmeasured-move",
                detail: format!(
                    "measurement {key} lacks a finite value, unit, method, or known basis"
                ),
            });
            continue;
        }
        if basis == Some("measured") {
            has_measured_basis = true;
        }
    }
    if !has_measured_basis {
        defects.push(Defect {
            move_id: move_id.to_string(),
            class: "unmeasured-move",
            detail: "no measurement with basis=measured".to_string(),
        });
    }
}

fn check_provenance(defects: &mut Vec<Defect>, move_id: &str, move_obj: &Json) {
    let Some(raw) = move_obj.get("provenance") else {
        defects.push(Defect {
            move_id: move_id.to_string(),
            class: "missing-provenance",
            detail: "no provenance block".to_string(),
        });
        return;
    };
    if raw.as_obj().is_none() {
        defects.push(Defect {
            move_id: move_id.to_string(),
            class: "missing-provenance",
            detail: "provenance is not an object".to_string(),
        });
        return;
    }
    for field in [
        "kind",
        "locator",
        "window",
        "studied_on",
        "study_record",
        "rights",
    ] {
        if non_empty_field(raw, field).is_none() {
            defects.push(Defect {
                move_id: move_id.to_string(),
                class: "missing-provenance",
                detail: format!("field: {field}"),
            });
        }
    }
    if let Some(kind) = non_empty_field(raw, "kind") {
        if !PROVENANCE_KINDS.contains(&kind) {
            defects.push(Defect {
                move_id: move_id.to_string(),
                class: "missing-provenance",
                detail: format!("unknown kind: {kind}"),
            });
        } else if kind == "intake-frames" {
            let hash_ok = raw.get("sha256").and_then(Json::as_str).is_some_and(|h| {
                h.len() == 64
                    && h.chars()
                        .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
            });
            if !hash_ok {
                defects.push(Defect {
                    move_id: move_id.to_string(),
                    class: "missing-provenance",
                    detail: "field: sha256 (required, 64 lowercase hex, for intake-frames)"
                        .to_string(),
                });
            }
        }
    }
    if let Some(rights) = non_empty_field(raw, "rights")
        && rights != RIGHTS_REQUIRED
    {
        defects.push(Defect {
            move_id: move_id.to_string(),
            class: "missing-provenance",
            detail: format!("rights must be {RIGHTS_REQUIRED}, found: {rights}"),
        });
    }
    if let Some(date) = non_empty_field(raw, "studied_on") {
        let bytes = date.as_bytes();
        let shape_ok = bytes.len() == 10
            && bytes[4] == b'-'
            && bytes[7] == b'-'
            && bytes
                .iter()
                .enumerate()
                .all(|(i, b)| i == 4 || i == 7 || b.is_ascii_digit());
        if !shape_ok {
            defects.push(Defect {
                move_id: move_id.to_string(),
                class: "missing-provenance",
                detail: format!("studied_on is not YYYY-MM-DD: {date}"),
            });
        }
    }
}

/// Validate a parsed library document. Returns the move count on
/// success path information alongside the defects (both are reported).
pub fn validate(doc: &Json) -> (usize, Vec<Defect>) {
    let mut defects = Vec::new();
    if doc.as_obj().is_none() {
        defects.push(Defect {
            move_id: "-".to_string(),
            class: "bad-format",
            detail: "document is not an object".to_string(),
        });
        return (0, defects);
    }
    if doc.get("format").and_then(Json::as_str) != Some(FORMAT_TAG) {
        defects.push(Defect {
            move_id: "-".to_string(),
            class: "bad-format",
            detail: format!("format must be {FORMAT_TAG}"),
        });
    }
    let Some(moves) = doc.get("moves").and_then(Json::as_arr) else {
        defects.push(Defect {
            move_id: "-".to_string(),
            class: "bad-format",
            detail: "moves is missing or not an array".to_string(),
        });
        return (0, defects);
    };
    if moves.len() > MOVES_MAX {
        defects.push(Defect {
            move_id: "-".to_string(),
            class: "bad-format",
            detail: format!("moves exceeds MOVES_MAX ({MOVES_MAX})"),
        });
        return (moves.len(), defects);
    }
    let mut seen_ids: BTreeSet<String> = BTreeSet::new();
    for mv in moves {
        let move_id = mv
            .get("id")
            .and_then(Json::as_str)
            .unwrap_or("-")
            .to_string();
        if mv.as_obj().is_none() {
            defects.push(Defect {
                move_id,
                class: "malformed-move",
                detail: "move is not an object".to_string(),
            });
            continue;
        }
        if !is_slug(&move_id, ID_CHARS_MAX) || move_id == "-" {
            defects.push(Defect {
                move_id: move_id.clone(),
                class: "malformed-move",
                detail: "id is missing or not a slug".to_string(),
            });
        } else if !seen_ids.insert(move_id.clone()) {
            defects.push(Defect {
                move_id: move_id.clone(),
                class: "duplicate-move-id",
                detail: format!("id appears more than once: {move_id}"),
            });
        }
        match mv.get("name").and_then(Json::as_str) {
            Some(name) if !name.trim().is_empty() && name.chars().count() <= NAME_CHARS_MAX => {}
            _ => defects.push(Defect {
                move_id: move_id.clone(),
                class: "malformed-move",
                detail: "name is missing, empty, or overlong".to_string(),
            }),
        }
        match mv.get("family").and_then(Json::as_str) {
            Some(family) if FAMILIES.contains(&family) => {}
            Some(family) => defects.push(Defect {
                move_id: move_id.clone(),
                class: "unknown-family",
                detail: format!("family: {family}"),
            }),
            None => defects.push(Defect {
                move_id: move_id.clone(),
                class: "unknown-family",
                detail: "family is missing or not a string".to_string(),
            }),
        }
        check_string_list(
            &mut defects,
            &move_id,
            mv,
            "uses",
            Some(&USES),
            "unknown-use",
        );
        check_string_list(&mut defects, &move_id, mv, "jobs", None, "malformed-move");
        check_string_list(
            &mut defects,
            &move_id,
            mv,
            "principles",
            Some(&PRINCIPLES),
            "unknown-principle",
        );
        if let Some(remix) = mv.get("remix") {
            match remix.as_arr() {
                Some(items) if items.len() <= LIST_ITEMS_MAX => {
                    for item in items {
                        match item.get("operator").and_then(Json::as_str) {
                            Some(op) if OPERATORS.contains(&op) => {}
                            Some(op) => defects.push(Defect {
                                move_id: move_id.clone(),
                                class: "unknown-operator",
                                detail: format!("operator: {op}"),
                            }),
                            None => defects.push(Defect {
                                move_id: move_id.clone(),
                                class: "unknown-operator",
                                detail: "remix entry lacks an operator".to_string(),
                            }),
                        }
                    }
                }
                _ => defects.push(Defect {
                    move_id: move_id.clone(),
                    class: "malformed-move",
                    detail: "remix is not an array within bounds".to_string(),
                }),
            }
        }
        match mv.get("spirit").and_then(Json::as_str) {
            Some(spirit) if !spirit.trim().is_empty() => {}
            _ => defects.push(Defect {
                move_id: move_id.clone(),
                class: "malformed-move",
                detail: "spirit is missing or empty (what must survive recombination)".to_string(),
            }),
        }
        check_measured(&mut defects, &move_id, mv);
        check_provenance(&mut defects, &move_id, mv);
    }
    (moves.len(), defects)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slug_rules() {
        assert!(is_slug("one-word", ID_CHARS_MAX));
        assert!(is_slug("a", ID_CHARS_MAX));
        assert!(!is_slug("", ID_CHARS_MAX));
        assert!(!is_slug("-lead", ID_CHARS_MAX));
        assert!(!is_slug("trail-", ID_CHARS_MAX));
        assert!(!is_slug("dou--ble", ID_CHARS_MAX));
        assert!(!is_slug("Upper", ID_CHARS_MAX));
        assert!(!is_slug("has space", ID_CHARS_MAX));
    }

    #[test]
    fn parser_round_trips_and_refuses() {
        let doc = parse_json(r#"{"a": [1, -2.5e2, "x\ny", true, null]}"#).expect("parse");
        assert_eq!(doc.get("a").and_then(Json::as_arr).map(Vec::len), Some(5));
        assert!(parse_json("{} garbage").is_err());
        assert!(parse_json("{\"a\":1,\"a\":2}").is_err()); // duplicate key
        assert!(parse_json("[1,]").is_err());
        let deep = "[".repeat(JSON_DEPTH_MAX + 8) + &"]".repeat(JSON_DEPTH_MAX + 8);
        assert!(parse_json(&deep).is_err()); // depth bound fires
    }

    #[test]
    fn vocabularies_have_the_codified_sizes() {
        assert_eq!(FAMILIES.len(), 45);
        assert_eq!(PRINCIPLES.len(), 10);
        assert_eq!(OPERATORS.len(), 8);
        assert_eq!(USES.len(), 5);
        let mut sorted = FAMILIES;
        sorted.sort_unstable();
        assert!(sorted.windows(2).all(|w| w[0] != w[1])); // no duplicates
    }
}
