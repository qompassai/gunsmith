//! IEEE CRC-32 (ISO 3309, polynomial 0xEDB88320) — the checksum ZIP
//! archives carry per entry. Table-driven; the table is built once
//! on first use from the polynomial, so the generator stays
//! dependency-free and its output byte-deterministic.

use std::sync::LazyLock;

const POLYNOMIAL: u32 = 0xEDB8_8320;
static TABLE: LazyLock<[u32; 256]> = LazyLock::new(build_table);

fn build_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    let mut byte: u8 = 0;
    loop {
        let mut crc = u32::from(byte);
        let mut bit = 0;
        while bit < 8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ POLYNOMIAL
            } else {
                crc >> 1
            };
            bit += 1;
        }
        table[usize::from(byte)] = crc;
        if byte == u8::MAX {
            break;
        }
        byte += 1;
    }
    table
}

/// CRC-32 of `data`, as stored in ZIP local and central headers.
#[must_use]
pub fn crc32(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for &byte in data {
        let index = ((crc ^ u32::from(byte)) & 0xFF) as usize;
        crc = TABLE[index] ^ (crc >> 8);
    }
    crc ^ 0xFFFF_FFFF
}

#[cfg(test)]
mod tests {
    use super::crc32;

    #[test]
    fn check_value_matches_published_vector() {
        // The standard CRC-32 check value for the ASCII string "123456789".
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn empty_input_is_zero() {
        assert_eq!(crc32(b""), 0);
    }
}
