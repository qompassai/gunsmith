//! The signature matchers.
//!
//! Matchers are keyed by the registry's pattern-class strings and
//! emit signature ids; tiers come from the registry data, never
//! from the matcher. All matchers are pure functions of (lock,
//! tokens, file text) — no clock, no environment, no filesystem —
//! which is what makes the report byte-identical across runs.
//!
//! Anti-fooling, per the skill: signatures match *resolved* values.
//! `var(--x)` references are resolved through the token set before
//! scale checks, and a colour literal carried by a local variable
//! (a custom property defined outside any token source) is still a
//! raw literal — only token-source definitions and lock-declared
//! values are exempt.

use std::collections::{BTreeMap, BTreeSet};

use crate::lock::{Lock, approx, find_hexes, normalise_hex};
use crate::registry::Registry;
use crate::report::Finding;
use crate::tokens::{Role, TokenSet, classify_role, contrast_ratio};
use crate::{InputError, InputFile, Kind, kind_of};

pub struct Ctx<'a> {
    pub reg: &'a Registry,
    pub lock: &'a Lock,
    pub tokens: &'a TokenSet,
    pub catalogue: Option<&'a Catalogue>,
    pub token_files: BTreeSet<String>,
}

fn push(ctx: &Ctx, out: &mut Vec<Finding>, path: &str, line: usize, id: &str, message: String) {
    out.push(Finding {
        path: path.to_string(),
        line,
        id: id.to_string(),
        tier: ctx.reg.tier_of(id),
        message,
    });
}

// ---------------------------------------------------------------------------
// Dispatch
// ---------------------------------------------------------------------------

pub fn scan_file(ctx: &Ctx, file: &InputFile, out: &mut Vec<Finding>) {
    match kind_of(&file.display) {
        Kind::Css => scan_css(ctx, file, out),
        Kind::Slint => scan_slint(ctx, file, out),
        Kind::Html => {
            scan_zoom(ctx, file, out);
            scan_placeholder(ctx, file, out);
        }
        Kind::Host | Kind::Other => {
            scan_placeholder(ctx, file, out);
        }
    }
    // DD-13 (CSS arm): var(--x) references with no definition.
    if kind_of(&file.display) == Kind::Css {
        let stripped = crate::tokens::strip_css_comments(&file.text);
        for (idx, line) in stripped.lines().enumerate() {
            for key in var_refs(line) {
                if !ctx.tokens.is_defined(&key) {
                    push(
                        ctx,
                        out,
                        &file.display,
                        idx + 1,
                        "DD-13",
                        format!("var({key}) references a token that no token source defines"),
                    );
                }
            }
        }
    }
}

/// All `var(--name` reference keys on a line.
fn var_refs(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = line;
    while let Some(pos) = rest.find("var(") {
        let after = &rest[pos + 4..];
        let after = after.trim_start();
        if let Some(stripped) = after.strip_prefix("--") {
            let name: String = stripped
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
                .collect();
            if !name.is_empty() {
                out.push(format!("--{name}"));
            }
        }
        rest = &rest[pos + 4..];
    }
    out
}

/// Resolve var(--x) references in a value through the token set
/// (bounded recursion), so scale checks see resolved values.
fn resolve_value(ctx: &Ctx, value: &str) -> String {
    let mut current = value.to_string();
    for _ in 0..3 {
        let keys = var_refs(&current);
        if keys.is_empty() {
            break;
        }
        let mut next = current.clone();
        for key in keys {
            if let Some(def) = ctx.tokens.resolve(&key) {
                next = next.replace(&format!("var({key}"), &format!("({}", def.value));
                next = next.replace(&format!("var( {key}"), &format!("( {}", def.value));
            }
        }
        if next == current {
            break;
        }
        current = next;
    }
    current
}

// ---------------------------------------------------------------------------
// Shared literal / scale checks
// ---------------------------------------------------------------------------

/// DD-05: a colour literal in code position. `exempt` is true when
/// the literal sits in a token definition (token source or :root /
/// global context) — the caller computes it.
fn check_colour_literal(
    ctx: &Ctx,
    out: &mut Vec<Finding>,
    path: &str,
    line: usize,
    raw_literal: &str,
    normalised: &str,
    exempt: bool,
) {
    if exempt {
        return;
    }
    if ctx.lock.declared_colours.iter().any(|c| c == normalised) {
        return; // the lock itself declares this value
    }
    let names = ctx.tokens.token_names_for_hex(normalised);
    if !names.is_empty() {
        push(
            ctx,
            out,
            path,
            line,
            "DD-05",
            format!(
                "colour literal {raw_literal} duplicates token {} — use the token",
                names.join(", ")
            ),
        );
    } else {
        // Also match functional token values (rgb()/hsl()) textually.
        let norm = normalise_value_text(raw_literal);
        let fname = ctx
            .tokens
            .defs
            .iter()
            .find(|d| d.is_token && !d.key.is_empty() && normalise_value_text(&d.value) == norm)
            .map(|d| d.key.clone());
        match fname {
            Some(name) => push(
                ctx,
                out,
                path,
                line,
                "DD-05",
                format!("colour literal {raw_literal} duplicates token {name} — use the token"),
            ),
            None => push(
                ctx,
                out,
                path,
                line,
                "DD-05",
                format!(
                    "colour literal {raw_literal} is not declared in the lock or any token source"
                ),
            ),
        }
    }
}

fn normalise_value_text(v: &str) -> String {
    v.chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .to_ascii_lowercase()
}

/// Colour literals (hex + rgb()/hsl() functional forms) in a value.
fn colour_literals(value: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = find_hexes(value)
        .into_iter()
        .map(|h| (h.clone(), h))
        .collect();
    for fname in ["rgb(", "rgba(", "hsl(", "hsla("] {
        let mut rest = value;
        while let Some(pos) = rest.find(fname) {
            let after = &rest[pos..];
            if let Some(close) = after.find(')') {
                let lit = &after[..close + 1];
                out.push((lit.to_string(), normalise_value_text(lit)));
                rest = &after[close + 1..];
            } else {
                break;
            }
        }
    }
    out
}

/// Extract px lengths from a value: numbers with an explicit `px`
/// unit or bare numbers. Percentages and other units are skipped —
/// they cannot be resolved against a px scale deterministically.
fn px_lengths(value: &str) -> Vec<f64> {
    let bytes = value.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i].is_ascii_digit() && (i == 0 || !is_word_byte(bytes[i - 1])) {
            let start = i;
            let mut end = i;
            let mut seen_dot = false;
            while end < bytes.len() {
                let c = bytes[end];
                if c.is_ascii_digit() {
                    end += 1;
                } else if c == b'.' && !seen_dot {
                    seen_dot = true;
                    end += 1;
                } else {
                    break;
                }
            }
            let after = &value[end..];
            let unit_ok = after.starts_with("px")
                || after.is_empty()
                || after
                    .starts_with(|c: char| c.is_whitespace() || c == ';' || c == ')' || c == ',');
            if unit_ok && let Ok(v) = value[start..end].parse::<f64>() {
                out.push(v);
            }
            i = end.max(start + 1);
        } else {
            i += 1;
        }
    }
    out
}

fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'-' || b == b'.' || b == b'#'
}

const SPACING_PROPS: &[&str] = &[
    "margin",
    "margin-top",
    "margin-right",
    "margin-bottom",
    "margin-left",
    "padding",
    "padding-top",
    "padding-right",
    "padding-bottom",
    "padding-left",
    "gap",
    "row-gap",
    "column-gap",
];

const RADIUS_PROPS: &[&str] = &[
    "border-radius",
    "border-top-left-radius",
    "border-top-right-radius",
    "border-bottom-left-radius",
    "border-bottom-right-radius",
];

fn check_spacing(
    ctx: &Ctx,
    out: &mut Vec<Finding>,
    path: &str,
    line: usize,
    prop: &str,
    raw_value: &str,
) {
    if ctx.lock.space_steps.is_empty() && ctx.lock.space_base.is_none() {
        return; // DD-06 cannot run; coverage note carries it
    }
    let resolved = resolve_value(ctx, raw_value);
    for v in px_lengths(&resolved) {
        if !ctx.lock.space_on_scale(v) {
            push(
                ctx,
                out,
                path,
                line,
                "DD-06",
                format!("{prop}: {}px is off the lock's spacing scale", fmt_num(v)),
            );
            return;
        }
    }
}

fn check_radius(
    ctx: &Ctx,
    out: &mut Vec<Finding>,
    path: &str,
    line: usize,
    prop: &str,
    raw_value: &str,
) {
    if ctx.lock.shape_radii.is_empty() && !ctx.lock.shape_pill {
        return;
    }
    let resolved = resolve_value(ctx, raw_value);
    for v in px_lengths(&resolved) {
        if !ctx.lock.radius_on_scale(v) {
            push(
                ctx,
                out,
                path,
                line,
                "DD-07",
                format!("{prop}: {}px is off the lock's shape scale", fmt_num(v)),
            );
            return;
        }
    }
}

fn check_font_size(ctx: &Ctx, out: &mut Vec<Finding>, path: &str, line: usize, raw_value: &str) {
    let Some(min) = ctx.lock.type_min_px else {
        return;
    };
    let resolved = resolve_value(ctx, raw_value);
    for v in px_lengths(&resolved) {
        if v > 0.0 && v < min {
            push(
                ctx,
                out,
                path,
                line,
                "DD-12",
                format!(
                    "font size {}px is below the lock's minimum {}px",
                    fmt_num(v),
                    fmt_num(min)
                ),
            );
            return;
        }
    }
}

fn fmt_num(v: f64) -> String {
    if approx(v, v.round()) {
        format!("{}", v.round() as i64)
    } else {
        format!("{v}")
    }
}

// ---------------------------------------------------------------------------
// CSS
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
struct Decl {
    prop: String,
    value: String,
    line: usize,
}

#[derive(Debug)]
struct CssBlock {
    prelude: String,
    line: usize,
    decls: Vec<Decl>,
    children: Vec<CssBlock>,
}

/// A small CSS tree parser: blocks by braces, declarations by
/// semicolons, strings skipped. Good enough for the static
/// signatures; it renders nothing and claims nothing more.
fn parse_css(text: &str) -> Vec<CssBlock> {
    struct Frame {
        prelude: String,
        line: usize,
        decls: Vec<Decl>,
        children: Vec<CssBlock>,
    }
    let mut roots: Vec<CssBlock> = Vec::new();
    let mut stack: Vec<Frame> = Vec::new();
    let mut buf = String::new();
    let mut buf_line = 1usize;
    let mut buf_started = false;
    let mut line = 1usize;
    let mut in_str: Option<char> = None;
    let mut chars = text.chars().peekable();

    let flush_decl = |buf: &str, buf_line: usize, stack: &mut Vec<Frame>| {
        let t = buf.trim();
        if t.is_empty() {
            return;
        }
        if let Some((prop, value)) = t.split_once(':')
            && let Some(top) = stack.last_mut()
        {
            top.decls.push(Decl {
                prop: prop.trim().to_ascii_lowercase(),
                value: value.trim().to_string(),
                line: buf_line,
            });
        }
    };

    while let Some(c) = chars.next() {
        if c == '\n' {
            line += 1;
            buf.push(c);
            continue;
        }
        if let Some(q) = in_str {
            buf.push(c);
            if c == '\\' {
                if let Some(n) = chars.next() {
                    buf.push(n);
                }
            } else if c == q {
                in_str = None;
            }
            continue;
        }
        match c {
            '"' | '\'' => {
                in_str = Some(c);
                if !buf_started {
                    buf_started = true;
                    buf_line = line;
                }
                buf.push(c);
            }
            '{' => {
                let prelude = buf.trim().to_string();
                let pline = if buf_started { buf_line } else { line };
                stack.push(Frame {
                    prelude,
                    line: pline,
                    decls: Vec::new(),
                    children: Vec::new(),
                });
                buf.clear();
                buf_started = false;
            }
            ';' => {
                flush_decl(&buf.clone(), buf_line, &mut stack);
                buf.clear();
                buf_started = false;
            }
            '}' => {
                flush_decl(&buf.clone(), buf_line, &mut stack);
                buf.clear();
                buf_started = false;
                if let Some(frame) = stack.pop() {
                    let block = CssBlock {
                        prelude: frame.prelude,
                        line: frame.line,
                        decls: frame.decls,
                        children: frame.children,
                    };
                    if let Some(parent) = stack.last_mut() {
                        parent.children.push(block);
                    } else {
                        roots.push(block);
                    }
                }
            }
            _ => {
                if !buf_started && !c.is_whitespace() {
                    buf_started = true;
                    buf_line = line;
                }
                buf.push(c);
            }
        }
    }
    roots
}

fn scan_css(ctx: &Ctx, file: &InputFile, out: &mut Vec<Finding>) {
    let stripped = crate::tokens::strip_css_comments(&file.text);
    let blocks = parse_css(&stripped);
    let is_token_file = ctx.token_files.contains(&file.display);
    let mut card_rules: Vec<(String, usize, u64, bool)> = Vec::new();
    for block in &blocks {
        walk_css_block(
            ctx,
            file,
            block,
            false,
            false,
            is_token_file,
            out,
            &mut card_rules,
        );
    }
    // DD-11: >=4 distinct selectors sharing one declaration block
    // that carries card-shaped properties.
    let mut groups: BTreeMap<u64, Vec<(String, usize)>> = BTreeMap::new();
    for (selector, line, hash, cardish) in &card_rules {
        if *cardish {
            groups
                .entry(*hash)
                .or_default()
                .push((selector.clone(), *line));
        }
    }
    for (_, members) in groups {
        let mut selectors: Vec<&(String, usize)> = members.iter().collect();
        selectors.sort();
        selectors.dedup_by(|a, b| a.0 == b.0);
        if selectors.len() >= 4 {
            push(
                ctx,
                out,
                &file.display,
                selectors[0].1,
                "DD-11",
                format!(
                    "{} selectors share one identical declaration block (repeated identical card grid)",
                    selectors.len()
                ),
            );
        }
    }
    scan_zoom(ctx, file, out);
    scan_placeholder(ctx, file, out);
}

#[allow(clippy::too_many_arguments)]
fn walk_css_block(
    ctx: &Ctx,
    file: &InputFile,
    block: &CssBlock,
    in_root: bool,
    in_keyframes: bool,
    is_token_file: bool,
    out: &mut Vec<Finding>,
    card_rules: &mut Vec<(String, usize, u64, bool)>,
) {
    let prelude = block.prelude.trim();
    let is_root = in_root || prelude.contains(":root");
    let is_keyframes = in_keyframes || prelude.to_ascii_lowercase().starts_with("@keyframes");
    let is_frame = in_keyframes && !prelude.starts_with('@');

    // DD-02: a :focus rule that removes the outline and offers no
    // visible replacement in the same block.
    if prelude.contains(":focus") {
        let removes = block.decls.iter().any(|d| {
            (d.prop == "outline" && (d.value == "none" || d.value == "0"))
                || (d.prop == "outline-style" && d.value == "none")
                || (d.prop == "outline-width" && (d.value == "0" || d.value == "0px"))
        });
        let replaces = block.decls.iter().any(|d| {
            matches!(
                d.prop.as_str(),
                "box-shadow"
                    | "border"
                    | "border-color"
                    | "border-width"
                    | "border-style"
                    | "background"
                    | "background-color"
                    | "text-decoration"
                    | "outline-color"
            )
        });
        if removes && !replaces {
            push(
                ctx,
                out,
                &file.display,
                block.line,
                "DD-02",
                "focus indicator removed with no visible replacement in the same rule".to_string(),
            );
        }
    }

    // DD-09 (CSS arm): a @keyframes whose first frame starts from
    // scale(0) or opacity 0 — entrance from invisible.
    if prelude.to_ascii_lowercase().starts_with("@keyframes")
        && let Some(first) = block.children.first()
    {
        for d in &first.decls {
            let v = d.value.replace(' ', "");
            if (d.prop == "transform" && v.contains("scale(0"))
                || (d.prop == "opacity" && (v == "0" || v == "0.0"))
            {
                push(
                    ctx,
                    out,
                    &file.display,
                    d.line,
                    "DD-09",
                    format!(
                        "{} starts from {} — entrance from invisible/scale 0",
                        prelude, d.value
                    ),
                );
                break;
            }
        }
    }

    // DD-11 evidence: class rules with a stable declaration hash.
    if !prelude.starts_with('@')
        && !is_frame
        && let Some(sel) = class_selector(prelude)
    {
        let mut pairs: Vec<String> = block
            .decls
            .iter()
            .map(|d| format!("{}:{}", d.prop, normalise_value_text(&d.value)))
            .collect();
        pairs.sort();
        let cardish = block
            .decls
            .iter()
            .any(|d| d.prop == "border-radius" || d.prop == "padding");
        if !pairs.is_empty() {
            card_rules.push((sel, block.line, fnv1a(&pairs.join(";")), cardish));
        }
    }

    for d in &block.decls {
        // DD-01: transition: all / transition-property: all.
        if (d.prop == "transition" || d.prop == "transition-property")
            && d.value
                .split(|c: char| c.is_whitespace() || c == ',')
                .any(|t| t == "all")
        {
            push(
                ctx,
                out,
                &file.display,
                d.line,
                "DD-01",
                format!(
                    "{}: {} animates everything — name the movers the lock allows",
                    d.prop, d.value
                ),
            );
        }
        // DD-05: colour literals. A custom-property definition in a
        // token context (:root block or a --tokens file) IS the
        // token system — exempt. A custom property defined anywhere
        // else is a local variable: its literal is still raw.
        let is_var_def = d.prop.starts_with("--");
        let token_ctx = is_token_file || is_root;
        if !(is_var_def && token_ctx) {
            for (raw, norm) in colour_literals(&d.value) {
                let hex_norm = if raw.starts_with('#') {
                    normalise_hex(raw.trim_start_matches('#'))
                } else {
                    norm.clone()
                };
                check_colour_literal(ctx, out, &file.display, d.line, &raw, &hex_norm, false);
            }
        }
        if SPACING_PROPS.contains(&d.prop.as_str()) {
            check_spacing(ctx, out, &file.display, d.line, &d.prop, &d.value);
        }
        if RADIUS_PROPS.contains(&d.prop.as_str()) {
            check_radius(ctx, out, &file.display, d.line, &d.prop, &d.value);
        }
        if d.prop == "font-size" {
            check_font_size(ctx, out, &file.display, d.line, &d.value);
        }
    }

    for child in &block.children {
        walk_css_block(
            ctx,
            file,
            child,
            is_root,
            is_keyframes,
            is_token_file,
            out,
            card_rules,
        );
    }
}

/// The first class selector in a prelude (`.name`), if any.
fn class_selector(prelude: &str) -> Option<String> {
    let start = prelude.find('.')?;
    let name: String = prelude[start + 1..]
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect();
    if name.is_empty() {
        None
    } else {
        Some(format!(".{name}"))
    }
}

fn fnv1a(s: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

// ---------------------------------------------------------------------------
// Slint
// ---------------------------------------------------------------------------

fn scan_slint(ctx: &Ctx, file: &InputFile, out: &mut Vec<Finding>) {
    let stripped = crate::tokens::strip_line_comments(&file.text);
    let is_token_file = ctx.token_files.contains(&file.display);
    let global_lines = slint_global_lines(&stripped);
    // Theme property names known to the token set (Slint globals).
    let theme_names: BTreeSet<String> = ctx
        .tokens
        .defs
        .iter()
        .filter(|d| d.is_token && !d.key.starts_with("--") && !d.key.is_empty())
        .map(|d| d.key.clone())
        .collect();

    let mut has_animate_opacity = false;
    let mut first_opacity_zero: Option<usize> = None;

    for (idx, line) in stripped.lines().enumerate() {
        let line_no = idx + 1;
        let trimmed = line.trim();
        // DD-01 (Slint arm): animate * — animate-everything.
        if trimmed.contains("animate") && trimmed.contains('*') {
            push(
                ctx,
                out,
                &file.display,
                line_no,
                "DD-01",
                "animate * animates everything — name the movers the lock allows".to_string(),
            );
        }
        if trimmed.contains("animate") && trimmed.contains("opacity") {
            has_animate_opacity = true;
        }
        if first_opacity_zero.is_none()
            && let Some(rest) = trimmed.strip_prefix("opacity:")
        {
            let v = rest.trim().trim_end_matches(';').trim();
            if v == "0" || v == "0.0" {
                first_opacity_zero = Some(line_no);
            }
        }
        // DD-05 (Slint arm): hex literals outside the theme global.
        let exempt = is_token_file || global_lines.contains(&line_no);
        for hex in find_hexes(line) {
            check_colour_literal(ctx, out, &file.display, line_no, &hex, &hex, exempt);
        }
        // Scale checks on the single-line property idiom.
        for (prop, id_kind) in [
            ("spacing:", 6),
            ("padding:", 6),
            ("border-radius:", 7),
            ("font-size:", 12),
        ] {
            if let Some(pos) = trimmed.find(prop) {
                let value = trimmed[pos + prop.len()..].trim().trim_end_matches(';');
                match id_kind {
                    6 => check_spacing(
                        ctx,
                        out,
                        &file.display,
                        line_no,
                        prop.trim_end_matches(':'),
                        value,
                    ),
                    7 => check_radius(
                        ctx,
                        out,
                        &file.display,
                        line_no,
                        prop.trim_end_matches(':'),
                        value,
                    ),
                    _ => check_font_size(ctx, out, &file.display, line_no, value),
                }
            }
        }
        // DD-13 (Slint arm): Theme.<name> with no global defining it.
        if !theme_names.is_empty() {
            let mut rest = line;
            while let Some(pos) = rest.find("Theme.") {
                let after = &rest[pos + 6..];
                let name: String = after
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
                    .collect();
                if !name.is_empty() && !theme_names.contains(&name) {
                    push(
                        ctx,
                        out,
                        &file.display,
                        line_no,
                        "DD-13",
                        format!("Theme.{name} references a theme property no global defines"),
                    );
                }
                rest = after;
            }
        }
    }
    // DD-09 (Slint arm): starts invisible and animates opacity in.
    if has_animate_opacity && let Some(line_no) = first_opacity_zero {
        push(
            ctx,
            out,
            &file.display,
            line_no,
            "DD-09",
            "component starts at opacity 0 and animates in — entrance from invisible".to_string(),
        );
    }
    scan_placeholder(ctx, file, out);
}

/// Line numbers that fall inside a Slint `global X { ... }` block.
fn slint_global_lines(text: &str) -> BTreeSet<usize> {
    let mut set = BTreeSet::new();
    let mut in_global = false;
    let mut depth = 0i32;
    let mut global_depth = 0i32;
    for (idx, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with("global ") && line.contains('{') {
            in_global = true;
            global_depth = depth + 1;
        }
        if in_global {
            set.insert(idx + 1);
        }
        for c in line.chars() {
            match c {
                '{' => depth += 1,
                '}' => depth -= 1,
                _ => {}
            }
        }
        if in_global && depth < global_depth {
            in_global = false;
        }
    }
    set
}

// ---------------------------------------------------------------------------
// Text-level signatures (DD-03, DD-10)
// ---------------------------------------------------------------------------

fn scan_zoom(ctx: &Ctx, file: &InputFile, out: &mut Vec<Finding>) {
    for (idx, line) in file.text.lines().enumerate() {
        let l = line.to_ascii_lowercase();
        let squashed: String = l.chars().filter(|c| !c.is_whitespace()).collect();
        if squashed.contains("user-scalable=no")
            || squashed.contains("user-scalable=0")
            || squashed.contains("maximum-scale=1")
            || squashed.contains("maximum-scale=1.0")
        {
            push(
                ctx,
                out,
                &file.display,
                idx + 1,
                "DD-03",
                "zoom disabled (user-scalable=no / maximum-scale=1) — below the accessibility floor".to_string(),
            );
        }
    }
}

fn scan_placeholder(ctx: &Ctx, file: &InputFile, out: &mut Vec<Finding>) {
    for (idx, line) in file.text.lines().enumerate() {
        let l = line.to_ascii_lowercase();
        if l.contains("lorem ipsum") || l.contains("dolor sit amet") {
            push(
                ctx,
                out,
                &file.display,
                idx + 1,
                "DD-10",
                "placeholder copy (lorem ipsum) in a deliverable surface".to_string(),
            );
        }
    }
}

// ---------------------------------------------------------------------------
// Global checks: DD-04 contrast, portal class
// ---------------------------------------------------------------------------

pub fn check_contrast(ctx: &Ctx, out: &mut Vec<Finding>) {
    let defs = ctx.tokens.colour_defs();
    let mut seen: BTreeSet<(String, usize, String)> = BTreeSet::new();
    for fg in &defs {
        let (threshold, role_name) = match classify_role(&fg.label) {
            Role::Text => (4.5, "text"),
            Role::Focus => (3.0, "focus indicator"),
            _ => continue,
        };
        for bg in &defs {
            if classify_role(&bg.label) != Role::Background {
                continue;
            }
            if fg.path == bg.path && fg.line == bg.line {
                continue;
            }
            let fg_hex = fg.hex.as_ref().unwrap();
            let bg_hex = bg.hex.as_ref().unwrap();
            if fg_hex == bg_hex {
                continue;
            }
            let key = (fg.path.clone(), fg.line, bg_hex.clone());
            if !seen.insert(key) {
                continue;
            }
            if let Some(ratio) = contrast_ratio(fg_hex, bg_hex)
                && ratio < threshold
            {
                push(
                    ctx,
                    out,
                    &fg.path,
                    fg.line,
                    "DD-04",
                    format!(
                        "{role_name} colour {fg_hex} on background {bg_hex} has contrast {ratio:.2}:1, below the WCAG AA floor {threshold:.1}:1"
                    ),
                );
            }
        }
    }
}

const X11_MARKERS: &[&str] = &[
    "XOpenDisplay",
    "x11rb",
    "libX11",
    "gdk_x11",
    "XInternAtom",
    "xcb_connect",
    "XCreateWindow",
];

const COMPOSITOR_MARKERS: &[&str] = &["hyprctl", "swaymsg", "zwlr_", "org_kde_kwin"];

fn service_markers(service: &str) -> &'static [&'static str] {
    match service {
        "file chooser" => &[
            "xdg-desktop-portal",
            "org.freedesktop.portal",
            "ashpd",
            "FileChooser",
            "showOpenFilePicker",
            "ACTION_OPEN_DOCUMENT",
            "UIDocumentPicker",
        ],
        "share" | "sharing" => &[
            "xdg-desktop-portal",
            "org.freedesktop.portal",
            "ashpd",
            "ACTION_SEND",
            "UIActivityViewController",
            "ShareSheet",
        ],
        "notification" => &[
            "xdg-desktop-portal",
            "org.freedesktop.portal",
            "ashpd",
            "NotificationManager",
            "UNUserNotificationCenter",
            "notify_rust",
        ],
        _ => &["xdg-desktop-portal", "org.freedesktop.portal", "ashpd"],
    }
}

pub fn check_portal(ctx: &Ctx, files: &[InputFile], out: &mut Vec<Finding>) {
    let Some(platform) = &ctx.lock.platform else {
        return; // absence is named in the coverage notes
    };
    if !platform.portal {
        return; // the lock declares no portal-mediated services
    }
    let host_files: Vec<&InputFile> = files
        .iter()
        .filter(|f| kind_of(&f.display) == Kind::Host)
        .collect();
    // P-01: an X11-only or compositor-specific call used as the
    // service path where the lock declares portal services.
    for f in &host_files {
        for (idx, line) in f.text.lines().enumerate() {
            for marker in X11_MARKERS.iter().chain(COMPOSITOR_MARKERS.iter()) {
                if line.contains(marker) {
                    push(
                        ctx,
                        out,
                        &f.display,
                        idx + 1,
                        "P-01",
                        format!(
                            "'{marker}' is an X11-only/compositor-specific call used as a service path; the lock declares portal-mediated services"
                        ),
                    );
                    break;
                }
            }
        }
    }
    // P-02: a declared portal service with no adapter call anywhere.
    let all_host_text: String = host_files
        .iter()
        .map(|f| f.text.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    for (service, lock_line) in &platform.services {
        let markers = service_markers(service);
        if !markers.iter().any(|m| all_host_text.contains(m)) {
            push(
                ctx,
                out,
                &ctx.lock.path,
                *lock_line,
                "P-02",
                format!(
                    "lock declares a '{service}' portal service but no adapter call appears in the checked files"
                ),
            );
        }
    }
}

// ---------------------------------------------------------------------------
// DD-08: component re-implemented inline
// ---------------------------------------------------------------------------

#[derive(Debug)]
pub struct Catalogue {
    pub path: String,
    /// Slint components: name → sorted descendant-element multiset.
    pub slint_components: Vec<(String, Vec<String>)>,
    /// CSS classes: selector → sorted property-name set.
    pub css_classes: Vec<(String, Vec<String>)>,
    pub structural: bool,
}

impl Catalogue {
    pub fn parse(path: &str, text: &str) -> Result<Catalogue, InputError> {
        let lower = path.to_ascii_lowercase();
        let mut cat = Catalogue {
            path: path.to_string(),
            slint_components: Vec::new(),
            css_classes: Vec::new(),
            structural: false,
        };
        if lower.ends_with(".slint") {
            let stripped = crate::tokens::strip_line_comments(text);
            let roots = parse_slint_elements(&stripped);
            for node in &roots {
                collect_component_defs(node, &mut cat.slint_components);
            }
            cat.structural = !cat.slint_components.is_empty();
        } else if lower.ends_with(".css") {
            let stripped = crate::tokens::strip_css_comments(text);
            let blocks = parse_css(&stripped);
            collect_css_classes(&blocks, &mut cat.css_classes);
            cat.structural = !cat.css_classes.is_empty();
        }
        Ok(cat)
    }
}

fn collect_css_classes(blocks: &[CssBlock], out: &mut Vec<(String, Vec<String>)>) {
    for b in blocks {
        if !b.prelude.trim().starts_with('@')
            && let Some(sel) = class_selector(b.prelude.trim())
        {
            let mut props: Vec<String> = b.decls.iter().map(|d| d.prop.clone()).collect();
            props.sort();
            props.dedup();
            if !props.is_empty() {
                out.push((sel, props));
            }
        }
        collect_css_classes(&b.children, out);
    }
}

#[derive(Debug)]
struct Elem {
    name: String,
    line: usize,
    is_def: bool,
    children: Vec<Elem>,
}

fn collect_component_defs(node: &Elem, out: &mut Vec<(String, Vec<String>)>) {
    if node.is_def {
        out.push((node.name.clone(), shape_of(node)));
    }
    for child in &node.children {
        collect_component_defs(child, out);
    }
}

/// Sorted multiset of descendant element names (the node's shape).
fn shape_of(node: &Elem) -> Vec<String> {
    let mut names = Vec::new();
    for child in &node.children {
        names.push(child.name.clone());
        names.extend(shape_of(child));
    }
    names.sort();
    names
}

fn subtree_size(node: &Elem) -> usize {
    1 + node.children.iter().map(subtree_size).sum::<usize>()
}

/// Parse Slint elements into a forest. An element opens at
/// `Ident {` where Ident starts uppercase (Slint's element and
/// component names) — other braces are anonymous blocks. Strings
/// are skipped. Heuristic by design: this is a static shape scan,
/// not a Slint compiler.
fn parse_slint_elements(text: &str) -> Vec<Elem> {
    enum Frame {
        Elem(Elem),
        Anon,
    }
    let bytes = text.as_bytes();
    let mut roots: Vec<Elem> = Vec::new();
    let mut stack: Vec<Frame> = Vec::new();
    let mut i = 0usize;
    let mut line = 1usize;
    let mut pending_component = false;

    let attach = |node: Elem, stack: &mut Vec<Frame>, roots: &mut Vec<Elem>| {
        for frame in stack.iter_mut().rev() {
            if let Frame::Elem(parent) = frame {
                parent.children.push(node);
                return;
            }
        }
        roots.push(node);
    };

    while i < bytes.len() {
        let c = bytes[i];
        if c == b'\n' {
            line += 1;
            i += 1;
            continue;
        }
        if c == b'"' {
            // Skip a string literal.
            i += 1;
            while i < bytes.len() {
                if bytes[i] == b'\\' {
                    i += 2;
                } else if bytes[i] == b'"' {
                    i += 1;
                    break;
                } else {
                    if bytes[i] == b'\n' {
                        line += 1;
                    }
                    i += 1;
                }
            }
            continue;
        }
        if c == b'{' {
            stack.push(Frame::Anon);
            i += 1;
            continue;
        }
        if c == b'}' {
            if let Some(frame) = stack.pop()
                && let Frame::Elem(node) = frame
            {
                attach(node, &mut stack, &mut roots);
            }
            i += 1;
            continue;
        }
        if c.is_ascii_alphabetic() || c == b'_' {
            let start = i;
            let start_line = line;
            while i < bytes.len()
                && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_' || bytes[i] == b'-')
            {
                i += 1;
            }
            let ident = &text[start..i];
            if ident == "component" || ident == "export" {
                if ident == "component" {
                    pending_component = true;
                }
                continue;
            }
            // Look ahead past whitespace for '{'.
            let mut j = i;
            while j < bytes.len() && (bytes[j] == b' ' || bytes[j] == b'\t') {
                j += 1;
            }
            let first = ident.chars().next().unwrap_or(' ');
            if j < bytes.len() && bytes[j] == b'{' && first.is_ascii_uppercase() {
                stack.push(Frame::Elem(Elem {
                    name: ident.to_string(),
                    line: start_line,
                    is_def: pending_component,
                    children: Vec::new(),
                }));
                pending_component = false;
                i = j + 1;
                continue;
            }
            if pending_component && ident != "component" {
                // `component Name :=` style or a stray word; the def
                // flag only binds to the immediately following name.
                // Keep it until a non-name token; names are idents,
                // so reset on any ident that is not followed by '{'.
                // (Handled above when followed by '{'.)
                pending_component = false;
            }
            continue;
        }
        i += 1;
    }
    roots
}

pub fn check_reimplemented(
    ctx: &Ctx,
    catalogue: &Catalogue,
    files: &[InputFile],
    out: &mut Vec<Finding>,
) {
    for file in files {
        if file.display == catalogue.path {
            continue; // the catalogue's own definitions are the system
        }
        match kind_of(&file.display) {
            Kind::Slint => {
                if catalogue.slint_components.is_empty() {
                    continue;
                }
                let stripped = crate::tokens::strip_line_comments(&file.text);
                let roots = parse_slint_elements(&stripped);
                for node in &roots {
                    check_elem_tree(ctx, catalogue, node, file, out);
                }
            }
            Kind::Css => {
                if catalogue.css_classes.is_empty() {
                    continue;
                }
                let stripped = crate::tokens::strip_css_comments(&file.text);
                let blocks = parse_css(&stripped);
                let mut mine: Vec<(String, Vec<String>, usize)> = Vec::new();
                collect_css_classes_with_lines(&blocks, &mut mine);
                for (sel, props, line) in &mine {
                    if props.len() < 4 {
                        continue;
                    }
                    for (csel, cprops) in &catalogue.css_classes {
                        if sel != csel && props == cprops {
                            push(
                                ctx,
                                out,
                                &file.display,
                                *line,
                                "DD-08",
                                format!(
                                    "class {sel} re-declares the exact property set of catalogue component {csel} — reuse the component"
                                ),
                            );
                        }
                    }
                }
            }
            _ => {}
        }
    }
}

fn collect_css_classes_with_lines(
    blocks: &[CssBlock],
    out: &mut Vec<(String, Vec<String>, usize)>,
) {
    for b in blocks {
        if !b.prelude.trim().starts_with('@')
            && let Some(sel) = class_selector(b.prelude.trim())
        {
            let mut props: Vec<String> = b.decls.iter().map(|d| d.prop.clone()).collect();
            props.sort();
            props.dedup();
            if !props.is_empty() {
                out.push((sel, props, b.line));
            }
        }
        collect_css_classes_with_lines(&b.children, out);
    }
}

fn check_elem_tree(
    ctx: &Ctx,
    catalogue: &Catalogue,
    node: &Elem,
    file: &InputFile,
    out: &mut Vec<Finding>,
) {
    if subtree_size(node) >= 3 {
        let shape = shape_of(node);
        for (name, cshape) in &catalogue.slint_components {
            if shape == *cshape && (node.is_def || node.name != *name) {
                push(
                    ctx,
                    out,
                    &file.display,
                    node.line,
                    "DD-08",
                    format!(
                        "element tree re-implements catalogue component {name} inline (same element shape) — instantiate {name}"
                    ),
                );
                break;
            }
        }
    }
    for child in &node.children {
        check_elem_tree(ctx, catalogue, child, file, out);
    }
}

// ---------------------------------------------------------------------------
// Kept as theirs
// ---------------------------------------------------------------------------

/// Declared material (from the lock's own lines) that is actually
/// present in the checked files. These are the surface's own
/// choices — listed, never findings.
pub fn kept_as_theirs(lock: &Lock, files: &[InputFile]) -> Vec<(String, String, usize)> {
    let mut out: Vec<(String, String, usize)> = Vec::new();
    let mut seen_lines: BTreeSet<usize> = BTreeSet::new();
    for (line, text) in &lock.kept_candidates {
        if !seen_lines.insert(*line) {
            continue;
        }
        let lower = text.to_ascii_lowercase();
        let present = if lower.contains("gradient") {
            files.iter().any(|f| f.text.contains("gradient("))
        } else if lower.contains("blur") {
            files.iter().any(|f| f.text.contains("blur("))
        } else if lower.contains("pill") {
            files
                .iter()
                .any(|f| f.text.contains("999px") || f.text.contains("border-radius: 50%"))
        } else if lower.contains("shadow") {
            files
                .iter()
                .any(|f| f.text.contains("box-shadow") || f.text.contains("drop-shadow"))
        } else {
            false // "separation" has no static marker; not claimed
        };
        if present {
            out.push((
                format!("declared in the lock, kept as theirs: {text}"),
                lock.path.clone(),
                *line,
            ));
        }
    }
    out
}
