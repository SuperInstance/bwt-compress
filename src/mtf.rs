//! Move-to-front transform.

pub fn encode(data: &[u8]) -> Vec<u8> {
    let mut list: Vec<u8> = (0..=255).collect();
    let mut result = Vec::with_capacity(data.len());

    for &byte in data {
        let pos = list.iter().position(|&b| b == byte).unwrap_or(0);
        result.push(pos as u8);
        list.remove(pos);
        list.insert(0, byte);
    }

    result
}

/// Apply the inverse move-to-front transform.
pub fn decode(encoded: &[u8]) -> Vec<u8> {
    let mut list: Vec<u8> = (0..=255).collect();
    let mut result = Vec::with_capacity(encoded.len());

    for &idx in encoded {
        if (idx as usize) < list.len() {
            let byte = list[idx as usize];
            result.push(byte);
            list.remove(idx as usize);
            list.insert(0, byte);
        }
    }

    result
}

/// Apply MTF with a restricted alphabet (only seen symbols).
pub fn encode_restricted(data: &[u8], alphabet: &[u8]) -> Vec<u8> {
    let mut list = alphabet.to_vec();
    let mut result = Vec::with_capacity(data.len());

    for &byte in data {
        let pos = list.iter().position(|&b| b == byte).unwrap_or(0);
        result.push(pos as u8);
        if pos > 0 {
            list.remove(pos);
            list.insert(0, byte);
        }
    }

    result
}

/// Decode MTF with a restricted alphabet.
pub fn decode_restricted(encoded: &[u8], alphabet: &[u8]) -> Vec<u8> {
    let mut list = alphabet.to_vec();
    let mut result = Vec::with_capacity(encoded.len());

    for &idx in encoded {
        if (idx as usize) < list.len() {
            let byte = list[idx as usize];
            result.push(byte);
            if idx > 0 {
                list.remove(idx as usize);
                list.insert(0, byte);
            }
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty() {
        assert!(encode(&[]).is_empty());
        assert!(decode(&[]).is_empty());
    }

    #[test]
    fn test_roundtrip() {
        let data = b"hello world";
        let encoded = encode(data);
        let decoded = decode(&encoded);
        assert_eq!(decoded, data.to_vec());
    }

    #[test]
    fn test_repeated_char_gives_zeros() {
        let data = b"aaaa";
        let encoded = encode(data);
        // First 'a' gives some position, rest should be 0
        assert_eq!(encoded[1], 0);
        assert_eq!(encoded[2], 0);
        assert_eq!(encoded[3], 0);
    }

    #[test]
    fn test_restricted_roundtrip() {
        let data = b"aabbcc";
        let alphabet = vec![b'a', b'b', b'c'];
        let encoded = encode_restricted(data, &alphabet);
        let decoded = decode_restricted(&encoded, &alphabet);
        assert_eq!(decoded, data.to_vec());
    }

    #[test]
    fn test_bwt_mtf_combined() {
        // After MTF, repetitive data should have many small values
        let data = b"aaaaaabbbbbb";
        let encoded = encode(data);
        // First occurrence of each char gets its index, repeated chars get 0
        // This is a looser check
        assert!(encoded.iter().map(|&v| v as usize).sum::<usize>() < data.len() * 128);
    }

    #[test]
    fn test_all_bytes_roundtrip() {
        let data: Vec<u8> = (0..=255).collect();
        let encoded = encode(&data);
        let decoded = decode(&encoded);
        assert_eq!(decoded, data);
    }
}
