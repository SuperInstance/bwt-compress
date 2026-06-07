//! Move-to-front encoding.
//!
//! Transforms symbol sequences by replacing each symbol with its position
//! in a moving list, improving compressibility after BWT.

/// Encode a byte sequence using move-to-front transform.
pub fn mtf_encode(data: &[u8]) -> Vec<u8> {
    let mut list: Vec<u8> = (0..=255).collect();
    let mut result = Vec::with_capacity(data.len());

    for &b in data {
        let pos = list.iter().position(|&x| x == b).unwrap();
        result.push(pos as u8);
        list.remove(pos);
        list.insert(0, b);
    }

    result
}

/// Decode a move-to-front encoded sequence.
pub fn mtf_decode(data: &[u8]) -> Vec<u8> {
    let mut list: Vec<u8> = (0..=255).collect();
    let mut result = Vec::with_capacity(data.len());

    for &pos in data {
        let b = list[pos as usize];
        result.push(b);
        list.remove(pos as usize);
        list.insert(0, b);
    }

    result
}
