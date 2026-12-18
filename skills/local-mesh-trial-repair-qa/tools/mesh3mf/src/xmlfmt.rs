//! Text formatting for the 3MF model XML both binaries emit. The
//! XML is built as strings; every attribute value passes through
//! [`escape_attr`], and every number through [`fmt_f64`], so the
//! output is a pure function of the input — no locale, no float
//! formatting drift, no map iteration order anywhere.

/// Escape a string for use inside a double-quoted XML attribute
/// value: the five predefined entities.
#[must_use]
pub fn escape_attr(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

/// Format a finite f64 as the shortest round-trip decimal (Rust's
/// `Display`), with negative zero normalized to `0` so a mirrored
/// origin never prints as `-0`.
///
/// Shortest-round-trip is the round-trip contract: a reader parsing
/// the decimal with correct rounding (the estate checker's Python
/// `float`, any conforming XML consumer) recovers the exact f64.
/// For vertex coordinates widened exactly from binary-STL f32s, that
/// means the parsed value is the stored f32, bit for bit.
///
/// # Panics
/// If `value` is NaN or infinite — callers validate finiteness
/// before formatting (the emitter refuses non-finite input with a
/// typed error upstream).
#[must_use]
pub fn fmt_f64(value: f64) -> String {
    assert!(value.is_finite(), "emitted numbers are finite by contract");
    let text = value.to_string();
    if text == "-0" { "0".to_string() } else { text }
}

#[cfg(test)]
mod tests {
    use super::{escape_attr, fmt_f64};

    #[test]
    fn escapes_all_five_predefined_entities() {
        assert_eq!(escape_attr("&<>\"'"), "&amp;&lt;&gt;&quot;&apos;");
        assert_eq!(escape_attr("plain-1.0"), "plain-1.0");
    }

    #[test]
    fn formats_numbers_without_drift() {
        assert_eq!(fmt_f64(10.0), "10");
        assert_eq!(fmt_f64(0.0), "0");
        assert_eq!(fmt_f64(-0.0), "0");
        assert_eq!(fmt_f64(-1.0), "-1");
        assert_eq!(fmt_f64(0.5), "0.5");
    }

    #[test]
    fn widened_f32_formats_to_its_exact_decimal() {
        // f32 0.1 widened to f64 is 0.10000000149011612 (not the f64
        // nearest 0.1); the emitted string must parse back to the
        // widened value, so it cannot be the short "0.1".
        let widened = f64::from(0.1_f32);
        let text = fmt_f64(widened);
        assert_eq!(text.parse::<f64>().unwrap(), widened);
        assert_ne!(text, "0.1");
    }
}
