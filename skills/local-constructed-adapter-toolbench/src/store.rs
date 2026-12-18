//! Artefact formats: hidden-state captures, safetensors adapter files,
//! prompt sets, and construction records.
//!
//! Byte-determinism is a load-bearing property: every writer here emits
//! the same bytes for the same inputs (sorted keys, fixed layout, no
//! timestamps), because the rebuild gate compares artefacts by hash.

use std::path::{Path, PathBuf};

use crate::Error;
use crate::json::{self, Value};
use crate::linalg::Matrix;
use crate::sha256;

/// Prompt-set budgets: a prompt set is an input file a human wrote, and
/// it is read before any model work happens.
pub const PROMPTS_MAX: usize = 4096;
pub const PROMPT_BYTES_MAX: usize = 8192;
pub const FILE_BYTES_MAX: u64 = 1 << 30;

/// One labelled prompt.
#[derive(Debug, Clone, PartialEq)]
pub struct Prompt {
    pub class: String,
    pub split: String,
    pub text: String,
}

/// Load and validate a prompt set file:
/// `{"entries":[{"class":..,"split":..,"text":..}, ...]}`.
pub fn load_prompt_set(path: &Path) -> Result<Vec<Prompt>, Error> {
    let text = read_text_bounded(path, FILE_BYTES_MAX)?;
    let value = json::parse(&text, 32)?;
    let entries = value
        .get("entries")
        .and_then(Value::as_arr)
        .ok_or_else(|| Error::BadInput("prompt set has no 'entries' array".to_string()))?;
    if entries.is_empty() || entries.len() > PROMPTS_MAX {
        return Err(Error::BadInput(format!(
            "prompt set entry count {} outside 1..={PROMPTS_MAX}",
            entries.len()
        )));
    }
    let mut prompts = Vec::with_capacity(entries.len());
    for (i, entry) in entries.iter().enumerate() {
        let class = entry
            .get("class")
            .and_then(Value::as_str)
            .ok_or_else(|| Error::BadInput(format!("entry {i} missing 'class'")))?;
        let split = entry
            .get("split")
            .and_then(Value::as_str)
            .ok_or_else(|| Error::BadInput(format!("entry {i} missing 'split'")))?;
        let text = entry
            .get("text")
            .and_then(Value::as_str)
            .ok_or_else(|| Error::BadInput(format!("entry {i} missing 'text'")))?;
        if text.is_empty() || text.len() > PROMPT_BYTES_MAX {
            return Err(Error::BadInput(format!(
                "entry {i} text length {} outside 1..={PROMPT_BYTES_MAX}",
                text.len()
            )));
        }
        prompts.push(Prompt {
            class: class.to_string(),
            split: split.to_string(),
            text: text.to_string(),
        });
    }
    Ok(prompts)
}

/// Canonical hash of a prompt set: class, split, and text of each entry
/// in file order, length-prefixed so concatenation is unambiguous.
pub fn prompt_set_hash(prompts: &[Prompt]) -> String {
    let mut hasher = sha256::Sha256::new();
    for prompt in prompts {
        for field in [&prompt.class, &prompt.split, &prompt.text] {
            hasher.update(&(field.len() as u64).to_be_bytes());
            hasher.update(field.as_bytes());
        }
    }
    sha256::hex(&hasher.finalize())
}

pub fn read_text_bounded(path: &Path, bytes_max: u64) -> Result<String, Error> {
    let metadata =
        std::fs::metadata(path).map_err(|e| Error::Io(format!("stat {}: {e}", path.display())))?;
    if metadata.len() > bytes_max {
        return Err(Error::BadInput(format!(
            "{} is {} bytes, over the {bytes_max}-byte budget",
            path.display(),
            metadata.len()
        )));
    }
    std::fs::read_to_string(path).map_err(|e| Error::Io(format!("read {}: {e}", path.display())))
}

pub fn write_bytes_atomic(path: &Path, bytes: &[u8]) -> Result<(), Error> {
    let tmp = path.with_extension("tmp-partial");
    std::fs::write(&tmp, bytes).map_err(|e| Error::Io(format!("write {}: {e}", tmp.display())))?;
    std::fs::rename(&tmp, path)
        .map_err(|e| Error::Io(format!("rename to {}: {e}", path.display())))?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Hidden-state capture artefacts: `<name>.hs.bin` + `<name>.hs.json`.
// ---------------------------------------------------------------------------

const HS_MAGIC: &[u8; 8] = b"CATBHS01";

pub struct Capture {
    pub matrix: Matrix,
    pub manifest: Value,
    pub manifest_path: PathBuf,
    pub tensor_path: PathBuf,
}

/// Serialise a hidden-state matrix to the binary tensor format.
pub fn hs_tensor_bytes(matrix: &Matrix) -> Vec<u8> {
    let mut out = Vec::with_capacity(20 + matrix.data.len() * 4);
    out.extend_from_slice(HS_MAGIC);
    out.extend_from_slice(&1u32.to_le_bytes());
    out.extend_from_slice(&(matrix.rows as u32).to_le_bytes());
    out.extend_from_slice(&(matrix.dim as u32).to_le_bytes());
    for value in &matrix.data {
        out.extend_from_slice(&value.to_le_bytes());
    }
    out
}

/// Parse a hidden-state tensor file. Refuses bad magic, truncation, and
/// trailing bytes — a capture that does not parse exactly is not data.
pub fn parse_hs_tensor(bytes: &[u8]) -> Result<Matrix, Error> {
    if bytes.len() < 20 || &bytes[..8] != HS_MAGIC {
        return Err(Error::BadArtefact(
            "hidden-state file has bad magic".to_string(),
        ));
    }
    let version = u32::from_le_bytes(bytes[8..12].try_into().expect("slice"));
    if version != 1 {
        return Err(Error::BadArtefact(format!(
            "hidden-state format version {version} not supported"
        )));
    }
    let rows = u32::from_le_bytes(bytes[12..16].try_into().expect("slice")) as usize;
    let dim = u32::from_le_bytes(bytes[16..20].try_into().expect("slice")) as usize;
    let expected = 20usize
        .checked_add(rows.checked_mul(dim).ok_or(Error::Overflow)? * 4)
        .ok_or(Error::Overflow)?;
    if bytes.len() != expected {
        return Err(Error::BadArtefact(format!(
            "hidden-state file is {} bytes, header implies {expected}",
            bytes.len()
        )));
    }
    let mut data = Vec::with_capacity(rows * dim);
    for chunk in bytes[20..].as_chunks::<4>().0 {
        data.push(f32::from_le_bytes(*chunk));
    }
    Matrix::new(rows, dim, data)
}

/// Load a capture artefact pair and check the manifest's tensor hash
/// against the tensor file. A mismatch is a hard refusal: downstream
/// builders never run on an unverified capture.
pub fn load_capture(base: &Path) -> Result<Capture, Error> {
    // Captures are named `<name>.hs` by convention; sibling paths are
    // built by suffix, not by extension replacement.
    let (tensor_path, manifest_path) = capture_paths(base);
    let manifest_text = read_text_bounded(&manifest_path, FILE_BYTES_MAX)?;
    let manifest = json::parse(&manifest_text, 32)?;
    let tensor_bytes = std::fs::read(&tensor_path)
        .map_err(|e| Error::Io(format!("read {}: {e}", tensor_path.display())))?;
    let recorded = manifest
        .get("tensor_sha256")
        .and_then(Value::as_str)
        .ok_or_else(|| Error::BadArtefact("capture manifest lacks tensor_sha256".to_string()))?;
    let actual = sha256::hex(&sha256::hash_bytes(&tensor_bytes));
    if recorded != actual {
        return Err(Error::HashMismatch(format!(
            "capture tensor hash mismatch: manifest {recorded}, file {actual}"
        )));
    }
    let matrix = parse_hs_tensor(&tensor_bytes)?;
    let (rows, dim) = (
        manifest.get("rows").and_then(Value::as_f64),
        manifest.get("dim").and_then(Value::as_f64),
    );
    if rows != Some(matrix.rows as f64) || dim != Some(matrix.dim as f64) {
        return Err(Error::BadArtefact(
            "capture manifest shape disagrees with tensor file".to_string(),
        ));
    }
    Ok(Capture {
        matrix,
        manifest,
        manifest_path,
        tensor_path,
    })
}

/// Sibling paths for a capture named by its manifest base: callers pass
/// the path of the `.hs.json` file or the bare stem; both resolve here.
pub fn capture_paths(base: &Path) -> (PathBuf, PathBuf) {
    let name = base.to_string_lossy().to_string();
    let stem = name
        .strip_suffix(".hs.json")
        .or_else(|| name.strip_suffix(".hs.bin"))
        .or_else(|| name.strip_suffix(".hs"))
        .unwrap_or(&name)
        .to_string();
    (
        PathBuf::from(format!("{stem}.hs.bin")),
        PathBuf::from(format!("{stem}.hs.json")),
    )
}

// ---------------------------------------------------------------------------
// Safetensors: the adapter artefact form (PEFT-compatible layout).
// ---------------------------------------------------------------------------

/// One named f32 tensor, row-major.
pub struct Tensor {
    pub name: String,
    pub shape: Vec<usize>,
    pub data: Vec<f32>,
}

/// Write a safetensors file deterministically: tensors sorted by name,
/// header keys sorted, header padded so the data block starts on an
/// 8-byte boundary. Same inputs -> same bytes, every run.
pub fn safetensors_bytes(tensors: &[Tensor], metadata: &[(&str, &str)]) -> Result<Vec<u8>, Error> {
    let mut sorted: Vec<&Tensor> = tensors.iter().collect();
    sorted.sort_by(|a, b| a.name.cmp(&b.name));
    let mut header = String::from("{");
    let mut offset = 0usize;
    let mut parts: Vec<String> = Vec::new();
    for tensor in &sorted {
        let count = tensor
            .shape
            .iter()
            .try_fold(1usize, |acc, d| acc.checked_mul(*d).ok_or(Error::Overflow))?;
        if count != tensor.data.len() {
            return Err(Error::Shape(format!(
                "tensor {} shape {:?} implies {count} values, has {}",
                tensor.name,
                tensor.shape,
                tensor.data.len()
            )));
        }
        let end = offset + count * 4;
        let shape_text = tensor
            .shape
            .iter()
            .map(|d| d.to_string())
            .collect::<Vec<_>>()
            .join(",");
        parts.push(format!(
            "\"{}\":{{\"dtype\":\"F32\",\"shape\":[{}],\"data_offsets\":[{},{}]}}",
            tensor.name, shape_text, offset, end
        ));
        offset = end;
    }
    if !metadata.is_empty() {
        let mut meta: Vec<&(&str, &str)> = metadata.iter().collect();
        meta.sort_by(|a, b| a.0.cmp(b.0));
        let inner = meta
            .iter()
            .map(|(k, v)| format!("\"{}\":\"{}\"", escape_json(k), escape_json(v)))
            .collect::<Vec<_>>()
            .join(",");
        parts.push(format!("\"__metadata__\":{{{inner}}}"));
    }
    header.push_str(&parts.join(","));
    header.push('}');
    // Pad the header with spaces so (8 + header_len) is a multiple of 8.
    while (8 + header.len()) % 8 != 0 {
        header.push(' ');
    }
    let mut out = Vec::with_capacity(8 + header.len() + offset);
    out.extend_from_slice(&(header.len() as u64).to_le_bytes());
    out.extend_from_slice(header.as_bytes());
    for tensor in &sorted {
        for value in &tensor.data {
            out.extend_from_slice(&value.to_le_bytes());
        }
    }
    Ok(out)
}

fn escape_json(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Read back a safetensors file this tool wrote (F32 tensors only) —
/// used by the verify path and by measurement commands.
pub fn read_safetensors(bytes: &[u8]) -> Result<Vec<Tensor>, Error> {
    if bytes.len() < 8 {
        return Err(Error::BadArtefact("safetensors file too short".to_string()));
    }
    let header_len = u64::from_le_bytes(bytes[..8].try_into().expect("slice")) as usize;
    let header_end = 8usize.checked_add(header_len).ok_or(Error::Overflow)?;
    if header_end > bytes.len() {
        return Err(Error::BadArtefact(
            "safetensors header overruns the file".to_string(),
        ));
    }
    let header_text = std::str::from_utf8(&bytes[8..header_end])
        .map_err(|_| Error::BadArtefact("safetensors header is not utf8".to_string()))?;
    let header = json::parse(header_text.trim_end(), 32)?;
    let Value::Obj(pairs) = header else {
        return Err(Error::BadArtefact(
            "safetensors header is not an object".to_string(),
        ));
    };
    let mut tensors = Vec::new();
    for (name, spec) in &pairs {
        if name == "__metadata__" {
            continue;
        }
        let dtype = spec.get("dtype").and_then(Value::as_str).unwrap_or("");
        if dtype != "F32" {
            return Err(Error::BadArtefact(format!(
                "tensor {name} has dtype {dtype}, only F32 is supported"
            )));
        }
        let shape: Vec<usize> = spec
            .get("shape")
            .and_then(Value::as_arr)
            .ok_or_else(|| Error::BadArtefact(format!("tensor {name} lacks shape")))?
            .iter()
            .map(|v| {
                v.as_f64()
                    .map(|n| n as usize)
                    .ok_or_else(|| Error::BadArtefact(format!("tensor {name} has bad shape")))
            })
            .collect::<Result<_, _>>()?;
        let offsets = spec
            .get("data_offsets")
            .and_then(Value::as_arr)
            .ok_or_else(|| Error::BadArtefact(format!("tensor {name} lacks offsets")))?;
        if offsets.len() != 2 {
            return Err(Error::BadArtefact(format!(
                "tensor {name} offsets malformed"
            )));
        }
        let start = header_end + offsets[0].as_f64().unwrap_or(0.0) as usize;
        let end = header_end + offsets[1].as_f64().unwrap_or(0.0) as usize;
        if end > bytes.len() || start > end || (end - start) % 4 != 0 {
            return Err(Error::BadArtefact(format!(
                "tensor {name} data range [{start},{end}) is invalid"
            )));
        }
        let mut data = Vec::with_capacity((end - start) / 4);
        for chunk in bytes[start..end].as_chunks::<4>().0 {
            data.push(f32::from_le_bytes(*chunk));
        }
        tensors.push(Tensor {
            name: name.clone(),
            shape,
            data,
        });
    }
    Ok(tensors)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hs_tensor_roundtrip() {
        let matrix = Matrix::new(2, 3, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0]).expect("matrix");
        let bytes = hs_tensor_bytes(&matrix);
        let parsed = parse_hs_tensor(&bytes).expect("parse");
        assert_eq!(parsed.data, matrix.data);
    }

    #[test]
    fn hs_tensor_rejects_truncation() {
        let matrix = Matrix::new(1, 2, vec![1.0, 2.0]).expect("matrix");
        let bytes = hs_tensor_bytes(&matrix);
        assert!(parse_hs_tensor(&bytes[..bytes.len() - 4]).is_err());
    }

    #[test]
    fn safetensors_is_byte_deterministic() {
        let tensors = vec![
            Tensor {
                name: "lora_B".to_string(),
                shape: vec![4, 2],
                data: vec![0.5; 8],
            },
            Tensor {
                name: "lora_A".to_string(),
                shape: vec![2, 3],
                data: vec![0.25; 6],
            },
        ];
        let once = safetensors_bytes(&tensors, &[("format", "test")]).expect("write");
        let twice = safetensors_bytes(&tensors, &[("format", "test")]).expect("write");
        assert_eq!(once, twice);
        let back = read_safetensors(&once).expect("read");
        assert_eq!(back.len(), 2);
        assert_eq!(back[0].name, "lora_A");
        assert_eq!(back[0].data, vec![0.25; 6]);
    }

    #[test]
    fn prompt_hash_is_order_sensitive() {
        let a = vec![
            Prompt {
                class: "x".into(),
                split: "train".into(),
                text: "one".into(),
            },
            Prompt {
                class: "x".into(),
                split: "train".into(),
                text: "two".into(),
            },
        ];
        let mut b = a.clone();
        b.reverse();
        assert_ne!(prompt_set_hash(&a), prompt_set_hash(&b));
    }
}
