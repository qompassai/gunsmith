//! The serve-verdict/1 artefact: a bounded JSON reader for its
//! fixed schema, plus typed extraction.
//!
//! The schema is the contract of record
//! (`sglang-fleet-20261208/VERDICT-FORMAT.md` §2): a JSON object
//! with exactly the keys listed there, nested objects likewise.
//! The crate is zero-dependency, so the JSON reader is written
//! here against that fixed schema: it is fully bounded (input
//! bytes, depth, value count, string length, array and object
//! sizes), rejects duplicate keys and trailing content, and every
//! failure is a typed `ParseError` — nothing panics on external
//! data.
//!
//! Numbers that feed a floor comparison (`probe` rates) are kept
//! as exact rationals parsed from their JSON source text, never
//! as floats: a measurement exactly on the floor must be decided
//! exactly.

use std::fmt;

/// Verdict file size bound.
pub const VERDICT_BYTES_MAX: u64 = 1024 * 1024;
/// JSON nesting depth bound (the schema nests 3 deep).
pub const JSON_DEPTH_MAX: usize = 8;
/// Total JSON value count bound.
pub const JSON_VALUES_MAX: usize = 4096;
/// Single JSON string length bound, in bytes.
pub const JSON_STRING_BYTES_MAX: usize = 16_384;
/// JSON array length bound.
pub const JSON_ARRAY_ITEMS_MAX: usize = 1024;
/// JSON object key count bound.
pub const JSON_OBJECT_KEYS_MAX: usize = 64;
/// Decimal bound: at most this many fractional decimal digits
/// after exponent adjustment (the denominator is 10^digits).
pub const DECIMAL_PLACES_MAX: i64 = 12;
/// Decimal bound: absolute value strictly below this.
pub const DECIMAL_VALUE_MAX: u128 = 1_000_000_000_000;

/// A JSON number as an exact rational (value = num / den, den a
/// power of ten), parsed from its source text within the bounds
/// above.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decimal {
    /// Signed numerator.
    pub num: i128,
    /// Denominator (a power of ten, >= 1).
    pub den: u128,
    /// The JSON source text the value was parsed from.
    pub source: String,
}

impl Decimal {
    /// Parse a JSON number token (already grammar-validated by the
    /// JSON reader) into an exact rational.
    pub fn parse(raw: &str) -> Result<Decimal, ParseError> {
        let (negative, unsigned) = match raw.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, raw),
        };
        let (mantissa_text, exponent) = match unsigned.split_once(['e', 'E']) {
            Some((mantissa, exp)) => {
                let exp: i64 = exp
                    .parse()
                    .map_err(|_| err(format!("number `{raw}` exponent is out of range")))?;
                if !(-64..=64).contains(&exp) {
                    return Err(err(format!("number `{raw}` exponent is out of range")));
                }
                (mantissa, exp)
            }
            None => (unsigned, 0),
        };
        let (whole, frac) = match mantissa_text.split_once('.') {
            Some((w, f)) => (w, f),
            None => (mantissa_text, ""),
        };
        let digits = format!("{whole}{frac}");
        let mantissa: u128 = digits
            .parse()
            .map_err(|_| err(format!("number `{raw}` has too many digits")))?;
        if mantissa == 0 {
            return Ok(Decimal {
                num: 0,
                den: 1,
                source: raw.to_string(),
            });
        }
        // value = mantissa * 10^(exponent - frac.len())
        let scale = exponent - i64::try_from(frac.len()).unwrap_or(i64::MAX);
        let (num_mag, den) = if scale >= 0 {
            let shift =
                u32::try_from(scale).map_err(|_| err(format!("number `{raw}` is out of range")))?;
            let num = mantissa
                .checked_mul(10u128.pow(shift))
                .ok_or_else(|| err(format!("number `{raw}` is out of range")))?;
            (num, 1u128)
        } else {
            let places = -scale;
            if places > DECIMAL_PLACES_MAX {
                return Err(err(format!(
                    "number `{raw}` has more than {DECIMAL_PLACES_MAX} decimal places"
                )));
            }
            let den = 10u128.pow(u32::try_from(places).unwrap_or(u32::MAX));
            (mantissa, den)
        };
        if num_mag >= DECIMAL_VALUE_MAX * den {
            return Err(err(format!(
                "number `{raw}` exceeds the {DECIMAL_VALUE_MAX} bound"
            )));
        }
        let num =
            i128::try_from(num_mag).map_err(|_| err(format!("number `{raw}` is out of range")))?;
        Ok(Decimal {
            num: if negative { -num } else { num },
            den,
            source: raw.to_string(),
        })
    }

    /// True when this value is at or above `floor`, computed by
    /// exact integer cross-multiplication.
    #[must_use]
    pub fn at_or_above(&self, floor_num: u128, floor_den: u128) -> bool {
        if self.num < 0 {
            return false;
        }
        let lhs = (self.num as u128) * floor_den;
        let rhs = floor_num * self.den;
        lhs >= rhs
    }
}

/// A verdict-artefact parse failure: a named refusal, never a panic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    /// What is wrong, in one line.
    pub message: String,
}

fn err(message: String) -> ParseError {
    ParseError { message }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for ParseError {}

/// A parsed JSON value. Numbers keep their source text so floor
/// comparisons can be exact.
#[derive(Debug, Clone, PartialEq)]
enum JsonValue {
    Null,
    Bool(bool),
    Number(String),
    Text(String),
    Array(Vec<JsonValue>),
    Object(Vec<(String, JsonValue)>),
}

/// The typed serve-verdict/1 artefact, extracted from the JSON.
#[derive(Debug, Clone, PartialEq)]
pub struct VerdictFile {
    /// `run_id`.
    pub run_id: String,
    /// `engine`.
    pub engine: String,
    /// `verdict` — the raw string (`VALID` or `INVALID`).
    pub verdict: String,
    /// `classification` — one of the contract's closed set.
    pub classification: String,
    /// `retryable`.
    pub retryable: bool,
    /// `reason`.
    pub reason: String,
    /// `binary.sha256`, lowercase hex.
    pub binary_sha256: String,
    /// `binary.path`.
    pub binary_path: String,
    /// `binary.version`.
    pub binary_version: String,
    /// `device.resident_name` (null when nothing was resident).
    pub resident_name: Option<String>,
    /// `device.resident_uuid` (null when nothing was resident).
    pub resident_uuid: Option<String>,
    /// `residency.resident_mib` (null when not measured).
    pub resident_mib: Option<u64>,
    /// `residency.floor_mib` as recorded by the driver.
    pub residency_floor_mib: u64,
    /// `log_scan.pass`.
    pub log_scan_pass: bool,
    /// `log_scan.pattern_set`.
    pub log_pattern_set: String,
    /// `log_scan.matched`.
    pub log_matched: Vec<String>,
    /// `log_scan.fallback_hits`.
    pub log_fallback_hits: Vec<String>,
    /// `probe.measured_tok_per_s` (null when not measured).
    pub probe_measured: Option<Decimal>,
    /// `probe.floor_tok_per_s` as recorded by the driver.
    pub probe_floor: Decimal,
    /// `report` file name, when one was written.
    pub report: Option<String>,
}

const CLASSIFICATIONS: [&str; 9] = [
    "ok",
    "contention",
    "preflight-identity",
    "preflight-residency",
    "preflight-logscan",
    "preflight-throughput",
    "interrupted",
    "server-error",
    "battery-error",
];

const TOP_KEYS: [&str; 16] = [
    "format",
    "run_id",
    "engine",
    "verdict",
    "classification",
    "retryable",
    "reason",
    "started_at",
    "finished_at",
    "binary",
    "device",
    "residency",
    "log_scan",
    "probe",
    "case_timeout_s",
    "report",
];

/// Parse verdict-artefact text as serve-verdict/1.
pub fn parse_verdict(text: &str) -> Result<VerdictFile, ParseError> {
    let mut parser = Parser {
        bytes: text.as_bytes(),
        pos: 0,
        values: 0,
    };
    let value = parser.parse_value(0)?;
    parser.skip_ws();
    if parser.pos != parser.bytes.len() {
        return Err(err(format!(
            "trailing content after the JSON value at byte {}",
            parser.pos
        )));
    }
    let root = as_object(&value, "verdict artefact")?;
    require_exact_keys(root, &TOP_KEYS, "verdict artefact")?;

    let format = get_string(root, "format")?;
    if format != "serve-verdict/1" {
        return Err(err(format!(
            "format tag is `{format}`, not `serve-verdict/1`"
        )));
    }
    let verdict = get_string(root, "verdict")?;
    if verdict != "VALID" && verdict != "INVALID" {
        return Err(err(format!(
            "`verdict` must be `VALID` or `INVALID`, not `{verdict}`"
        )));
    }
    let classification = get_string(root, "classification")?;
    if !CLASSIFICATIONS.contains(&classification.as_str()) {
        return Err(err(format!(
            "`classification` value `{classification}` is not in the closed set"
        )));
    }
    let retryable = get_bool(root, "retryable")?;
    if retryable && classification != "contention" {
        return Err(err(
            "`retryable` is true but `classification` is not `contention`".to_string(),
        ));
    }
    // Timestamp fields are carried as strings; their ISO-8601
    // shape is the writer's contract, not a gate check.
    let _ = get_string(root, "started_at")?;
    let _ = get_string(root, "finished_at")?;
    let _ = get_decimal(root, "case_timeout_s")?;

    let binary = as_object(get(root, "binary")?, "`binary`")?;
    require_exact_keys(binary, &["path", "sha256", "version"], "`binary`")?;
    let binary_sha256 = get_string(binary, "sha256")?;
    if !(binary_sha256.len() == 64 && binary_sha256.bytes().all(|b| b.is_ascii_hexdigit())) {
        return Err(err("`binary.sha256` must be 64 hex characters".to_string()));
    }

    let device = as_object(get(root, "device")?, "`device`")?;
    require_exact_keys(
        device,
        &[
            "declared_name",
            "declared_uuid",
            "resident_name",
            "resident_uuid",
        ],
        "`device`",
    )?;
    let _ = get_string(device, "declared_name")?;
    let _ = get_string(device, "declared_uuid")?;

    let residency = as_object(get(root, "residency")?, "`residency`")?;
    require_exact_keys(
        residency,
        &["server_pid", "floor_mib", "resident_mib"],
        "`residency`",
    )?;
    let _ = get_optional_u64(residency, "server_pid")?;

    let log_scan = as_object(get(root, "log_scan")?, "`log_scan`")?;
    require_exact_keys(
        log_scan,
        &["pattern_set", "pass", "matched", "fallback_hits"],
        "`log_scan`",
    )?;

    let probe = as_object(get(root, "probe")?, "`probe`")?;
    require_exact_keys(
        probe,
        &["floor_tok_per_s", "measured_tok_per_s", "completion_tokens"],
        "`probe`",
    )?;
    let _ = get_optional_u64(probe, "completion_tokens")?;

    Ok(VerdictFile {
        run_id: get_string(root, "run_id")?,
        engine: get_string(root, "engine")?,
        verdict: verdict.to_string(),
        classification: classification.to_string(),
        retryable,
        reason: get_string(root, "reason")?,
        binary_sha256: binary_sha256.to_lowercase(),
        binary_path: get_string(binary, "path")?,
        binary_version: get_string(binary, "version")?,
        resident_name: get_optional_string(device, "resident_name")?,
        resident_uuid: get_optional_string(device, "resident_uuid")?,
        resident_mib: get_optional_u64(residency, "resident_mib")?,
        residency_floor_mib: get_u64(residency, "floor_mib")?,
        log_scan_pass: get_bool(log_scan, "pass")?,
        log_pattern_set: get_string(log_scan, "pattern_set")?,
        log_matched: get_string_array(log_scan, "matched")?,
        log_fallback_hits: get_string_array(log_scan, "fallback_hits")?,
        probe_measured: get_optional_decimal(probe, "measured_tok_per_s")?,
        probe_floor: get_decimal(probe, "floor_tok_per_s")?,
        report: get_optional_string(root, "report")?,
    })
}

fn get<'a>(object: &'a [(String, JsonValue)], key: &str) -> Result<&'a JsonValue, ParseError> {
    object
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v)
        .ok_or_else(|| err(format!("missing key `{key}`")))
}

fn as_object<'a>(
    value: &'a JsonValue,
    what: &str,
) -> Result<&'a [(String, JsonValue)], ParseError> {
    match value {
        JsonValue::Object(entries) => Ok(entries),
        _ => Err(err(format!("{what} must be a JSON object"))),
    }
}

fn require_exact_keys(
    object: &[(String, JsonValue)],
    expected: &[&str],
    what: &str,
) -> Result<(), ParseError> {
    if object.len() != expected.len() {
        return Err(err(format!(
            "{what} must carry exactly {} keys, found {}",
            expected.len(),
            object.len()
        )));
    }
    for key in expected {
        if !object.iter().any(|(k, _)| k == key) {
            return Err(err(format!("{what} is missing key `{key}`")));
        }
    }
    Ok(())
}

fn get_string(object: &[(String, JsonValue)], key: &str) -> Result<String, ParseError> {
    match get(object, key)? {
        JsonValue::Text(text) => Ok(text.clone()),
        _ => Err(err(format!("`{key}` must be a string"))),
    }
}

fn get_optional_string(
    object: &[(String, JsonValue)],
    key: &str,
) -> Result<Option<String>, ParseError> {
    match get(object, key)? {
        JsonValue::Null => Ok(None),
        JsonValue::Text(text) => Ok(Some(text.clone())),
        _ => Err(err(format!("`{key}` must be a string or null"))),
    }
}

fn get_bool(object: &[(String, JsonValue)], key: &str) -> Result<bool, ParseError> {
    match get(object, key)? {
        JsonValue::Bool(value) => Ok(*value),
        _ => Err(err(format!("`{key}` must be a boolean"))),
    }
}

fn get_u64(object: &[(String, JsonValue)], key: &str) -> Result<u64, ParseError> {
    match get(object, key)? {
        JsonValue::Number(raw) => parse_u64(raw, key),
        _ => Err(err(format!("`{key}` must be an integer"))),
    }
}

fn get_optional_u64(object: &[(String, JsonValue)], key: &str) -> Result<Option<u64>, ParseError> {
    match get(object, key)? {
        JsonValue::Null => Ok(None),
        JsonValue::Number(raw) => Ok(Some(parse_u64(raw, key)?)),
        _ => Err(err(format!("`{key}` must be an integer or null"))),
    }
}

fn parse_u64(raw: &str, key: &str) -> Result<u64, ParseError> {
    if raw.contains(['.', 'e', 'E']) {
        return Err(err(format!("`{key}` must be an integer, not `{raw}`")));
    }
    raw.parse::<u64>().map_err(|_| {
        err(format!(
            "`{key}` value `{raw}` is not a non-negative integer"
        ))
    })
}

fn get_decimal(object: &[(String, JsonValue)], key: &str) -> Result<Decimal, ParseError> {
    match get(object, key)? {
        JsonValue::Number(raw) => Decimal::parse(raw),
        _ => Err(err(format!("`{key}` must be a number"))),
    }
}

fn get_optional_decimal(
    object: &[(String, JsonValue)],
    key: &str,
) -> Result<Option<Decimal>, ParseError> {
    match get(object, key)? {
        JsonValue::Null => Ok(None),
        JsonValue::Number(raw) => Ok(Some(Decimal::parse(raw)?)),
        _ => Err(err(format!("`{key}` must be a number or null"))),
    }
}

fn get_string_array(object: &[(String, JsonValue)], key: &str) -> Result<Vec<String>, ParseError> {
    match get(object, key)? {
        JsonValue::Array(items) => {
            let mut out = Vec::with_capacity(items.len());
            for item in items {
                match item {
                    JsonValue::Text(text) => out.push(text.clone()),
                    _ => return Err(err(format!("`{key}` entries must be strings"))),
                }
            }
            Ok(out)
        }
        _ => Err(err(format!("`{key}` must be an array"))),
    }
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
    values: usize,
}

impl Parser<'_> {
    fn parse_value(&mut self, depth: usize) -> Result<JsonValue, ParseError> {
        if depth > JSON_DEPTH_MAX {
            return Err(err(format!("JSON nesting exceeds {JSON_DEPTH_MAX} levels")));
        }
        self.values += 1;
        if self.values > JSON_VALUES_MAX {
            return Err(err(format!("JSON exceeds {JSON_VALUES_MAX} values")));
        }
        self.skip_ws();
        let byte = self
            .peek()
            .ok_or_else(|| err("unexpected end of JSON input".to_string()))?;
        match byte {
            b'{' => self.parse_object(depth),
            b'[' => self.parse_array(depth),
            b'"' => Ok(JsonValue::Text(self.parse_string()?)),
            b't' => self.parse_literal("true", JsonValue::Bool(true)),
            b'f' => self.parse_literal("false", JsonValue::Bool(false)),
            b'n' => self.parse_literal("null", JsonValue::Null),
            b'-' | b'0'..=b'9' => self.parse_number(),
            other => Err(err(format!(
                "unexpected character `{}` at byte {}",
                other as char, self.pos
            ))),
        }
    }

    fn parse_object(&mut self, depth: usize) -> Result<JsonValue, ParseError> {
        self.pos += 1; // consume '{'
        let mut entries: Vec<(String, JsonValue)> = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Ok(JsonValue::Object(entries));
        }
        loop {
            self.skip_ws();
            if self.peek() != Some(b'"') {
                return Err(err(format!("expected an object key at byte {}", self.pos)));
            }
            let key = self.parse_string()?;
            if entries.iter().any(|(k, _)| *k == key) {
                return Err(err(format!("duplicate object key `{key}`")));
            }
            if entries.len() >= JSON_OBJECT_KEYS_MAX {
                return Err(err(format!("object exceeds {JSON_OBJECT_KEYS_MAX} keys")));
            }
            self.skip_ws();
            if self.peek() != Some(b':') {
                return Err(err(format!("expected `:` at byte {}", self.pos)));
            }
            self.pos += 1;
            let value = self.parse_value(depth + 1)?;
            entries.push((key, value));
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    return Ok(JsonValue::Object(entries));
                }
                _ => return Err(err(format!("expected `,` or `}}` at byte {}", self.pos))),
            }
        }
    }

    fn parse_array(&mut self, depth: usize) -> Result<JsonValue, ParseError> {
        self.pos += 1; // consume '['
        let mut items = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return Ok(JsonValue::Array(items));
        }
        loop {
            let value = self.parse_value(depth + 1)?;
            items.push(value);
            if items.len() > JSON_ARRAY_ITEMS_MAX {
                return Err(err(format!("array exceeds {JSON_ARRAY_ITEMS_MAX} items")));
            }
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b']') => {
                    self.pos += 1;
                    return Ok(JsonValue::Array(items));
                }
                _ => return Err(err(format!("expected `,` or `]` at byte {}", self.pos))),
            }
        }
    }

    fn parse_string(&mut self) -> Result<String, ParseError> {
        self.pos += 1; // consume opening quote
        let mut out = String::new();
        loop {
            let byte = self
                .peek()
                .ok_or_else(|| err("unterminated string".to_string()))?;
            self.pos += 1;
            match byte {
                b'"' => return Ok(out),
                b'\\' => self.parse_escape(&mut out)?,
                0x00..=0x1f => {
                    return Err(err("unescaped control character in string".to_string()));
                }
                _ => {
                    // Re-decode the full UTF-8 sequence starting here:
                    // the input is a &str, so sequences are whole.
                    let start = self.pos - 1;
                    let tail = &self.bytes[start..];
                    let text = std::str::from_utf8(tail)
                        .map_err(|_| err("invalid UTF-8 in string".to_string()))?;
                    let ch = text
                        .chars()
                        .next()
                        .ok_or_else(|| err("invalid UTF-8 in string".to_string()))?;
                    out.push(ch);
                    self.pos = start + ch.len_utf8();
                }
            }
            if out.len() > JSON_STRING_BYTES_MAX {
                return Err(err(format!("string exceeds {JSON_STRING_BYTES_MAX} bytes")));
            }
        }
    }

    fn parse_escape(&mut self, out: &mut String) -> Result<(), ParseError> {
        let byte = self
            .peek()
            .ok_or_else(|| err("unterminated escape".to_string()))?;
        self.pos += 1;
        match byte {
            b'"' => out.push('"'),
            b'\\' => out.push('\\'),
            b'/' => out.push('/'),
            b'b' => out.push('\u{0008}'),
            b'f' => out.push('\u{000c}'),
            b'n' => out.push('\n'),
            b'r' => out.push('\r'),
            b't' => out.push('\t'),
            b'u' => {
                let first = self.parse_hex4()?;
                if (0xd800..0xdc00).contains(&first) {
                    // High surrogate: a low-surrogate escape must follow.
                    if self.peek() == Some(b'\\') && self.bytes.get(self.pos + 1) == Some(&b'u') {
                        self.pos += 2;
                        let second = self.parse_hex4()?;
                        if !(0xdc00..0xe000).contains(&second) {
                            return Err(err("invalid low surrogate in string escape".to_string()));
                        }
                        let code = 0x1_0000 + ((first - 0xd800) << 10) + (second - 0xdc00);
                        let ch = char::from_u32(code)
                            .ok_or_else(|| err("invalid unicode escape".to_string()))?;
                        out.push(ch);
                    } else {
                        return Err(err("unpaired high surrogate in string escape".to_string()));
                    }
                } else if (0xdc00..0xe000).contains(&first) {
                    return Err(err("unpaired low surrogate in string escape".to_string()));
                } else {
                    let ch = char::from_u32(first)
                        .ok_or_else(|| err("invalid unicode escape".to_string()))?;
                    out.push(ch);
                }
            }
            other => {
                return Err(err(format!("invalid escape character `{}`", other as char)));
            }
        }
        Ok(())
    }

    fn parse_hex4(&mut self) -> Result<u32, ParseError> {
        let mut value: u32 = 0;
        for _ in 0..4 {
            let byte = self
                .peek()
                .ok_or_else(|| err("unterminated unicode escape".to_string()))?;
            let digit = (byte as char)
                .to_digit(16)
                .ok_or_else(|| err("invalid hex digit in unicode escape".to_string()))?;
            value = value * 16 + digit;
            self.pos += 1;
        }
        Ok(value)
    }

    fn parse_number(&mut self) -> Result<JsonValue, ParseError> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        match self.peek() {
            Some(b'0') => self.pos += 1,
            Some(b'1'..=b'9') => {
                while matches!(self.peek(), Some(b'0'..=b'9')) {
                    self.pos += 1;
                }
            }
            _ => return Err(err(format!("invalid number at byte {start}"))),
        }
        if self.peek() == Some(b'.') {
            self.pos += 1;
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return Err(err(format!("invalid number fraction at byte {start}")));
            }
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.pos += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.pos += 1;
            }
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return Err(err(format!("invalid number exponent at byte {start}")));
            }
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
        }
        let raw = std::str::from_utf8(&self.bytes[start..self.pos])
            .map_err(|_| err("invalid number".to_string()))?;
        Ok(JsonValue::Number(raw.to_string()))
    }

    fn parse_literal(&mut self, word: &str, value: JsonValue) -> Result<JsonValue, ParseError> {
        if self.bytes[self.pos..].starts_with(word.as_bytes()) {
            self.pos += word.len();
            Ok(value)
        } else {
            Err(err(format!("invalid literal at byte {}", self.pos)))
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decimal_exact_comparisons() {
        let measured = Decimal::parse("12.50").expect("decimal");
        assert!(measured.at_or_above(125, 10));
        assert!(measured.at_or_above(25, 2));
        assert!(!measured.at_or_above(126, 10));
        let under = Decimal::parse("9.999").expect("decimal");
        assert!(!under.at_or_above(10, 1));
        let exact = Decimal::parse("10.0").expect("decimal");
        assert!(exact.at_or_above(10, 1));
    }

    #[test]
    fn decimal_exponent_forms() {
        let value = Decimal::parse("1e2").expect("decimal");
        assert_eq!(value.num, 100);
        assert_eq!(value.den, 1);
        let value = Decimal::parse("1.5e-1").expect("decimal");
        assert_eq!(value.num, 15);
        assert_eq!(value.den, 100);
    }

    #[test]
    fn decimal_rejects_out_of_bounds() {
        assert!(Decimal::parse("0.0000000000001").is_err());
        assert!(Decimal::parse("9999999999999").is_err());
        assert!(Decimal::parse("1e100").is_err());
    }
}
