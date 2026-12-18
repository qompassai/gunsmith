//! Minimal JSON reader/writer for manifests, prompt sets, construction
//! records, and llama-server responses. Zero-dependency by design.
//!
//! Contracts: the parser is bounded (input bytes and nesting depth are
//! caller-supplied budgets) and rejects trailing garbage, duplicate-free
//! but order-preserving objects, and non-finite numbers. The writer is
//! deterministic: object keys are emitted in sorted order, so the same
//! value always serialises to the same bytes — construction records are
//! compared by hash across rebuilds.

use crate::Error;

/// A parsed JSON value. Objects preserve insertion order in memory; the
/// writer sorts keys, so in-memory order never leaks into artefacts.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Value>),
    Obj(Vec<(String, Value)>),
}

impl Value {
    pub fn get(&self, key: &str) -> Option<&Value> {
        match self {
            Value::Obj(pairs) => pairs.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::Str(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Value::Num(n) => Some(*n),
            _ => None,
        }
    }

    pub fn as_arr(&self) -> Option<&[Value]> {
        match self {
            Value::Arr(items) => Some(items),
            _ => None,
        }
    }

    /// Serialise deterministically (sorted object keys, no whitespace).
    pub fn write(&self) -> String {
        let mut out = String::new();
        self.write_into(&mut out);
        out
    }

    fn write_into(&self, out: &mut String) {
        match self {
            Value::Null => out.push_str("null"),
            Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            Value::Num(n) => out.push_str(&format_number(*n)),
            Value::Str(s) => write_json_string(s, out),
            Value::Arr(items) => {
                out.push('[');
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    item.write_into(out);
                }
                out.push(']');
            }
            Value::Obj(pairs) => {
                let mut sorted: Vec<&(String, Value)> = pairs.iter().collect();
                sorted.sort_by(|a, b| a.0.cmp(&b.0));
                out.push('{');
                for (i, (key, value)) in sorted.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    write_json_string(key, out);
                    out.push(':');
                    value.write_into(out);
                }
                out.push('}');
            }
        }
    }
}

/// Numbers in artefacts are either integers (counts, dims) or f64
/// parameters (lambda, scale). Integers print without a fraction;
/// other values use Rust's shortest round-trip form, which is stable
/// across runs on the same toolchain.
fn format_number(n: f64) -> String {
    if n.is_finite() && n.fract() == 0.0 && n.abs() < 9_007_199_254_740_992.0 {
        format!("{}", n as i64)
    } else {
        format!("{n}")
    }
}

fn write_json_string(s: &str, out: &mut String) {
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

/// Parse JSON text. `depth_max` bounds nesting; inputs larger than the
/// caller's byte budget must be refused before calling.
pub fn parse(text: &str, depth_max: usize) -> Result<Value, Error> {
    let mut parser = Parser {
        bytes: text.as_bytes(),
        pos: 0,
        depth_max,
    };
    let value = parser.parse_value(0)?;
    parser.skip_ws();
    if parser.pos != parser.bytes.len() {
        return Err(Error::Json(format!(
            "trailing bytes at offset {}",
            parser.pos
        )));
    }
    Ok(value)
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
    depth_max: usize,
}

impl Parser<'_> {
    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len()
            && matches!(self.bytes[self.pos], b' ' | b'\t' | b'\n' | b'\r')
        {
            self.pos += 1;
        }
    }

    fn peek(&self) -> Result<u8, Error> {
        self.bytes
            .get(self.pos)
            .copied()
            .ok_or_else(|| Error::Json("unexpected end of input".to_string()))
    }

    fn parse_value(&mut self, depth: usize) -> Result<Value, Error> {
        if depth > self.depth_max {
            return Err(Error::Json("nesting deeper than budget".to_string()));
        }
        self.skip_ws();
        match self.peek()? {
            b'{' => self.parse_object(depth),
            b'[' => self.parse_array(depth),
            b'"' => Ok(Value::Str(self.parse_string()?)),
            b't' => self.parse_literal("true", Value::Bool(true)),
            b'f' => self.parse_literal("false", Value::Bool(false)),
            b'n' => self.parse_literal("null", Value::Null),
            b'-' | b'0'..=b'9' => self.parse_number(),
            other => Err(Error::Json(format!(
                "unexpected byte 0x{other:02x} at offset {}",
                self.pos
            ))),
        }
    }

    fn parse_literal(&mut self, literal: &str, value: Value) -> Result<Value, Error> {
        if self.bytes.len() - self.pos >= literal.len()
            && &self.bytes[self.pos..self.pos + literal.len()] == literal.as_bytes()
        {
            self.pos += literal.len();
            Ok(value)
        } else {
            Err(Error::Json(format!("bad literal at offset {}", self.pos)))
        }
    }

    fn parse_number(&mut self) -> Result<Value, Error> {
        let start = self.pos;
        while self.pos < self.bytes.len()
            && matches!(
                self.bytes[self.pos],
                b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9'
            )
        {
            self.pos += 1;
        }
        let text = std::str::from_utf8(&self.bytes[start..self.pos])
            .map_err(|_| Error::Json("number is not utf8".to_string()))?;
        let n: f64 = text
            .parse()
            .map_err(|_| Error::Json(format!("bad number '{text}'")))?;
        if !n.is_finite() {
            return Err(Error::Json("non-finite number refused".to_string()));
        }
        Ok(Value::Num(n))
    }

    fn parse_string(&mut self) -> Result<String, Error> {
        // Caller has peeked the opening quote.
        self.pos += 1;
        let mut out = String::new();
        loop {
            let byte = self.peek()?;
            self.pos += 1;
            match byte {
                b'"' => return Ok(out),
                b'\\' => {
                    let esc = self.peek()?;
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
                            let cp = self.parse_hex4()?;
                            if (0xD800..0xDC00).contains(&cp) {
                                // High surrogate: a low surrogate must follow.
                                if self.peek()? == b'\\' {
                                    self.pos += 1;
                                    if self.peek()? == b'u' {
                                        self.pos += 1;
                                        let low = self.parse_hex4()?;
                                        let combined = 0x1_0000
                                            + (((cp - 0xD800) as u32) << 10)
                                            + (low as u32).wrapping_sub(0xDC00);
                                        out.push(char::from_u32(combined).unwrap_or('\u{FFFD}'));
                                    } else {
                                        return Err(Error::Json("lone high surrogate".to_string()));
                                    }
                                } else {
                                    return Err(Error::Json("lone high surrogate".to_string()));
                                }
                            } else {
                                out.push(char::from_u32(cp as u32).unwrap_or('\u{FFFD}'));
                            }
                        }
                        other => {
                            return Err(Error::Json(format!("bad escape 0x{other:02x}")));
                        }
                    }
                }
                _ => {
                    // Consume one full UTF-8 char (byte already consumed).
                    let mut buf = [0u8; 4];
                    buf[0] = byte;
                    let width = utf8_width(byte);
                    if width == 0 {
                        return Err(Error::Json("invalid utf8 lead byte".to_string()));
                    }
                    for slot in buf.iter_mut().take(width).skip(1) {
                        *slot = self.peek()?;
                        self.pos += 1;
                    }
                    let text = std::str::from_utf8(&buf[..width])
                        .map_err(|_| Error::Json("invalid utf8 in string".to_string()))?;
                    out.push_str(text);
                }
            }
        }
    }

    fn parse_hex4(&mut self) -> Result<u16, Error> {
        if self.pos + 4 > self.bytes.len() {
            return Err(Error::Json("short \\u escape".to_string()));
        }
        let text = std::str::from_utf8(&self.bytes[self.pos..self.pos + 4])
            .map_err(|_| Error::Json("bad \\u escape".to_string()))?;
        self.pos += 4;
        u16::from_str_radix(text, 16).map_err(|_| Error::Json(format!("bad \\u escape '{text}'")))
    }

    fn parse_array(&mut self, depth: usize) -> Result<Value, Error> {
        self.pos += 1; // '['
        let mut items = Vec::new();
        self.skip_ws();
        if self.peek()? == b']' {
            self.pos += 1;
            return Ok(Value::Arr(items));
        }
        loop {
            items.push(self.parse_value(depth + 1)?);
            self.skip_ws();
            match self.peek()? {
                b',' => {
                    self.pos += 1;
                }
                b']' => {
                    self.pos += 1;
                    return Ok(Value::Arr(items));
                }
                other => {
                    return Err(Error::Json(format!(
                        "expected ',' or ']' at offset {}, saw 0x{other:02x}",
                        self.pos
                    )));
                }
            }
        }
    }

    fn parse_object(&mut self, depth: usize) -> Result<Value, Error> {
        self.pos += 1; // '{'
        let mut pairs = Vec::new();
        self.skip_ws();
        if self.peek()? == b'}' {
            self.pos += 1;
            return Ok(Value::Obj(pairs));
        }
        loop {
            self.skip_ws();
            if self.peek()? != b'"' {
                return Err(Error::Json(format!(
                    "object key must be a string at offset {}",
                    self.pos
                )));
            }
            let key = self.parse_string()?;
            self.skip_ws();
            if self.peek()? != b':' {
                return Err(Error::Json(format!("expected ':' at offset {}", self.pos)));
            }
            self.pos += 1;
            let value = self.parse_value(depth + 1)?;
            pairs.push((key, value));
            self.skip_ws();
            match self.peek()? {
                b',' => {
                    self.pos += 1;
                }
                b'}' => {
                    self.pos += 1;
                    return Ok(Value::Obj(pairs));
                }
                other => {
                    return Err(Error::Json(format!(
                        "expected ',' or '}}' at offset {}, saw 0x{other:02x}",
                        self.pos
                    )));
                }
            }
        }
    }
}

fn utf8_width(lead: u8) -> usize {
    match lead {
        0x00..=0x7F => 1,
        0xC2..=0xDF => 2,
        0xE0..=0xEF => 3,
        0xF0..=0xF4 => 4,
        _ => 0,
    }
}

/// Convenience constructors for manifests and records.
pub fn obj(pairs: Vec<(&str, Value)>) -> Value {
    Value::Obj(pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

/// Same, for owned keys (class names read from a record).
pub fn obj_owned(pairs: Vec<(String, Value)>) -> Value {
    Value::Obj(pairs)
}

pub fn str_value(s: &str) -> Value {
    Value::Str(s.to_string())
}

pub fn num_value(n: f64) -> Value {
    Value::Num(n)
}

pub fn int_value(n: i64) -> Value {
    Value::Num(n as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_is_byte_stable() {
        let value = obj(vec![
            ("b", int_value(2)),
            ("a", Value::Arr(vec![str_value("x"), num_value(0.5)])),
        ]);
        let once = value.write();
        let parsed = parse(&once, 32).expect("parse");
        assert_eq!(parsed.write(), once);
        assert_eq!(once, "{\"a\":[\"x\",0.5],\"b\":2}");
    }

    #[test]
    fn trailing_garbage_is_refused() {
        assert!(parse("{\"a\":1} junk", 32).is_err());
    }

    #[test]
    fn deep_nesting_is_refused() {
        let text = "[[[[[[[[[[1]]]]]]]]]]";
        assert!(parse(text, 4).is_err());
    }

    #[test]
    fn unicode_escapes_decode() {
        let value = parse("\"\\u0416\\ud83d\\ude00\"", 32).expect("parse");
        assert_eq!(value, Value::Str("Ж😀".to_string()));
    }
}
