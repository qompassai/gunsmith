//! STL reading, mirroring the estate checker's `parse_stl`
//! (`scripts/meshcheck.py`) behaviour for behaviour: its reader is
//! the reference for what must parse. Binary detection is the
//! exact size identity `len == 84 + 50 * count` with the header
//! count at offset 80; a size mismatch on a file not starting with
//! `solid` is truncated/corrupt, anything else falls to the ASCII
//! state machine (facet normal / vertex / endfacet, exactly 3
//! vertices per facet).
//!
//! Coordinates come back as f64: binary f32s widened exactly (an
//! f32 is exactly representable in f64), ASCII decimals parsed as
//! f64 — the same values the checker's Python reader produces.
//! One deliberate divergence: NaN or infinite vertex coordinates
//! fail closed here ([`StlReason::NonFiniteCoordinate`]); the
//! checker would carry them into a meaningless census, and a 3MF
//! document cannot represent them faithfully.

use super::errors::StlReason;

/// One triangle: three vertices, each an (x, y, z) in millimetres.
pub(crate) type Face = [[f64; 3]; 3];

const BINARY_HEADER_BYTES: usize = 84;
const BINARY_FACET_BYTES: usize = 50;

/// Parse STL bytes into raw faces.
///
/// # Errors
/// A typed [`StlReason`] for every refusal, mirroring the checker.
pub(crate) fn parse_stl(data: &[u8]) -> Result<Vec<Face>, StlReason> {
    if data.len() >= BINARY_HEADER_BYTES {
        let count = u32::from_le_bytes([data[80], data[81], data[82], data[83]]) as usize;
        if data.len() == BINARY_HEADER_BYTES + BINARY_FACET_BYTES * count {
            return parse_binary(data, count);
        }
        // A binary file whose size disagrees with its header count
        // is truncated or corrupt; do not fall through to the ASCII
        // parser, which could mistake the header text for a solid.
        if !data.starts_with(b"solid") {
            return Err(StlReason::TruncatedOrCorruptBinaryStl);
        }
    }
    parse_ascii(data)
}

fn read_f32(data: &[u8], offset: usize) -> f32 {
    f32::from_le_bytes([
        data[offset],
        data[offset + 1],
        data[offset + 2],
        data[offset + 3],
    ])
}

fn parse_binary(data: &[u8], count: usize) -> Result<Vec<Face>, StlReason> {
    let mut faces = Vec::with_capacity(count);
    let mut offset = BINARY_HEADER_BYTES;
    for _ in 0..count {
        // 12 little-endian f32s: normal (3, discarded — the emitter
        // writes geometry only) then the three vertices.
        let mut vals = [0.0_f64; 12];
        for (i, slot) in vals.iter_mut().enumerate() {
            *slot = f64::from(read_f32(data, offset + 4 * i));
        }
        let face = [
            [vals[3], vals[4], vals[5]],
            [vals[6], vals[7], vals[8]],
            [vals[9], vals[10], vals[11]],
        ];
        check_finite(&face)?;
        faces.push(face);
        offset += BINARY_FACET_BYTES;
    }
    Ok(faces)
}

fn check_finite(face: &Face) -> Result<(), StlReason> {
    if face.iter().flatten().all(|c| c.is_finite()) {
        Ok(())
    } else {
        Err(StlReason::NonFiniteCoordinate)
    }
}

fn parse_ascii(data: &[u8]) -> Result<Vec<Face>, StlReason> {
    let text = std::str::from_utf8(data).map_err(|_| StlReason::NotStl)?;
    if !text.contains("facet") || !text.contains("vertex") {
        return Err(StlReason::NotStl);
    }
    let mut faces: Vec<Face> = Vec::new();
    let mut have_normal = false;
    let mut current: Vec<[f64; 3]> = Vec::new();
    for line in text.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.is_empty() {
            continue;
        }
        if parts[0] == "facet" && parts.len() == 5 && parts[1] == "normal" {
            // The normal itself is discarded, but the checker parses
            // its numbers; a non-number there is malformed input.
            for token in &parts[2..5] {
                token
                    .parse::<f64>()
                    .map_err(|_| StlReason::AsciiStlBadNumber)?;
            }
            have_normal = true;
            current.clear();
        } else if parts[0] == "vertex" && parts.len() == 4 {
            let mut vertex = [0.0_f64; 3];
            for (slot, token) in vertex.iter_mut().zip(&parts[1..4]) {
                *slot = token
                    .parse::<f64>()
                    .map_err(|_| StlReason::AsciiStlBadNumber)?;
            }
            current.push(vertex);
        } else if parts[0] == "endfacet" {
            if !have_normal || current.len() != 3 {
                return Err(StlReason::AsciiStlMalformedFacet);
            }
            let face = [current[0], current[1], current[2]];
            check_finite(&face)?;
            faces.push(face);
            have_normal = false;
            current.clear();
        }
    }
    if faces.is_empty() {
        return Err(StlReason::AsciiStlNoFacets);
    }
    Ok(faces)
}

#[cfg(test)]
mod tests {
    use super::parse_stl;

    fn binary_stl(facets: &[[f32; 12]]) -> Vec<u8> {
        let mut out = vec![0_u8; 80];
        out.extend_from_slice(&u32::try_from(facets.len()).unwrap().to_le_bytes());
        for facet in facets {
            for value in facet {
                out.extend_from_slice(&value.to_le_bytes());
            }
            out.extend_from_slice(&0_u16.to_le_bytes());
        }
        out
    }

    const ONE_FACET: [f32; 12] = [
        0.0, 0.0, 1.0, // normal
        0.0, 0.0, 0.0, // v1
        1.5, 0.0, 0.0, // v2
        0.0, 2.5, 0.0, // v3
    ];

    #[test]
    fn binary_cube_facet_widens_exactly() {
        let faces = parse_stl(&binary_stl(&[ONE_FACET])).unwrap();
        assert_eq!(faces.len(), 1);
        assert_eq!(faces[0][1], [1.5, 0.0, 0.0]);
        assert_eq!(faces[0][2], [0.0, 2.5, 0.0]);
        // f32 0.1 widens to its exact f64, not the f64 nearest 0.1.
        let mut widened = ONE_FACET;
        widened[6] = 0.1;
        let faces = parse_stl(&binary_stl(&[widened])).unwrap();
        assert_eq!(faces[0][1][0], f64::from(0.1_f32));
        assert_ne!(faces[0][1][0], 0.1_f64);
    }

    #[test]
    fn truncated_binary_is_refused() {
        let mut bytes = binary_stl(&[ONE_FACET, ONE_FACET]);
        bytes.truncate(84 + 50);
        assert_eq!(
            parse_stl(&bytes).unwrap_err().code(),
            "truncated_or_corrupt_binary_stl"
        );
    }

    #[test]
    fn ascii_facet_round_trips() {
        let text = "solid t\n facet normal 0 0 1\n  outer loop\n\
                    vertex 0 0 0\n   vertex 1 0 0\n   vertex 0 1 0\n\
                    endloop\n endfacet\nendsolid t\n";
        let faces = parse_stl(text.as_bytes()).unwrap();
        assert_eq!(faces, [[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]]);
    }

    #[test]
    fn ascii_malformed_and_garbage_are_refused() {
        let two_verts = "solid t\nfacet normal 0 0 1\nvertex 0 0 0\nvertex 1 0 0\nendfacet\n";
        assert_eq!(
            parse_stl(two_verts.as_bytes()).unwrap_err().code(),
            "ascii_stl_malformed_facet"
        );
        assert_eq!(
            parse_stl(b"just some text\n").unwrap_err().code(),
            "not_stl"
        );
        let nan =
            "solid t\nfacet normal 0 0 1\nvertex nan 0 0\nvertex 1 0 0\nvertex 0 1 0\nendfacet\n";
        assert_eq!(
            parse_stl(nan.as_bytes()).unwrap_err().code(),
            "non_finite_coordinate"
        );
    }
}
