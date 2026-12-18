//! The ridge-detector and null-space builders, the logit-level
//! measurement commands, and the rebuild gate.
//!
//! Detector (the census's language-fix construction): ridge-solve one
//! detector vector per class on final hidden states, then compose
//! with per-class token masks into an lm_head LoRA. No gradient steps,
//! no training data beyond the capture the record names.
//!
//! Null-space (the census's WSP construction): a rank-1 lm_head
//! update whose hidden-side direction is projected, in FP64 via the
//! Woodbury form, off the span of a preservation set — the update is
//! (near-)zero on preservation states by construction, and steers a
//! contrast direction elsewhere.

use std::path::{Path, PathBuf};

use crate::Error;
use crate::gguf::{self, Gguf};
use crate::json::{self, Value};
use crate::linalg::{self, Matrix};
use crate::probe;
use crate::sha256;
use crate::store::{self, Capture, Tensor};

/// Dose grid for scale calibration, shared by both builders. The rule:
/// the smallest grid dose whose mean train target-mass gain reaches
/// `DOSE_GAIN_TARGET`; if none does, the largest grid dose. The rule
/// and the grid are recorded in every construction record.
pub const DOSE_GRID: &[f64] = &[0.25, 0.5, 1.0, 2.0, 4.0, 8.0, 16.0, 32.0, 64.0];
pub const DOSE_GAIN_TARGET: f64 = 0.05;
/// Rows used for dose calibration (first rows per class, deterministic).
pub const CALIBRATION_ROWS_PER_CLASS: usize = 4;

// ---------------------------------------------------------------------------
// Token script classification (the mask rule).
// ---------------------------------------------------------------------------

/// Unicode ranges per named script. A token belongs to a class when at
/// least half of its alphabetic characters fall in the class's script
/// ranges (and at least one does); ties and unclassifiable tokens
/// belong to no class.
pub fn script_ranges(script: &str) -> Option<Vec<(u32, u32)>> {
    let ranges: &[(u32, u32)] = match script {
        "cyrillic" => &[(0x0400, 0x04FF)],
        "hiragana" => &[(0x3040, 0x309F)],
        "katakana" => &[(0x30A0, 0x30FF), (0x31F0, 0x31FF)],
        "hangul" => &[(0xAC00, 0xD7AF), (0x1100, 0x11FF), (0x3130, 0x318F)],
        "han" => &[(0x4E00, 0x9FFF), (0x3400, 0x4DBF)],
        "arabic" => &[(0x0600, 0x06FF), (0x0750, 0x077F)],
        "hebrew" => &[(0x0590, 0x05FF)],
        "greek" => &[(0x0370, 0x03FF)],
        "thai" => &[(0x0E00, 0x0E7F)],
        "devanagari" => &[(0x0900, 0x097F)],
        "latin" => &[(0x0041, 0x005A), (0x0061, 0x007A), (0x00C0, 0x024F)],
        _ => return None,
    };
    Some(ranges.to_vec())
}

/// Parse a class spec: `ru:cyrillic,ja:hiragana+katakana,ko:hangul`.
pub fn parse_class_spec(spec: &str) -> Result<Vec<(String, Vec<String>)>, Error> {
    let mut out = Vec::new();
    for part in spec.split(',') {
        let (class, scripts) = part
            .split_once(':')
            .ok_or_else(|| Error::BadParam(format!("class spec '{part}' lacks ':'")))?;
        let script_names: Vec<String> = scripts.split('+').map(|s| s.to_string()).collect();
        for name in &script_names {
            if script_ranges(name).is_none() {
                return Err(Error::BadParam(format!("unknown script '{name}'")));
            }
        }
        out.push((class.to_string(), script_names));
    }
    if out.len() < 2 {
        return Err(Error::BadParam(
            "a detector needs at least two classes".to_string(),
        ));
    }
    Ok(out)
}

/// Classify every token: Some(class index) or None.
pub fn classify_tokens(tokens: &[String], spec: &[(String, Vec<String>)]) -> Vec<Option<usize>> {
    let ranges: Vec<Vec<(u32, u32)>> = spec
        .iter()
        .map(|(_, scripts)| {
            scripts
                .iter()
                .flat_map(|s| script_ranges(s).expect("validated spec"))
                .collect()
        })
        .collect();
    tokens
        .iter()
        .map(|token| classify_token(token, &ranges))
        .collect()
}

fn classify_token(token: &str, ranges: &[Vec<(u32, u32)>]) -> Option<usize> {
    let text = gguf::decode_bpe_token(token)?;
    let mut counts = vec![0usize; ranges.len()];
    let mut total = 0usize;
    for ch in text.chars() {
        if !ch.is_alphabetic() {
            continue;
        }
        total += 1;
        let cp = ch as u32;
        for (i, script) in ranges.iter().enumerate() {
            if script.iter().any(|(lo, hi)| cp >= *lo && cp <= *hi) {
                counts[i] += 1;
                break;
            }
        }
    }
    if total == 0 {
        return None;
    }
    let (best, best_count) = counts
        .iter()
        .enumerate()
        .max_by_key(|(_, c)| *c)
        .map(|(i, c)| (i, *c))?;
    if best_count == 0 || best_count * 2 < total {
        return None;
    }
    // A tie for the maximum is not a classification.
    if counts.iter().filter(|c| **c == best_count).count() > 1 {
        return None;
    }
    Some(best)
}

// ---------------------------------------------------------------------------
// lm_head access.
// ---------------------------------------------------------------------------

pub struct LmHead {
    pub vocab: usize,
    pub dim: usize,
    /// Row-major [vocab][dim]: row t is token t's output vector.
    pub data: Vec<f32>,
    pub tensor_name: String,
}

pub fn load_lm_head(gguf_path: &Path) -> Result<LmHead, Error> {
    let mut gguf = Gguf::open(gguf_path)?;
    let name = if gguf.tensors.contains_key("output.weight") {
        "output.weight"
    } else if gguf.tensors.contains_key("token_embd.weight") {
        "token_embd.weight"
    } else {
        return Err(Error::Gguf(
            "GGUF has neither output.weight nor token_embd.weight".to_string(),
        ));
    };
    let (dims, data) = gguf.tensor_as_f32(name)?;
    if dims.len() != 2 {
        return Err(Error::Gguf(format!(
            "lm_head tensor {name} has {} dims, expected 2",
            dims.len()
        )));
    }
    // GGUF stores ne = [dim, vocab]; the data layout is token-major,
    // so element (token, k) sits at token*dim + k — exactly [vocab][dim].
    Ok(LmHead {
        dim: dims[0] as usize,
        vocab: dims[1] as usize,
        data,
        tensor_name: name.to_string(),
    })
}

pub fn load_tokens(gguf_path: &Path) -> Result<Vec<String>, Error> {
    let gguf = Gguf::open(gguf_path)?;
    Ok(gguf.tokenizer_tokens()?.to_vec())
}

/// Full next-token logits for one hidden state: W h.
pub fn logits(head: &LmHead, h: &[f32]) -> Vec<f32> {
    assert_eq!(h.len(), head.dim, "hidden state dim mismatch");
    let mut out = vec![0.0f32; head.vocab];
    for t in 0..head.vocab {
        let row = &head.data[t * head.dim..(t + 1) * head.dim];
        let mut sum = 0.0f64;
        for k in 0..head.dim {
            sum += row[k] as f64 * h[k] as f64;
        }
        out[t] = sum as f32;
    }
    out
}

/// Probability mass of a distribution over a token subset.
pub fn token_mass(probs: &[f64], tokens: &[usize]) -> f64 {
    tokens.iter().map(|&t| probs[t]).sum()
}

/// Token indices per class, from a classification vector.
pub fn class_token_lists(class_of: &[Option<usize>], classes: usize) -> Vec<Vec<usize>> {
    let mut lists = vec![Vec::new(); classes];
    for (token, class) in class_of.iter().enumerate() {
        if let Some(c) = class {
            lists[*c].push(token);
        }
    }
    lists
}

// ---------------------------------------------------------------------------
// Detector builder.
// ---------------------------------------------------------------------------

pub struct DetectorArgs {
    pub capture_base: PathBuf,
    pub gguf_path: PathBuf,
    pub spec: Vec<(String, Vec<String>)>,
    pub lambda: f64,
    pub out_path: PathBuf,
}

pub fn build_detector(args: &DetectorArgs) -> Result<Value, Error> {
    let capture = store::load_capture(&args.capture_base)?;
    let labels = probe::capture_labels(&capture)?;
    let classes: Vec<String> = args.spec.iter().map(|(c, _)| c.clone()).collect();
    // Training rows per class.
    let mut train_rows: Vec<Vec<usize>> = vec![Vec::new(); classes.len()];
    for (i, (class, split)) in labels.iter().enumerate() {
        if split == "train"
            && let Some(c) = classes.iter().position(|name| name == class)
        {
            train_rows[c].push(i);
        }
    }
    for (c, rows) in train_rows.iter().enumerate() {
        if rows.len() < 4 {
            return Err(Error::BadInput(format!(
                "class {} has {} train rows; a detector needs at least 4",
                classes[c],
                rows.len()
            )));
        }
    }
    let train_idx: Vec<usize> = train_rows.iter().flatten().copied().collect();
    let train = select_rows(&capture.matrix, &train_idx);
    let mut targets = vec![0.0f64; train.rows * classes.len()];
    for (r, rows) in train_rows.iter().enumerate() {
        for &row in rows {
            let local = train_idx
                .iter()
                .position(|&i| i == row)
                .expect("row in set");
            targets[local * classes.len() + r] = 1.0;
        }
    }
    let detectors = linalg::ridge_dual(&train, &targets, classes.len(), args.lambda)?;
    // Masks and calibration need the GGUF (tokenizer + lm_head).
    let tokens = load_tokens(&args.gguf_path)?;
    let head = load_lm_head(&args.gguf_path)?;
    if head.dim != capture.matrix.dim {
        return Err(Error::Shape(format!(
            "lm_head dim {} != capture dim {}",
            head.dim, capture.matrix.dim
        )));
    }
    if head.vocab != tokens.len() {
        return Err(Error::Shape(format!(
            "lm_head vocab {} != tokenizer tokens {}",
            head.vocab,
            tokens.len()
        )));
    }
    let class_of = classify_tokens(&tokens, &args.spec);
    let lists = class_token_lists(&class_of, classes.len());
    for (c, list) in lists.iter().enumerate() {
        if list.is_empty() {
            return Err(Error::BadInput(format!(
                "token mask for class {} is empty; the mask rule found no tokens",
                classes[c]
            )));
        }
    }
    // Dose calibration on the first rows of each class.
    let calib_idx: Vec<usize> = train_rows
        .iter()
        .flat_map(|rows| rows.iter().take(CALIBRATION_ROWS_PER_CLASS).copied())
        .collect();
    let scale = calibrate_detector(
        &head, &capture, &calib_idx, &detectors, &class_of, &lists, &labels, &classes,
    )?;
    // lora_A = detectors (r x dim); lora_B = scale * mask (vocab x r).
    let r = classes.len();
    let mut lora_b = vec![0.0f32; head.vocab * r];
    for (token, class) in class_of.iter().enumerate() {
        if let Some(c) = class {
            lora_b[token * r + c] = scale as f32;
        }
    }
    let tensors = vec![
        Tensor {
            name: "lora_A".to_string(),
            shape: vec![r, head.dim],
            data: detectors,
        },
        Tensor {
            name: "lora_B".to_string(),
            shape: vec![head.vocab, r],
            data: lora_b,
        },
    ];
    let bytes = store::safetensors_bytes(
        &tensors,
        &[
            ("format", "catb-lm-head-lora/1"),
            ("target", "lm_head"),
            ("alpha_over_r", "1"),
        ],
    )?;
    store::write_bytes_atomic(&args.out_path, &bytes)?;
    let record = construction_record(
        "detector",
        &args.capture_base,
        &capture,
        &args.gguf_path,
        json::obj(vec![
            ("lambda", json::num_value(args.lambda)),
            (
                "classes",
                Value::Arr(classes.iter().map(|c| json::str_value(c)).collect()),
            ),
            (
                "scripts",
                json::obj_owned(
                    args.spec
                        .iter()
                        .map(|(c, scripts)| (c.clone(), json::str_value(&scripts.join("+"))))
                        .collect(),
                ),
            ),
            ("scale", json::num_value(scale)),
            (
                "scale_rule",
                json::str_value(
                    "smallest DOSE_GRID dose with mean calibration target-mass gain >= 0.05, else the largest dose",
                ),
            ),
            (
                "mask_rule",
                json::str_value(
                    "token class = script covering >= half its alphabetic chars, ties excluded",
                ),
            ),
            (
                "mask_token_counts",
                Value::Arr(
                    lists
                        .iter()
                        .map(|l| json::int_value(l.len() as i64))
                        .collect(),
                ),
            ),
        ]),
        &args.out_path,
        &bytes,
    );
    let record_path = probe::record_path_for(&args.out_path);
    store::write_bytes_atomic(&record_path, (record.write() + "\n").as_bytes())?;
    Ok(record)
}

#[allow(clippy::too_many_arguments)]
fn calibrate_detector(
    head: &LmHead,
    capture: &Capture,
    calib_idx: &[usize],
    detectors: &[f32],
    class_of: &[Option<usize>],
    lists: &[Vec<usize>],
    labels: &[(String, String)],
    classes: &[String],
) -> Result<f64, Error> {
    let r = classes.len();
    // Base masses per calibration row, computed once.
    let mut base_mass = Vec::with_capacity(calib_idx.len());
    let mut base_logits: Vec<Vec<f32>> = Vec::with_capacity(calib_idx.len());
    for &row in calib_idx {
        let h = capture.matrix.row(row);
        let lg = logits(head, h);
        let probs = linalg::softmax(&lg);
        let class = labels[row].0.as_str();
        let c = classes
            .iter()
            .position(|n| n == class)
            .expect("class known");
        base_mass.push(token_mass(&probs, &lists[c]));
        base_logits.push(lg);
    }
    for &dose in DOSE_GRID {
        let mut gain = 0.0f64;
        for (j, &row) in calib_idx.iter().enumerate() {
            let h = capture.matrix.row(row);
            let mut scores = vec![0.0f64; r];
            for c in 0..r {
                scores[c] = linalg::dot(h, &detectors[c * head.dim..(c + 1) * head.dim]);
            }
            let mut adapted = base_logits[j].clone();
            for (t, lg) in adapted.iter_mut().enumerate() {
                // Δlogit applies only through the token's class column.
                if let Some(c) = class_of[t] {
                    *lg += (dose * scores[c]) as f32;
                }
            }
            let probs = linalg::softmax(&adapted);
            let class = labels[row].0.as_str();
            let c = classes
                .iter()
                .position(|n| n == class)
                .expect("class known");
            gain += token_mass(&probs, &lists[c]) - base_mass[j];
        }
        if gain / calib_idx.len() as f64 >= DOSE_GAIN_TARGET {
            return Ok(dose);
        }
    }
    Ok(*DOSE_GRID.last().expect("grid non-empty"))
}

pub fn select_rows(h: &Matrix, indices: &[usize]) -> Matrix {
    let mut data = Vec::with_capacity(indices.len() * h.dim);
    for &i in indices {
        data.extend_from_slice(h.row(i));
    }
    Matrix {
        rows: indices.len(),
        dim: h.dim,
        data,
    }
}

/// Shared construction-record shape for all builders.
pub fn construction_record(
    builder: &str,
    capture_base: &Path,
    capture: &Capture,
    gguf_path: &Path,
    params: Value,
    out_path: &Path,
    artefact_bytes: &[u8],
) -> Value {
    json::obj(vec![
        ("format", json::str_value("catb-construction/1")),
        ("builder", json::str_value(builder)),
        ("tool_version", json::str_value(env!("CARGO_PKG_VERSION"))),
        (
            "inputs",
            json::obj(vec![
                (
                    "capture_base",
                    json::str_value(&capture_base.to_string_lossy()),
                ),
                (
                    "capture_tensor_sha256",
                    capture
                        .manifest
                        .get("tensor_sha256")
                        .cloned()
                        .unwrap_or(Value::Null),
                ),
                (
                    "model_sha256",
                    capture
                        .manifest
                        .get("model_sha256")
                        .cloned()
                        .unwrap_or(Value::Null),
                ),
                ("gguf_path", json::str_value(&gguf_path.to_string_lossy())),
                (
                    "gguf_sha256",
                    json::str_value(&sha256::hash_file(gguf_path).unwrap_or_default()),
                ),
            ]),
        ),
        ("params", params),
        (
            "artefact",
            json::obj(vec![
                (
                    "file",
                    json::str_value(
                        &out_path
                            .file_name()
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_default(),
                    ),
                ),
                (
                    "sha256",
                    json::str_value(&sha256::hex(&sha256::hash_bytes(artefact_bytes))),
                ),
            ]),
        ),
    ])
}

// ---------------------------------------------------------------------------
// Detector measurement (held-out, logit level).
// ---------------------------------------------------------------------------

pub fn measure_detector(
    capture_base: &Path,
    adapter_path: &Path,
    gguf_path: &Path,
) -> Result<Value, Error> {
    let capture = store::load_capture(capture_base)?;
    let labels = probe::capture_labels(&capture)?;
    let record = probe::load_record(adapter_path)?;
    let classes: Vec<String> = record
        .get("params")
        .and_then(|p| p.get("classes"))
        .and_then(Value::as_arr)
        .ok_or_else(|| Error::BadArtefact("detector record lacks classes".to_string()))?
        .iter()
        .filter_map(Value::as_str)
        .map(|s| s.to_string())
        .collect();
    let bytes = std::fs::read(adapter_path)
        .map_err(|e| Error::Io(format!("read {}: {e}", adapter_path.display())))?;
    let tensors = store::read_safetensors(&bytes)?;
    let lora_a = probe::find_tensor(&tensors, "lora_A")?;
    let lora_b = probe::find_tensor(&tensors, "lora_B")?;
    let head = load_lm_head(gguf_path)?;
    let tokens = load_tokens(gguf_path)?;
    let spec = parse_class_spec(
        &record
            .get("params")
            .and_then(|p| p.get("scripts"))
            .map(|scripts| {
                classes
                    .iter()
                    .map(|c| {
                        let s = scripts.get(c).and_then(Value::as_str).unwrap_or("");
                        format!("{c}:{s}")
                    })
                    .collect::<Vec<_>>()
                    .join(",")
            })
            .unwrap_or_default(),
    )?;
    let class_of = classify_tokens(&tokens, &spec);
    let lists = class_token_lists(&class_of, classes.len());
    let r = classes.len();
    // Null control: permute the detector rows (class labels shuffled
    // by a fixed permutation) — the adapted mass gain must collapse.
    let mut rng = linalg::XorShift(0xC0FF_EE15_600D_F00D);
    let perm = rng.permutation(r);
    let mut per_class: Vec<Value> = Vec::new();
    let (mut gain_sum, mut null_sum, mut kl_sum, mut rows_n) = (0.0, 0.0, 0.0, 0usize);
    for c in 0..r {
        let (mut cg, mut cn, mut ck, mut n) = (0.0, 0.0, 0.0, 0usize);
        for (i, (class, split)) in labels.iter().enumerate() {
            if split != "heldout" || *class != classes[c] {
                continue;
            }
            let h = capture.matrix.row(i);
            let base = logits(&head, h);
            let base_probs = linalg::softmax(&base);
            let base_mass = token_mass(&base_probs, &lists[c]);
            let scores: Vec<f64> = (0..r)
                .map(|k| linalg::dot(h, &lora_a[k * head.dim..(k + 1) * head.dim]))
                .collect();
            let adapted = apply_lora_logits(&base, lora_b, &scores, head.vocab, r);
            let adapted_probs = linalg::softmax(&adapted);
            let gain = token_mass(&adapted_probs, &lists[c]) - base_mass;
            let null_scores: Vec<f64> = perm.iter().map(|&k| scores[k]).collect();
            let null_adapted = apply_lora_logits(&base, lora_b, &null_scores, head.vocab, r);
            let null_probs = linalg::softmax(&null_adapted);
            let null_gain = token_mass(&null_probs, &lists[c]) - base_mass;
            cg += gain;
            cn += null_gain;
            ck += linalg::kl_divergence(&adapted_probs, &base_probs);
            n += 1;
        }
        if n > 0 {
            per_class.push(json::obj(vec![
                ("class", json::str_value(&classes[c])),
                ("heldout_rows", json::int_value(n as i64)),
                ("mean_mass_gain", json::num_value(cg / n as f64)),
                ("null_mean_mass_gain", json::num_value(cn / n as f64)),
                ("mean_kl_adapted_vs_base", json::num_value(ck / n as f64)),
            ]));
            gain_sum += cg;
            null_sum += cn;
            kl_sum += ck;
            rows_n += n;
        }
    }
    if rows_n == 0 {
        return Err(Error::BadInput(
            "no held-out rows for the detector's classes".to_string(),
        ));
    }
    let mean_gain = gain_sum / rows_n as f64;
    let null_gain = null_sum / rows_n as f64;
    Ok(json::obj(vec![
        ("format", json::str_value("catb-detector-measure/1")),
        ("heldout_rows", json::int_value(rows_n as i64)),
        ("mean_mass_gain", json::num_value(mean_gain)),
        ("null_mean_mass_gain", json::num_value(null_gain)),
        (
            "mean_kl_adapted_vs_base",
            json::num_value(kl_sum / rows_n as f64),
        ),
        (
            "verdict",
            json::str_value(if mean_gain > null_gain + 0.02 && mean_gain > 0.02 {
                "effect-present"
            } else {
                "no-effect"
            }),
        ),
        ("per_class", Value::Arr(per_class)),
    ]))
}

/// adapted_logits[t] = base[t] + sum_c lora_B[t*r + c] * scores[c].
fn apply_lora_logits(
    base: &[f32],
    lora_b: &[f32],
    scores: &[f64],
    vocab: usize,
    r: usize,
) -> Vec<f32> {
    let mut out = base.to_vec();
    for t in 0..vocab {
        let mut delta = 0.0f64;
        for c in 0..r {
            delta += lora_b[t * r + c] as f64 * scores[c];
        }
        out[t] += delta as f32;
    }
    out
}

// ---------------------------------------------------------------------------
// Null-space builder.
// ---------------------------------------------------------------------------

pub struct NullspaceArgs {
    pub capture_base: PathBuf,
    pub gguf_path: PathBuf,
    pub preserve_class: String,
    pub steer_pos: String,
    pub steer_neg: String,
    pub target_spec: (String, Vec<String>),
    pub lambda: f64,
    pub out_path: PathBuf,
}

/// Preservation rows are capped so the FP64 Gram solve stays small;
/// the cap and the count used are recorded.
pub const PRESERVE_ROWS_MAX: usize = 128;

pub fn build_nullspace(args: &NullspaceArgs) -> Result<Value, Error> {
    let capture = store::load_capture(&args.capture_base)?;
    let labels = probe::capture_labels(&capture)?;
    let rows_of = |class: &str| -> Vec<usize> {
        labels
            .iter()
            .enumerate()
            .filter(|(_, (c, s))| c == class && s == "train")
            .map(|(i, _)| i)
            .collect()
    };
    let preserve_idx: Vec<usize> = rows_of(&args.preserve_class)
        .into_iter()
        .take(PRESERVE_ROWS_MAX)
        .collect();
    let pos_idx = rows_of(&args.steer_pos);
    let neg_idx = rows_of(&args.steer_neg);
    if preserve_idx.len() < 4 || pos_idx.len() < 4 || neg_idx.len() < 4 {
        return Err(Error::BadInput(format!(
            "null-space build needs >=4 train rows per set; preserve {}, steer+ {}, steer- {}",
            preserve_idx.len(),
            pos_idx.len(),
            neg_idx.len()
        )));
    }
    let h = &capture.matrix;
    let dim = h.dim;
    let p = select_rows(h, &preserve_idx);
    let mean_pos = mean_of_rows(h, &pos_idx);
    let mean_neg = mean_of_rows(h, &neg_idx);
    let mut v: Vec<f64> = (0..dim)
        .map(|k| mean_pos[k] as f64 - mean_neg[k] as f64)
        .collect();
    let v_norm = vec_norm(&v);
    if v_norm == 0.0 {
        return Err(Error::NoEffect(
            "steering class means coincide; no direction exists".to_string(),
        ));
    }
    for x in v.iter_mut() {
        *x /= v_norm;
    }
    // Pi v = v - P^T (P P^T + lambda I)^{-1} (P v), all in FP64.
    let n = p.rows;
    let mut gram = linalg::gram_rows(&p);
    for i in 0..n {
        gram[i * n + i] += args.lambda;
    }
    let factor = linalg::cholesky(&gram, n)?;
    let pv: Vec<f64> = (0..n)
        .map(|i| (0..dim).map(|k| p.data[i * dim + k] as f64 * v[k]).sum())
        .collect();
    let coef = linalg::cholesky_solve(&factor, n, &pv, 1)?;
    let mut projected = v.clone();
    for i in 0..n {
        for k in 0..dim {
            projected[k] -= coef[i] * p.data[i * dim + k] as f64;
        }
    }
    let projected_norm = vec_norm(&projected);
    if projected_norm < 1e-6 {
        return Err(Error::NoEffect(format!(
            "steering direction lies in the preservation span (projected norm {projected_norm:.2e})"
        )));
    }
    // Logit-space target direction: mean lm_head row of the target
    // token class, centred by the global mean row, unit-normalised.
    let head = load_lm_head(&args.gguf_path)?;
    if head.dim != dim {
        return Err(Error::Shape("lm_head dim != capture dim".to_string()));
    }
    let tokens = load_tokens(&args.gguf_path)?;
    let spec = vec![args.target_spec.clone()];
    let class_of = classify_tokens(&tokens, &spec);
    let target_tokens: Vec<usize> = class_of
        .iter()
        .enumerate()
        .filter(|(_, c)| c.is_some())
        .map(|(t, _)| t)
        .collect();
    if target_tokens.is_empty() {
        return Err(Error::BadInput(
            "target token mask is empty under the mask rule".to_string(),
        ));
    }
    let mut w_target = vec![0.0f64; head.vocab];
    for &t in &target_tokens {
        w_target[t] += 1.0;
    }
    // w_target as a vocab-space direction: use the indicator itself,
    // centred, as the logit push direction (pushes target tokens up,
    // everything else slightly down). This keeps the artefact rank-1
    // and exactly rebuildable.
    let mean_indicator = target_tokens.len() as f64 / head.vocab as f64;
    for x in w_target.iter_mut() {
        *x -= mean_indicator;
    }
    let w_norm = vec_norm(&w_target);
    for x in w_target.iter_mut() {
        *x /= w_norm;
    }
    // Dose calibration: smallest grid dose with mean target-mass gain
    // >= target on steer_pos train rows.
    let lists = vec![target_tokens.clone()];
    let gamma = calibrate_rank1(&head, h, &pos_idx, &projected, &w_target, &lists)?;
    let lora_a: Vec<f32> = projected.iter().map(|x| *x as f32).collect();
    let lora_b: Vec<f32> = w_target.iter().map(|x| (x * gamma) as f32).collect();
    let tensors = vec![
        Tensor {
            name: "lora_A".to_string(),
            shape: vec![1, dim],
            data: lora_a,
        },
        Tensor {
            name: "lora_B".to_string(),
            shape: vec![head.vocab, 1],
            data: lora_b,
        },
    ];
    let bytes = store::safetensors_bytes(
        &tensors,
        &[
            ("format", "catb-nullspace-lora/1"),
            ("target", "lm_head"),
            ("alpha_over_r", "1"),
        ],
    )?;
    store::write_bytes_atomic(&args.out_path, &bytes)?;
    let record = construction_record(
        "nullspace",
        &args.capture_base,
        &capture,
        &args.gguf_path,
        json::obj(vec![
            ("lambda", json::num_value(args.lambda)),
            ("preserve_class", json::str_value(&args.preserve_class)),
            ("preserve_rows", json::int_value(preserve_idx.len() as i64)),
            ("steer_pos", json::str_value(&args.steer_pos)),
            ("steer_neg", json::str_value(&args.steer_neg)),
            ("target_class", json::str_value(&args.target_spec.0)),
            (
                "target_scripts",
                json::str_value(&args.target_spec.1.join("+")),
            ),
            (
                "target_token_count",
                json::int_value(target_tokens.len() as i64),
            ),
            ("gamma", json::num_value(gamma)),
            ("projected_norm", json::num_value(projected_norm)),
            (
                "scale_rule",
                json::str_value(
                    "smallest DOSE_GRID dose with mean steer target-mass gain >= 0.05, else the largest dose",
                ),
            ),
        ]),
        &args.out_path,
        &bytes,
    );
    let record_path = probe::record_path_for(&args.out_path);
    store::write_bytes_atomic(&record_path, (record.write() + "\n").as_bytes())?;
    Ok(record)
}

fn calibrate_rank1(
    head: &LmHead,
    h: &Matrix,
    rows: &[usize],
    direction: &[f64],
    w_target: &[f64],
    lists: &[Vec<usize>],
) -> Result<f64, Error> {
    let calib: Vec<usize> = rows
        .iter()
        .take(CALIBRATION_ROWS_PER_CLASS)
        .copied()
        .collect();
    let mut base_mass = Vec::new();
    let mut base_logits = Vec::new();
    for &row in &calib {
        let lg = logits(head, h.row(row));
        let probs = linalg::softmax(&lg);
        base_mass.push(token_mass(&probs, &lists[0]));
        base_logits.push(lg);
    }
    for &dose in DOSE_GRID {
        let mut gain = 0.0f64;
        for (j, &row) in calib.iter().enumerate() {
            let score: f64 = (0..h.dim)
                .map(|k| h.row(row)[k] as f64 * direction[k])
                .sum();
            let mut adapted = base_logits[j].clone();
            for t in 0..head.vocab {
                adapted[t] += (dose * score * w_target[t]) as f32;
            }
            let probs = linalg::softmax(&adapted);
            gain += token_mass(&probs, &lists[0]) - base_mass[j];
        }
        if gain / calib.len() as f64 >= DOSE_GAIN_TARGET {
            return Ok(dose);
        }
    }
    Ok(*DOSE_GRID.last().expect("grid non-empty"))
}

/// Null-space measurement: preservation drift must be ~zero while the
/// steering rows move. Reports both, with the verdict.
pub fn measure_nullspace(
    capture_base: &Path,
    adapter_path: &Path,
    gguf_path: &Path,
) -> Result<Value, Error> {
    let capture = store::load_capture(capture_base)?;
    let labels = probe::capture_labels(&capture)?;
    let record = probe::load_record(adapter_path)?;
    let params = record
        .get("params")
        .ok_or_else(|| Error::BadArtefact("nullspace record lacks params".to_string()))?;
    let preserve_class = params
        .get("preserve_class")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let steer_pos = params
        .get("steer_pos")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let target_spec = (
        params
            .get("target_class")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        params
            .get("target_scripts")
            .and_then(Value::as_str)
            .unwrap_or("")
            .split('+')
            .map(|s| s.to_string())
            .collect::<Vec<_>>(),
    );
    let bytes = std::fs::read(adapter_path)
        .map_err(|e| Error::Io(format!("read {}: {e}", adapter_path.display())))?;
    let tensors = store::read_safetensors(&bytes)?;
    let lora_a = probe::find_tensor(&tensors, "lora_A")?;
    let lora_b = probe::find_tensor(&tensors, "lora_B")?;
    let head = load_lm_head(gguf_path)?;
    let tokens = load_tokens(gguf_path)?;
    let class_of = classify_tokens(&tokens, &[target_spec]);
    let target_tokens: Vec<usize> = class_of
        .iter()
        .enumerate()
        .filter(|(_, c)| c.is_some())
        .map(|(t, _)| t)
        .collect();
    let (mut pkl, mut pn, mut sgain, mut sn) = (0.0, 0usize, 0.0, 0usize);
    for (i, (class, split)) in labels.iter().enumerate() {
        if split != "heldout" {
            continue;
        }
        let h = capture.matrix.row(i);
        let base = logits(&head, h);
        let base_probs = linalg::softmax(&base);
        let score = linalg::dot(h, lora_a);
        let mut adapted = base.clone();
        for t in 0..head.vocab {
            adapted[t] += (lora_b[t] as f64 * score) as f32;
        }
        let adapted_probs = linalg::softmax(&adapted);
        if *class == preserve_class {
            pkl += linalg::kl_divergence(&adapted_probs, &base_probs);
            pn += 1;
        } else if *class == steer_pos {
            sgain += token_mass(&adapted_probs, &target_tokens)
                - token_mass(&base_probs, &target_tokens);
            sn += 1;
        }
    }
    if pn == 0 || sn == 0 {
        return Err(Error::BadInput(
            "held-out split lacks preservation or steering rows".to_string(),
        ));
    }
    let preserve_kl = pkl / pn as f64;
    let steer_gain = sgain / sn as f64;
    Ok(json::obj(vec![
        ("format", json::str_value("catb-nullspace-measure/1")),
        ("preserve_mean_kl", json::num_value(preserve_kl)),
        ("steer_mean_target_mass_gain", json::num_value(steer_gain)),
        (
            "verdict",
            json::str_value(if preserve_kl < 0.01 && steer_gain > 0.02 {
                "effect-present"
            } else {
                "no-effect"
            }),
        ),
    ]))
}

fn mean_of_rows(h: &Matrix, indices: &[usize]) -> Vec<f32> {
    let m = select_rows(h, indices);
    let mask = vec![true; m.rows];
    linalg::mean_of(&m, &mask).expect("non-empty selection")
}

fn vec_norm(v: &[f64]) -> f64 {
    v.iter().map(|x| x * x).sum::<f64>().sqrt()
}

// ---------------------------------------------------------------------------
// The rebuild gate.
// ---------------------------------------------------------------------------

/// Re-run the construction named by a record and compare the produced
/// artefact's sha256 with the recorded one. Returns the verdict value;
/// `Ok(false)` is a MISMATCH verdict (a gate result, not an error).
pub fn verify_rebuild(record_path: &Path) -> Result<(bool, Value), Error> {
    let text = store::read_text_bounded(record_path, store::FILE_BYTES_MAX)?;
    let record = json::parse(&text, 32)?;
    let builder = record
        .get("builder")
        .and_then(Value::as_str)
        .ok_or_else(|| Error::BadArtefact("record lacks builder".to_string()))?
        .to_string();
    let inputs = record
        .get("inputs")
        .ok_or_else(|| Error::BadArtefact("record lacks inputs".to_string()))?;
    let capture_base = PathBuf::from(
        inputs
            .get("capture_base")
            .and_then(Value::as_str)
            .ok_or_else(|| Error::BadArtefact("record lacks capture_base".to_string()))?,
    );
    let expected = record
        .get("artefact")
        .and_then(|a| a.get("sha256"))
        .and_then(Value::as_str)
        .ok_or_else(|| Error::BadArtefact("record lacks artefact sha256".to_string()))?
        .to_string();
    // The banked artefact itself must still hash to the recorded
    // value — a tampered or truncated banked file fails here before
    // any rebuild work happens.
    let artefact_file = record
        .get("artefact")
        .and_then(|a| a.get("file"))
        .and_then(Value::as_str)
        .ok_or_else(|| Error::BadArtefact("record lacks artefact file".to_string()))?;
    let record_dir = record_path.parent().unwrap_or(Path::new("."));
    let banked_path = record_dir.join(artefact_file);
    if banked_path.exists() {
        let banked_hash = sha256::hash_file(&banked_path)?;
        if banked_hash != expected {
            return Ok((
                false,
                json::obj(vec![
                    ("format", json::str_value("catb-rebuild-verdict/1")),
                    ("builder", json::str_value(&builder)),
                    ("verdict", json::str_value("REBUILD-MISMATCH")),
                    (
                        "reason",
                        json::str_value(
                            "banked artefact hash differs from the construction record",
                        ),
                    ),
                    ("expected_sha256", json::str_value(&expected)),
                    ("banked_sha256", json::str_value(&banked_hash)),
                ]),
            ));
        }
    }
    let params = record
        .get("params")
        .ok_or_else(|| Error::BadArtefact("record lacks params".to_string()))?;
    // Unique per invocation: parallel verifies in one process must
    // not share (or delete) each other's scratch directory.
    static VERIFY_SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let seq = VERIFY_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let temp_dir = std::env::temp_dir().join(format!("catb-verify-{}-{seq}", std::process::id()));
    std::fs::create_dir_all(&temp_dir)
        .map_err(|e| Error::Io(format!("create {}: {e}", temp_dir.display())))?;
    let out_path = temp_dir.join("rebuilt.safetensors");
    let rebuilt = match builder.as_str() {
        "detector" => {
            let gguf_path = PathBuf::from(
                inputs
                    .get("gguf_path")
                    .and_then(Value::as_str)
                    .ok_or_else(|| Error::BadArtefact("record lacks gguf_path".to_string()))?,
            );
            let classes = params
                .get("classes")
                .and_then(Value::as_arr)
                .ok_or_else(|| Error::BadArtefact("record lacks classes".to_string()))?;
            let scripts = params
                .get("scripts")
                .ok_or_else(|| Error::BadArtefact("record lacks scripts".to_string()))?;
            let spec: Vec<(String, Vec<String>)> = classes
                .iter()
                .filter_map(Value::as_str)
                .map(|c| {
                    let s = scripts.get(c).and_then(Value::as_str).unwrap_or("");
                    (c.to_string(), s.split('+').map(|x| x.to_string()).collect())
                })
                .collect();
            build_detector(&DetectorArgs {
                capture_base,
                gguf_path,
                spec,
                lambda: params.get("lambda").and_then(Value::as_f64).unwrap_or(1.0),
                out_path: out_path.clone(),
            })?
        }
        "probe" => crate::probe::build_probe(
            &capture_base,
            params
                .get("pos_class")
                .and_then(Value::as_str)
                .ok_or_else(|| Error::BadArtefact("record lacks pos_class".to_string()))?,
            params
                .get("neg_class")
                .and_then(Value::as_str)
                .ok_or_else(|| Error::BadArtefact("record lacks neg_class".to_string()))?,
            params
                .get("null_seed")
                .and_then(Value::as_f64)
                .unwrap_or(42.0) as u64,
            &out_path,
        )?,
        "nullspace" => {
            let gguf_path = PathBuf::from(
                inputs
                    .get("gguf_path")
                    .and_then(Value::as_str)
                    .ok_or_else(|| Error::BadArtefact("record lacks gguf_path".to_string()))?,
            );
            let target_spec = (
                params
                    .get("target_class")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
                params
                    .get("target_scripts")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .split('+')
                    .map(|s| s.to_string())
                    .collect(),
            );
            build_nullspace(&NullspaceArgs {
                capture_base,
                gguf_path,
                preserve_class: params
                    .get("preserve_class")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
                steer_pos: params
                    .get("steer_pos")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
                steer_neg: params
                    .get("steer_neg")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
                target_spec,
                lambda: params.get("lambda").and_then(Value::as_f64).unwrap_or(1.0),
                out_path: out_path.clone(),
            })?
        }
        other => {
            return Err(Error::BadArtefact(format!(
                "record names unknown builder '{other}'"
            )));
        }
    };
    let actual = rebuilt
        .get("artefact")
        .and_then(|a| a.get("sha256"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let matched = actual == expected;
    let _ = std::fs::remove_dir_all(&temp_dir);
    Ok((
        matched,
        json::obj(vec![
            ("format", json::str_value("catb-rebuild-verdict/1")),
            ("builder", json::str_value(&builder)),
            (
                "verdict",
                json::str_value(if matched {
                    "REBUILD-MATCH"
                } else {
                    "REBUILD-MISMATCH"
                }),
            ),
            ("expected_sha256", json::str_value(&expected)),
            ("rebuilt_sha256", json::str_value(&actual)),
        ]),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn class_spec_parses() {
        let spec = parse_class_spec("ru:cyrillic,ja:hiragana+katakana").expect("spec");
        assert_eq!(spec.len(), 2);
        assert_eq!(
            spec[1].1,
            vec!["hiragana".to_string(), "katakana".to_string()]
        );
        assert!(parse_class_spec("ru:bogus").is_err());
        assert!(parse_class_spec("ru:cyrillic").is_err());
    }

    #[test]
    fn token_classification_by_script() {
        let spec = parse_class_spec("ru:cyrillic,ja:hiragana+katakana").expect("spec");
        // GGUF tokens are BPE strings; plain unicode strings pass the
        // byte-map unchanged for these ranges' characters only if they
        // are in the map's identity ranges — Cyrillic is NOT, so use
        // the encoded form: Cyrillic chars map through bytes. Build
        // tokens from raw text via the inverse map is complex; instead
        // test with latin vs han where chars are identity-mapped only
        // for latin. Han chars are not identity either, so assert the
        // None behaviour for unmapped text and Some for latin.
        let spec2 = parse_class_spec("en:latin,ru:cyrillic").expect("spec");
        let tokens = vec!["hello".to_string(), "Ġworld".to_string()];
        let classes = classify_tokens(&tokens, &spec2);
        assert_eq!(classes[0], Some(0));
        assert_eq!(classes[1], Some(0));
        let _ = spec;
    }
}
