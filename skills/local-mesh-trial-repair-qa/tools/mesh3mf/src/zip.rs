//! Minimal ZIP writer: STORE entries (no compression), no extra
//! fields, no archive comment, and a fixed DOS date/time
//! (1980-01-01 00:00:00) in every header. Those choices are the
//! determinism contract — the same entries always produce the same
//! bytes, on any machine, at any time.

use crate::crc32::crc32;
use std::fmt;

const LOCAL_HEADER_SIGNATURE: u32 = 0x0403_4b50;
const CENTRAL_HEADER_SIGNATURE: u32 = 0x0201_4b50;
const END_RECORD_SIGNATURE: u32 = 0x0605_4b50;
const VERSION_NEEDED: u16 = 20;
const METHOD_STORE: u16 = 0;
const DOS_TIME_MIDNIGHT: u16 = 0;
const DOS_DATE_1980_01_01: u16 = 0x0021; // (0 << 9) | (1 << 5) | 1
const MAX_ENTRIES: usize = 64;
#[cfg(test)]
const LOCAL_HEADER_BYTES: usize = 30;
#[cfg(test)]
const CENTRAL_HEADER_BYTES: usize = 46;
#[cfg(test)]
const END_RECORD_BYTES: usize = 22;

/// Ways serializing an archive can fail. Both are contract
/// violations by the caller (the entry sets are small and known),
/// never expected runtime conditions.
#[derive(Debug)]
pub enum ZipError {
    /// A ZIP entry name exceeds the u16 length field.
    EntryNameTooLong,
    /// A size or offset exceeds the u32 ZIP fields.
    ArchiveTooLarge,
}

impl fmt::Display for ZipError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EntryNameTooLong => write!(f, "zip entry name exceeds u16 length"),
            Self::ArchiveTooLarge => write!(f, "archive exceeds u32 size fields"),
        }
    }
}

impl std::error::Error for ZipError {}

/// One archive member: a name and its uncompressed bytes.
pub struct ZipEntry<'a> {
    /// Entry path inside the archive.
    pub name: &'a str,
    /// Entry bytes, stored uncompressed.
    pub data: &'a [u8],
}

struct CentralRecord {
    name_len: u16,
    crc: u32,
    size: u32,
    local_offset: u32,
}

fn push_u16(out: &mut Vec<u8>, value: u16) {
    out.extend_from_slice(&value.to_le_bytes());
}

fn push_u32(out: &mut Vec<u8>, value: u32) {
    out.extend_from_slice(&value.to_le_bytes());
}

fn checked_u32(value: usize) -> Result<u32, ZipError> {
    u32::try_from(value).map_err(|_| ZipError::ArchiveTooLarge)
}

fn write_local_header(out: &mut Vec<u8>, entry: &ZipEntry<'_>, crc: u32, size: u32) {
    push_u32(out, LOCAL_HEADER_SIGNATURE);
    push_u16(out, VERSION_NEEDED);
    push_u16(out, 0); // flags
    push_u16(out, METHOD_STORE);
    push_u16(out, DOS_TIME_MIDNIGHT);
    push_u16(out, DOS_DATE_1980_01_01);
    push_u32(out, crc);
    push_u32(out, size); // compressed size == size under STORE
    push_u32(out, size);
    // Name length was range-checked by the caller.
    #[allow(clippy::cast_possible_truncation)]
    push_u16(out, entry.name.len() as u16);
    push_u16(out, 0); // extra field length
    out.extend_from_slice(entry.name.as_bytes());
}

fn write_central_header(out: &mut Vec<u8>, entry: &ZipEntry<'_>, record: &CentralRecord) {
    push_u32(out, CENTRAL_HEADER_SIGNATURE);
    push_u16(out, VERSION_NEEDED); // version made by
    push_u16(out, VERSION_NEEDED);
    push_u16(out, 0); // flags
    push_u16(out, METHOD_STORE);
    push_u16(out, DOS_TIME_MIDNIGHT);
    push_u16(out, DOS_DATE_1980_01_01);
    push_u32(out, record.crc);
    push_u32(out, record.size);
    push_u32(out, record.size);
    push_u16(out, record.name_len);
    push_u16(out, 0); // extra field length
    push_u16(out, 0); // comment length
    push_u16(out, 0); // disk number start
    push_u16(out, 0); // internal attributes
    push_u32(out, 0); // external attributes
    push_u32(out, record.local_offset);
    out.extend_from_slice(entry.name.as_bytes());
}

/// Serialize `entries` as a complete ZIP archive.
///
/// # Panics
/// If the entry table itself is empty or longer than the internal
/// maximum — a caller contract violation, checked before any of
/// the fallible size conversions below.
///
/// # Errors
/// [`ZipError::EntryNameTooLong`] if a name exceeds the u16 length
/// field; [`ZipError::ArchiveTooLarge`] if a size or offset exceeds
/// the u32 fields.
pub fn write_zip(entries: &[ZipEntry<'_>]) -> Result<Vec<u8>, ZipError> {
    assert!(
        !entries.is_empty() && entries.len() <= MAX_ENTRIES,
        "entry table is a fixed internal contract"
    );
    let mut records: Vec<CentralRecord> = Vec::with_capacity(entries.len());
    let mut out: Vec<u8> = Vec::new();
    for entry in entries {
        if entry.name.len() > usize::from(u16::MAX) {
            return Err(ZipError::EntryNameTooLong);
        }
        let size = checked_u32(entry.data.len())?;
        let crc = crc32(entry.data);
        let local_offset = checked_u32(out.len())?;
        write_local_header(&mut out, entry, crc, size);
        out.extend_from_slice(entry.data);
        // Just checked against u16::MAX above.
        #[allow(clippy::cast_possible_truncation)]
        let name_len = entry.name.len() as u16;
        records.push(CentralRecord {
            name_len,
            crc,
            size,
            local_offset,
        });
    }
    let central_offset = checked_u32(out.len())?;
    for (entry, record) in entries.iter().zip(&records) {
        write_central_header(&mut out, entry, record);
    }
    let central_size = checked_u32(out.len())? - central_offset;
    // Entry count fits u16: bounded by MAX_ENTRIES above.
    #[allow(clippy::cast_possible_truncation)]
    let count = entries.len() as u16;
    push_u32(&mut out, END_RECORD_SIGNATURE);
    push_u16(&mut out, 0); // disk number
    push_u16(&mut out, 0); // central directory disk
    push_u16(&mut out, count);
    push_u16(&mut out, count);
    push_u32(&mut out, central_size);
    push_u32(&mut out, central_offset);
    push_u16(&mut out, 0); // comment length
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::{CENTRAL_HEADER_BYTES, END_RECORD_BYTES, LOCAL_HEADER_BYTES, ZipEntry, write_zip};

    fn sample_entries() -> [ZipEntry<'static>; 2] {
        [
            ZipEntry {
                name: "a.txt",
                data: b"hello",
            },
            ZipEntry {
                name: "dir/b.bin",
                data: &[0u8; 7],
            },
        ]
    }

    #[test]
    fn output_is_byte_deterministic() {
        let entries = sample_entries();
        assert_eq!(write_zip(&entries).unwrap(), write_zip(&entries).unwrap());
    }

    #[test]
    fn layout_sizes_add_up() {
        let entries = sample_entries();
        let bytes = write_zip(&entries).unwrap();
        let names: usize = entries.iter().map(|e| e.name.len()).sum();
        let data: usize = entries.iter().map(|e| e.data.len()).sum();
        let expected =
            2 * LOCAL_HEADER_BYTES + 2 * CENTRAL_HEADER_BYTES + END_RECORD_BYTES + 2 * names + data;
        assert_eq!(bytes.len(), expected);
        assert_eq!(&bytes[0..4], &[0x50, 0x4B, 0x03, 0x04]);
    }
}
