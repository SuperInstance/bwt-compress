//! RLE optimized for post-BWT data.

pub fn encode(data: &[u8]) -> Vec<u8> {
    let mut result = Vec::new();
    let mut i = 0;

    while i < data.len() {
        if data[i] == 0 {
            // Count consecutive zeros
            let mut count = 0;
            while i < data.len() && data[i] == 0 {
                count += 1;
                i += 1;
            }
            // Encode count using bijective binary (RUNA=0, RUNB=1 digits, base 2)
            // This is similar to bzip2's run-length encoding
            if count > 0 {
                let mut n = count;
                let mut run_bits = Vec::new();
                while n > 0 {
                    run_bits.push((n & 1) as u8);
                    n /= 2;
                }
                for &bit in &run_bits {
                    // Use special markers: 1 for RUNA, 2 for RUNB
                    result.push(bit + 1);
                }
            }
        } else {
            // Non-zero: encode as value + 2 (to distinguish from run markers)
            result.push(data[i] + 2);
            i += 1;
        }
    }

    result
}

/// Decode zero-run-length encoded data.
pub fn decode(data: &[u8]) -> Vec<u8> {
    let mut result = Vec::new();
    let mut i = 0;

    while i < data.len() {
        if data[i] == 1 || data[i] == 2 {
            // Run markers
            let mut count = 0usize;
            let mut power = 1usize;
            while i < data.len() && (data[i] == 1 || data[i] == 2) {
                count += ((data[i] - 1) as usize) * power;
                power *= 2;
                i += 1;
            }
            result.extend(std::iter::repeat_n(0, count));
        } else {
            // Non-zero: subtract 2 to get original
            result.push(data[i] - 2);
            i += 1;
        }
    }

    result
}

/// Simple byte-level RLE for post-BWT data.
pub fn simple_rle_encode(data: &[u8]) -> Vec<u8> {
    if data.is_empty() {
        return Vec::new();
    }

    let mut result = Vec::new();
    let mut current = data[0];
    let mut count: u8 = 1;

    for &byte in &data[1..] {
        if byte == current && count < 255 {
            count += 1;
        } else {
            result.push(current);
            if current == 0 && count > 0 {
                result.push(count);
            } else {
                // For non-zero, emit each byte individually for simplicity
                for _ in 1..count {
                    result.push(current);
                }
            }
            current = byte;
            count = 1;
        }
    }

    result.push(current);
    if current == 0 && count > 0 {
        result.push(count);
    } else {
        for _ in 1..count {
            result.push(current);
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
    fn test_no_zeros() {
        let data = vec![1, 2, 3, 4, 5];
        let encoded = encode(&data);
        let decoded = decode(&encoded);
        assert_eq!(decoded, data);
    }

    #[test]
    fn test_all_zeros() {
        let data = vec![0; 10];
        let encoded = encode(&data);
        let decoded = decode(&encoded);
        assert_eq!(decoded, data);
    }

    #[test]
    fn test_mixed_zeros_and_values() {
        let data = vec![0, 0, 0, 5, 0, 0, 3, 0];
        let encoded = encode(&data);
        let decoded = decode(&encoded);
        assert_eq!(decoded, data);
    }

    #[test]
    fn test_roundtrip_post_bwt_like() {
        // Simulates what BWT+MTF output might look like
        let data = vec![0, 0, 0, 0, 0, 0, 1, 0, 0, 2, 0, 0, 0, 0, 3];
        let encoded = encode(&data);
        let decoded = decode(&encoded);
        assert_eq!(decoded, data);
    }

    #[test]
    fn test_simple_rle() {
        let data = vec![0, 0, 0, 5, 5, 5];
        let encoded = simple_rle_encode(&data);
        assert!(!encoded.is_empty());
    }
}
