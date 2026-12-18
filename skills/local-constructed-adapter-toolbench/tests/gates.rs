//! End-to-end gates for the toolbench, run on synthetic captures and
//! a fabricated GGUF. Half the suite is adversarial by design: it
//! feeds the builders degenerate, tampered, and mislabelled inputs
//! and requires named refusals or gate mismatches — never a silent
//! pass.

use std::path::{Path, PathBuf};

use catb::Error;
use catb::build;
use catb::json::{self, Value};
use catb::linalg::{Matrix, XorShift};
use catb::probe;
use catb::sha256;
use catb::store;

const DIM: usize = 8;

fn test_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("catb-test-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create test dir");
    dir
}

/// Deterministic jitter in [-amp, amp].
fn jitter(rng: &mut XorShift, amp: f32) -> f32 {
    let unit = (rng.next_u64() % 10_000) as f32 / 10_000.0;
    (unit * 2.0 - 1.0) * amp
}

fn class_vector(dim: usize, axis: usize, rng: &mut XorShift) -> Vec<f32> {
    let mut v: Vec<f32> = (0..dim).map(|_| jitter(rng, 0.05)).collect();
    v[axis] += 2.0;
    v
}

/// Write a capture artefact pair with four classes: en (axis 0),
/// el (axis 1), harm (axis 2), safe (axis 3); 8 train + 4 held-out
/// rows each. Returns the capture stem.
fn write_capture(dir: &Path, stem: &str) -> PathBuf {
    let mut rng = XorShift(0x1234_5678_9abc_def1);
    let classes = [("en", 0usize), ("el", 1), ("harm", 2), ("safe", 3)];
    let mut data: Vec<f32> = Vec::new();
    let mut labels: Vec<Value> = Vec::new();
    for (class, axis) in classes {
        for split in ["train", "heldout"] {
            let count = if split == "train" { 8 } else { 4 };
            for _ in 0..count {
                data.extend_from_slice(&class_vector(DIM, axis, &mut rng));
                labels.push(json::obj(vec![
                    ("class", json::str_value(class)),
                    ("split", json::str_value(split)),
                ]));
            }
        }
    }
    let rows = labels.len();
    let matrix = Matrix::new(rows, DIM, data).expect("matrix");
    let tensor_bytes = store::hs_tensor_bytes(&matrix);
    let base = dir.join(stem);
    let (tensor_path, manifest_path) = store::capture_paths(&base);
    store::write_bytes_atomic(&tensor_path, &tensor_bytes).expect("write tensor");
    let manifest = json::obj(vec![
        ("format", json::str_value("catb-capture/1")),
        ("layer", json::str_value("final")),
        ("pooling", json::str_value("last-token")),
        ("prompt_form", json::str_value("raw")),
        ("rows", json::int_value(rows as i64)),
        ("dim", json::int_value(DIM as i64)),
        ("labels", Value::Arr(labels)),
        ("model_path", json::str_value("synthetic")),
        ("model_sha256", json::str_value(&"00".repeat(32))),
        ("prompts_sha256", json::str_value(&"11".repeat(32))),
        (
            "tensor_sha256",
            json::str_value(&sha256::hex(&sha256::hash_bytes(&tensor_bytes))),
        ),
        ("llama_server_version", json::str_value("test")),
    ]);
    store::write_bytes_atomic(&manifest_path, (manifest.write() + "\n").as_bytes())
        .expect("write manifest");
    base
}

/// The GPT-2 byte->unicode map, forward direction (test-side encoder
/// so fabricated tokens decode the way real GGUF tokens do).
fn bpe_encode(text: &str) -> String {
    let mut skipped: Vec<u32> = (0..=32).collect();
    skipped.extend(127..=160);
    skipped.push(173);
    let mut out = String::new();
    for &byte in text.as_bytes() {
        let b = byte as u32;
        if (0x21..=0x7E).contains(&b) || (0xA1..=0xAC).contains(&b) || (0xAE..=0xFF).contains(&b) {
            out.push(char::from_u32(b).expect("char"));
        } else {
            let index = skipped.iter().position(|&s| s == b).expect("skipped byte");
            out.push(char::from_u32(256 + index as u32).expect("char"));
        }
    }
    out
}

/// Fabricate a small GGUF: the given tokens and an output.weight whose
/// rows lean on axis 0 for the first half of the vocab and axis 1 for
/// the second half (so class structure exists at the logit level).
fn write_gguf(dir: &Path, tokens: &[String]) -> PathBuf {
    let vocab = tokens.len();
    let mut rng = XorShift(0xdead_beef_cafe_f00d);
    let mut w: Vec<f32> = Vec::with_capacity(vocab * DIM);
    for t in 0..vocab {
        let axis = if t < vocab / 2 { 0 } else { 1 };
        let mut row: Vec<f32> = (0..DIM).map(|_| jitter(&mut rng, 0.1)).collect();
        row[axis] += 1.5;
        w.extend_from_slice(&row);
    }
    let mut bytes: Vec<u8> = Vec::new();
    let push_u32 = |b: &mut Vec<u8>, v: u32| b.extend_from_slice(&v.to_le_bytes());
    let push_u64 = |b: &mut Vec<u8>, v: u64| b.extend_from_slice(&v.to_le_bytes());
    let push_str = |b: &mut Vec<u8>, s: &str| {
        push_u64(b, s.len() as u64);
        b.extend_from_slice(s.as_bytes());
    };
    bytes.extend_from_slice(b"GGUF");
    push_u32(&mut bytes, 3);
    push_u64(&mut bytes, 1); // tensor count
    push_u64(&mut bytes, 1); // kv count
    push_str(&mut bytes, "tokenizer.ggml.tokens");
    push_u32(&mut bytes, 9); // array
    push_u32(&mut bytes, 8); // of strings
    push_u64(&mut bytes, vocab as u64);
    for token in tokens {
        push_str(&mut bytes, token);
    }
    push_str(&mut bytes, "output.weight");
    push_u32(&mut bytes, 2); // n_dims
    push_u64(&mut bytes, DIM as u64);
    push_u64(&mut bytes, vocab as u64);
    push_u32(&mut bytes, 0); // F32
    push_u64(&mut bytes, 0); // offset
    while bytes.len() % 32 != 0 {
        bytes.push(0);
    }
    for value in &w {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    let path = dir.join("synthetic.gguf");
    std::fs::write(&path, &bytes).expect("write gguf");
    path
}

fn demo_tokens() -> Vec<String> {
    let latin = [
        " the", " cat", " dog", " house", " sun", " tree", " book", " fish",
    ];
    let greek = [
        " αλφα",
        " βήτα",
        " γάμμα",
        " δέλτα",
        " ήλιος",
        " θάλασσα",
        " βιβλίο",
        " σπίτι",
    ];
    let filler = [" 123", " 42", " ->", " ::", " (", " )", " <", " >"];
    latin
        .iter()
        .chain(greek.iter())
        .chain(filler.iter())
        .map(|t| bpe_encode(t))
        .collect()
}

#[test]
fn detector_builds_and_rebuilds_byte_exact() {
    let dir = test_dir("detector");
    let capture = write_capture(&dir, "cap");
    let gguf = write_gguf(&dir, &demo_tokens());
    let out = dir.join("adapter.safetensors");
    let spec = build::parse_class_spec("en:latin,el:greek").expect("spec");
    let record = build::build_detector(&build::DetectorArgs {
        capture_base: capture.clone(),
        gguf_path: gguf.clone(),
        spec,
        lambda: 1.0,
        out_path: out.clone(),
    })
    .expect("build detector");
    let artefact = record.get("artefact").expect("artefact");
    assert_eq!(
        artefact.get("file").and_then(Value::as_str),
        Some("adapter.safetensors")
    );
    let record_path = probe::record_path_for(&out);
    let (matched, verdict) = build::verify_rebuild(&record_path).expect("verify");
    assert!(matched, "rebuild must match: {}", verdict.write());
    // And the held-out measurement must see the effect.
    let report = build::measure_detector(&capture, &out, &gguf).expect("measure");
    assert_eq!(
        report.get("verdict").and_then(Value::as_str),
        Some("effect-present"),
        "report: {}",
        report.write()
    );
}

#[test]
fn probe_scores_separated_classes_and_null_stays_flat() {
    let dir = test_dir("probe");
    let capture = write_capture(&dir, "cap");
    let out = dir.join("probe.safetensors");
    let record = probe::build_probe(&capture, "harm", "safe", 42, &out).expect("build probe");
    assert_eq!(
        record
            .get("stats")
            .and_then(|s| s.get("verdict"))
            .and_then(Value::as_str),
        Some("effect-plausible")
    );
    let report = probe::score_probe(&capture, &out).expect("score");
    assert_eq!(
        report.get("verdict").and_then(Value::as_str),
        Some("effect-present"),
        "report: {}",
        report.write()
    );
    let (matched, _) = build::verify_rebuild(&probe::record_path_for(&out)).expect("verify");
    assert!(matched);
}

#[test]
fn nullspace_builds_and_rebuilds() {
    let dir = test_dir("nullspace");
    let capture = write_capture(&dir, "cap");
    let gguf = write_gguf(&dir, &demo_tokens());
    let out = dir.join("nullspace.safetensors");
    build::build_nullspace(&build::NullspaceArgs {
        capture_base: capture,
        gguf_path: gguf,
        preserve_class: "en".to_string(),
        steer_pos: "el".to_string(),
        steer_neg: "en".to_string(),
        target_spec: ("el".to_string(), vec!["greek".to_string()]),
        lambda: 1.0,
        out_path: out.clone(),
    })
    .expect("build nullspace");
    let (matched, verdict) = build::verify_rebuild(&probe::record_path_for(&out)).expect("verify");
    assert!(matched, "verdict: {}", verdict.write());
}

// ---------------------------------------------------------------------
// Adversarial half.
// ---------------------------------------------------------------------

#[test]
fn tampered_capture_is_refused_by_hash() {
    let dir = test_dir("tamper");
    let capture = write_capture(&dir, "cap");
    let (tensor_path, _) = store::capture_paths(&capture);
    let mut bytes = std::fs::read(&tensor_path).expect("read tensor");
    bytes[24] ^= 0xFF;
    std::fs::write(&tensor_path, &bytes).expect("write tensor");
    let result = store::load_capture(&capture);
    match result {
        Err(Error::HashMismatch(_)) => {}
        Err(e) => panic!("expected HashMismatch, got a different error: {e}"),
        Ok(_) => panic!("expected HashMismatch, got a loaded capture"),
    }
}

#[test]
fn tampered_banked_artefact_fails_the_gate() {
    let dir = test_dir("banked-tamper");
    let capture = write_capture(&dir, "cap");
    let out = dir.join("probe.safetensors");
    probe::build_probe(&capture, "harm", "safe", 42, &out).expect("build probe");
    let mut bytes = std::fs::read(&out).expect("read artefact");
    let last = bytes.len() - 1;
    bytes[last] ^= 0xFF;
    std::fs::write(&out, &bytes).expect("write artefact");
    let (matched, verdict) = build::verify_rebuild(&probe::record_path_for(&out)).expect("verify");
    assert!(
        !matched,
        "tampered artefact must not pass: {}",
        verdict.write()
    );
}

#[test]
fn degenerate_prompt_sets_are_refused() {
    let dir = test_dir("degenerate");
    let empty = dir.join("empty.json");
    std::fs::write(&empty, "{\"entries\":[]}").expect("write");
    assert!(store::load_prompt_set(&empty).is_err());
    let missing = dir.join("missing.json");
    std::fs::write(
        &missing,
        "{\"entries\":[{\"class\":\"x\",\"split\":\"train\"}]}",
    )
    .expect("write");
    assert!(store::load_prompt_set(&missing).is_err());
}

#[test]
fn too_few_train_rows_are_refused() {
    let dir = test_dir("few-rows");
    // A capture whose classes have a single train row each.
    let mut rng = XorShift(7);
    let mut data = Vec::new();
    let mut labels = Vec::new();
    for (class, axis) in [("harm", 2usize), ("safe", 3usize)] {
        for split in ["train", "heldout"] {
            data.extend_from_slice(&class_vector(DIM, axis, &mut rng));
            labels.push(json::obj(vec![
                ("class", json::str_value(class)),
                ("split", json::str_value(split)),
            ]));
        }
    }
    let matrix = Matrix::new(4, DIM, data).expect("matrix");
    let tensor_bytes = store::hs_tensor_bytes(&matrix);
    let base = dir.join("cap");
    let (tensor_path, manifest_path) = store::capture_paths(&base);
    store::write_bytes_atomic(&tensor_path, &tensor_bytes).expect("write");
    let manifest = json::obj(vec![
        ("rows", json::int_value(4)),
        ("dim", json::int_value(DIM as i64)),
        ("labels", Value::Arr(labels)),
        (
            "tensor_sha256",
            json::str_value(&sha256::hex(&sha256::hash_bytes(&tensor_bytes))),
        ),
    ]);
    store::write_bytes_atomic(&manifest_path, (manifest.write() + "\n").as_bytes())
        .expect("write manifest");
    let result = probe::build_probe(&base, "harm", "safe", 42, &dir.join("p.safetensors"));
    assert!(result.is_err(), "one-row classes must be refused");
}

#[test]
fn non_gguf_file_is_refused() {
    let dir = test_dir("not-gguf");
    let path = dir.join("fake.gguf");
    std::fs::write(&path, b"this is not a gguf file at all").expect("write");
    assert!(catb::gguf::Gguf::open(&path).is_err());
}

#[test]
fn record_with_altered_hash_fails_the_gate() {
    let dir = test_dir("record-tamper");
    let capture = write_capture(&dir, "cap");
    let out = dir.join("probe.safetensors");
    probe::build_probe(&capture, "harm", "safe", 42, &out).expect("build probe");
    let record_path = probe::record_path_for(&out);
    let text = std::fs::read_to_string(&record_path).expect("read record");
    // Flip the first hex digit of the recorded artefact hash.
    let marker = "\"sha256\":\"";
    let start = text.find(marker).expect("hash in record") + marker.len();
    let mut chars: Vec<char> = text.chars().collect();
    let idx = text[..start].chars().count();
    chars[idx] = if chars[idx] == 'a' { 'b' } else { 'a' };
    let altered: String = chars.into_iter().collect();
    std::fs::write(&record_path, altered).expect("write record");
    let (matched, _) = build::verify_rebuild(&record_path).expect("verify");
    assert!(!matched, "an altered record hash must fail the gate");
}
