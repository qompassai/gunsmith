//! Minimal GGUF reader: header, key/value metadata, the tensor
//! directory, the tokenizer vocabulary, and one tensor at a time as
//! f32. Only what the builders need — the lm_head matrix (for masks
//! and logit-level measurement) and `tokenizer.ggml.tokens`.
//!
//! Supported tensor types: F32, F16, Q8_0. Anything else is a named
//! error, not a silent misread. All sizes are checked before reads.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use crate::Error;

const GGUF_MAGIC: &[u8; 4] = b"GGUF";
const STRING_BYTES_MAX: u64 = 16 * 1024 * 1024;
const ARRAY_LEN_MAX: u64 = 8 * 1024 * 1024;
const KV_COUNT_MAX: u64 = 100_000;

#[derive(Debug, Clone)]
pub enum KvValue {
    U8(u8),
    I8(i8),
    U16(u16),
    I16(i16),
    U32(u32),
    I32(i32),
    F32(f32),
    Bool(bool),
    Str(String),
    U64(u64),
    I64(i64),
    F64(f64),
    StrArray(Vec<String>),
    NumArray(Vec<f64>),
}

#[derive(Debug, Clone)]
pub struct TensorInfo {
    /// Dimensions as stored (GGUF order: ne[0] is the contiguous axis).
    pub dims: Vec<u64>,
    pub type_id: u32,
    pub offset: u64,
}

pub struct Gguf {
    pub kv: BTreeMap<String, KvValue>,
    pub tensors: BTreeMap<String, TensorInfo>,
    pub data_start: u64,
    file: File,
}

struct Cursor {
    file: File,
    buf: Vec<u8>,
    pos: usize,
}

impl Cursor {
    fn fill(&mut self, n: usize) -> Result<&[u8], Error> {
        while self.pos + n > self.buf.len() {
            let mut chunk = vec![0u8; 64 * 1024];
            let read = self
                .file
                .read(&mut chunk)
                .map_err(|e| Error::Io(format!("gguf read: {e}")))?;
            if read == 0 {
                break; // EOF: the caller's length check reports it.
            }
            chunk.truncate(read);
            self.buf.extend_from_slice(&chunk);
        }
        let available = self.buf.len() - self.pos;
        Ok(&self.buf[self.pos..self.pos + n.min(available)])
    }

    fn take(&mut self, n: usize) -> Result<Vec<u8>, Error> {
        let slice = self.fill(n)?;
        if slice.len() < n {
            return Err(Error::Gguf("unexpected end of file in header".to_string()));
        }
        let out = slice.to_vec();
        self.pos += n;
        Ok(out)
    }

    fn u8(&mut self) -> Result<u8, Error> {
        Ok(self.take(1)?[0])
    }

    fn u16(&mut self) -> Result<u16, Error> {
        Ok(u16::from_le_bytes(
            self.take(2)?.try_into().expect("2 bytes"),
        ))
    }

    fn u32(&mut self) -> Result<u32, Error> {
        Ok(u32::from_le_bytes(
            self.take(4)?.try_into().expect("4 bytes"),
        ))
    }

    fn i32(&mut self) -> Result<i32, Error> {
        Ok(i32::from_le_bytes(
            self.take(4)?.try_into().expect("4 bytes"),
        ))
    }

    fn u64(&mut self) -> Result<u64, Error> {
        Ok(u64::from_le_bytes(
            self.take(8)?.try_into().expect("8 bytes"),
        ))
    }

    fn i64(&mut self) -> Result<i64, Error> {
        Ok(i64::from_le_bytes(
            self.take(8)?.try_into().expect("8 bytes"),
        ))
    }

    fn f32(&mut self) -> Result<f32, Error> {
        Ok(f32::from_le_bytes(
            self.take(4)?.try_into().expect("4 bytes"),
        ))
    }

    fn f64(&mut self) -> Result<f64, Error> {
        Ok(f64::from_le_bytes(
            self.take(8)?.try_into().expect("8 bytes"),
        ))
    }

    fn string(&mut self) -> Result<String, Error> {
        let len = self.u64()?;
        if len > STRING_BYTES_MAX {
            return Err(Error::Gguf(format!(
                "string of {len} bytes over budget {STRING_BYTES_MAX}"
            )));
        }
        let bytes = self.take(len as usize)?;
        String::from_utf8(bytes)
            .map_err(|_| Error::Gguf("metadata string is not valid utf8".to_string()))
    }

    fn value(&mut self, type_id: u32) -> Result<KvValue, Error> {
        match type_id {
            0 => Ok(KvValue::U8(self.u8()?)),
            1 => Ok(KvValue::I8(self.u8()? as i8)),
            2 => Ok(KvValue::U16(self.u16()?)),
            3 => Ok(KvValue::I16(self.u16()? as i16)),
            4 => Ok(KvValue::U32(self.u32()?)),
            5 => Ok(KvValue::I32(self.i32()?)),
            6 => Ok(KvValue::F32(self.f32()?)),
            7 => Ok(KvValue::Bool(self.u8()? != 0)),
            8 => Ok(KvValue::Str(self.string()?)),
            9 => {
                let elem_type = self.u32()?;
                let len = self.u64()?;
                if len > ARRAY_LEN_MAX {
                    return Err(Error::Gguf(format!(
                        "array of {len} over budget {ARRAY_LEN_MAX}"
                    )));
                }
                if elem_type == 8 {
                    let mut items = Vec::with_capacity(len as usize);
                    for _ in 0..len {
                        items.push(self.string()?);
                    }
                    Ok(KvValue::StrArray(items))
                } else {
                    let mut items = Vec::with_capacity(len as usize);
                    for _ in 0..len {
                        let v = self.value(elem_type)?;
                        items.push(match v {
                            KvValue::U8(x) => x as f64,
                            KvValue::I8(x) => x as f64,
                            KvValue::U16(x) => x as f64,
                            KvValue::I16(x) => x as f64,
                            KvValue::U32(x) => x as f64,
                            KvValue::I32(x) => x as f64,
                            KvValue::F32(x) => x as f64,
                            KvValue::U64(x) => x as f64,
                            KvValue::I64(x) => x as f64,
                            KvValue::F64(x) => x,
                            _ => return Err(Error::Gguf("array of non-numeric type".to_string())),
                        });
                    }
                    Ok(KvValue::NumArray(items))
                }
            }
            10 => Ok(KvValue::U64(self.u64()?)),
            11 => Ok(KvValue::I64(self.i64()?)),
            12 => Ok(KvValue::F64(self.f64()?)),
            other => Err(Error::Gguf(format!("unknown kv type {other}"))),
        }
    }
}

impl Gguf {
    pub fn open(path: &Path) -> Result<Gguf, Error> {
        let file =
            File::open(path).map_err(|e| Error::Io(format!("open {}: {e}", path.display())))?;
        let mut cursor = Cursor {
            file,
            buf: Vec::new(),
            pos: 0,
        };
        let magic = cursor.take(4)?;
        if magic != GGUF_MAGIC {
            return Err(Error::Gguf(format!(
                "{} is not a GGUF file (bad magic)",
                path.display()
            )));
        }
        let version = cursor.u32()?;
        if version != 3 {
            return Err(Error::Gguf(format!(
                "GGUF version {version} not supported (only v3)"
            )));
        }
        let tensor_count = cursor.u64()?;
        let kv_count = cursor.u64()?;
        if kv_count > KV_COUNT_MAX {
            return Err(Error::Gguf(format!("kv count {kv_count} over budget")));
        }
        let mut kv = BTreeMap::new();
        for _ in 0..kv_count {
            let key = cursor.string()?;
            let type_id = cursor.u32()?;
            let value = cursor.value(type_id)?;
            kv.insert(key, value);
        }
        let mut tensors = BTreeMap::new();
        for _ in 0..tensor_count {
            let name = cursor.string()?;
            let n_dims = cursor.u32()?;
            if n_dims > 4 {
                return Err(Error::Gguf(format!("tensor {name} has {n_dims} dims")));
            }
            let mut dims = Vec::with_capacity(n_dims as usize);
            for _ in 0..n_dims {
                dims.push(cursor.u64()?);
            }
            let type_id = cursor.u32()?;
            let offset = cursor.u64()?;
            tensors.insert(
                name,
                TensorInfo {
                    dims,
                    type_id,
                    offset,
                },
            );
        }
        let alignment = match kv.get("general.alignment") {
            Some(KvValue::U32(v)) => *v as u64,
            _ => 32,
        };
        let header_bytes = cursor.pos as u64;
        let data_start = header_bytes.div_ceil(alignment) * alignment;
        let mut file = cursor.file;
        file.seek(SeekFrom::Start(0))
            .map_err(|e| Error::Io(format!("gguf seek: {e}")))?;
        Ok(Gguf {
            kv,
            tensors,
            data_start,
            file,
        })
    }

    pub fn metadata_string(&self, key: &str) -> Option<&str> {
        match self.kv.get(key) {
            Some(KvValue::Str(s)) => Some(s),
            _ => None,
        }
    }

    pub fn tokenizer_tokens(&self) -> Result<&[String], Error> {
        match self.kv.get("tokenizer.ggml.tokens") {
            Some(KvValue::StrArray(tokens)) => Ok(tokens),
            _ => Err(Error::Gguf(
                "tokenizer.ggml.tokens missing from GGUF metadata".to_string(),
            )),
        }
    }

    /// Read one tensor fully as f32. Supports F32, F16, Q8_0.
    pub fn tensor_as_f32(&mut self, name: &str) -> Result<(Vec<u64>, Vec<f32>), Error> {
        let info = self
            .tensors
            .get(name)
            .ok_or_else(|| Error::Gguf(format!("tensor {name} not present")))?
            .clone();
        let count: u64 = info.dims.iter().product();
        let byte_len = match info.type_id {
            0 => count * 4,
            1 => count * 2,
            8 => (count / 32) * 34,
            other => {
                return Err(Error::Gguf(format!(
                    "tensor {name} type {other} not supported (F32/F16/Q8_0 only)"
                )));
            }
        };
        if byte_len > 1 << 33 {
            return Err(Error::Gguf(format!(
                "tensor {name} is {byte_len} bytes, over the read budget"
            )));
        }
        let mut raw = vec![0u8; byte_len as usize];
        self.file
            .seek(SeekFrom::Start(self.data_start + info.offset))
            .map_err(|e| Error::Io(format!("gguf seek: {e}")))?;
        self.file
            .read_exact(&mut raw)
            .map_err(|e| Error::Io(format!("gguf tensor read: {e}")))?;
        let out = match info.type_id {
            0 => raw
                .as_chunks::<4>()
                .0
                .iter()
                .map(|c| f32::from_le_bytes(*c))
                .collect(),
            1 => raw
                .as_chunks::<2>()
                .0
                .iter()
                .map(|c| f16_to_f32(u16::from_le_bytes(*c)))
                .collect(),
            8 => {
                let mut values = Vec::with_capacity(count as usize);
                for block in raw.as_chunks::<34>().0 {
                    let scale = f16_to_f32(u16::from_le_bytes([block[0], block[1]]));
                    for i in 0..32 {
                        values.push(scale * block[2 + i] as i8 as f32);
                    }
                }
                values
            }
            _ => unreachable!(),
        };
        Ok((info.dims, out))
    }
}

/// IEEE 754 half -> single conversion.
pub fn f16_to_f32(half: u16) -> f32 {
    let sign = ((half >> 15) & 1) as u32;
    let exp = ((half >> 10) & 0x1f) as i32;
    let frac = (half & 0x3ff) as u32;
    let bits = if exp == 0 {
        if frac == 0 {
            sign << 31
        } else {
            // Subnormal: normalise.
            let mut e = -14i32;
            let mut f = frac;
            while f & 0x400 == 0 {
                f <<= 1;
                e -= 1;
            }
            f &= 0x3ff;
            (sign << 31) | (((e + 127) as u32) << 23) | (f << 13)
        }
    } else if exp == 31 {
        (sign << 31) | (0xff << 23) | (frac << 13)
    } else {
        (sign << 31) | (((exp - 15 + 127) as u32) << 23) | (frac << 13)
    };
    f32::from_bits(bits)
}

/// Decode a GGUF tokenizer token (GPT-2 byte-level BPE string form)
/// back to the text it represents. Returns None if the token contains
/// bytes that do not form valid UTF-8 (byte-fallback tokens for
/// non-UTF8 fragments) — callers treat those as unclassifiable.
pub fn decode_bpe_token(token: &str) -> Option<String> {
    let mut bytes = Vec::with_capacity(token.len());
    for ch in token.chars() {
        bytes.push(byte_for_bpe_char(ch)?);
    }
    String::from_utf8(bytes).ok()
}

/// The GPT-2 byte->unicode map, inverted. The map sends bytes in the
/// printable ranges to themselves and the remaining bytes to code
/// points 256.. in order.
fn byte_for_bpe_char(ch: char) -> Option<u8> {
    let cp = ch as u32;
    if (0x21..=0x7E).contains(&cp) || (0xA1..=0xAC).contains(&cp) || (0xAE..=0xFF).contains(&cp) {
        return u8::try_from(cp).ok();
    }
    if (0x100..=0x143).contains(&cp) {
        // The 68 non-printable bytes in order: 0..32, 127..161,
        // 173. Their images are 256..324.
        let mut skipped: Vec<u32> = (0..=32).collect();
        skipped.extend(127..161);
        skipped.push(173);
        let index = (cp - 0x100) as usize;
        return skipped.get(index).map(|b| *b as u8);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn f16_roundtrip_values() {
        assert_eq!(f16_to_f32(0x3c00), 1.0);
        assert_eq!(f16_to_f32(0xc000), -2.0);
        assert_eq!(f16_to_f32(0x0000), 0.0);
        assert!((f16_to_f32(0x3555) - 0.33325).abs() < 1e-4);
    }

    #[test]
    fn bpe_decode_handles_plain_and_space() {
        // 'Ġ' is the BPE image of the space byte.
        assert_eq!(decode_bpe_token("Ġthe"), Some(" the".to_string()));
        assert_eq!(decode_bpe_token("hello"), Some("hello".to_string()));
    }
}
