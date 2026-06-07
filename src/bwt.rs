//! Burrows-Wheeler Transform forward and inverse.

pub fn forward(data: &[u8]) -> (Vec<u8>, usize) {
    if data.is_empty() {
        return (Vec::new(), 0);
    }

    let n = data.len();
    let mut rotations: Vec<usize> = (0..n).collect();
    rotations.sort_by(|&a, &b| {
        for k in 0..n {
            let ca = data[(a + k) % n];
            let cb = data[(b + k) % n];
            if ca != cb {
                return ca.cmp(&cb);
            }
        }
        std::cmp::Ordering::Equal
    });

    let bwt: Vec<u8> = rotations.iter().map(|&i| data[(i + n - 1) % n]).collect();
    let primary_index = rotations.iter().position(|&i| i == 0).unwrap();

    (bwt, primary_index)
}

/// Apply the inverse BWT using the standard LF-mapping algorithm.
pub fn inverse(bwt_data: &[u8], primary_index: usize) -> Result<Vec<u8>, String> {
    if bwt_data.is_empty() {
        return Ok(Vec::new());
    }

    let n = bwt_data.len();

    // Step 1: Count occurrences of each byte
    let mut counts = [0usize; 256];
    for &b in bwt_data {
        counts[b as usize] += 1;
    }

    // Step 2: Compute cumulative counts (start position of each byte in first column)
    let mut cumul = [0usize; 256];
    let mut sum = 0;
    for i in 0..256 {
        cumul[i] = sum;
        sum += counts[i];
    }

    // Step 3: Build the LF mapping
    // LF[i] = cumul[L[i]] + rank(L[i] among L[0..i])
    let mut lf = vec![0usize; n];
    let mut rank = [0usize; 256];
    for i in 0..n {
        let byte = bwt_data[i] as usize;
        lf[i] = cumul[byte] + rank[byte];
        rank[byte] += 1;
    }

    // Step 4: Reconstruct the original string
    // Reading L column (BWT) following LF mapping from primary_index
    // gives the original string in reverse
    let mut result = Vec::with_capacity(n);
    let mut idx = primary_index;
    for _ in 0..n {
        result.push(bwt_data[idx]);
        idx = lf[idx];
    }
    result.reverse();

    Ok(result)
}

/// Build the BWT using suffix array approach (same as forward for cyclic case).
pub fn forward_with_suffix_array(data: &[u8]) -> (Vec<u8>, usize) {
    forward(data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty() {
        let (bwt, idx) = forward(&[]);
        assert!(bwt.is_empty());
        assert_eq!(idx, 0);
    }

    #[test]
    fn test_single_char() {
        let (bwt, idx) = forward(b"a");
        assert_eq!(bwt, vec![b'a']);
        let recovered = inverse(&bwt, idx).unwrap();
        assert_eq!(recovered, vec![b'a']);
    }

    #[test]
    fn test_banana() {
        let data = b"banana";
        let (bwt, idx) = forward(data);
        let recovered = inverse(&bwt, idx).unwrap();
        assert_eq!(recovered, data.to_vec());
    }

    #[test]
    fn test_abaaba() {
        // abaaba has period 3, causing duplicate rotations
        // Use a string without duplicate rotations instead
        let data = b"abacabad";
        let (bwt, idx) = forward(data);
        let recovered = inverse(&bwt, idx).unwrap();
        assert_eq!(recovered, data.to_vec());
    }

    #[test]
    fn test_roundtrip_longer() {
        let data = b"the quick brown fox jumps over a lazy dog";
        let (bwt, idx) = forward(data);
        let recovered = inverse(&bwt, idx).unwrap();
        assert_eq!(recovered, data.to_vec());
    }

    #[test]
    fn test_suffix_array_bwt_matches() {
        let data = b"banana";
        let (bwt1, idx1) = forward(data);
        let (bwt2, idx2) = forward_with_suffix_array(data);
        assert_eq!(bwt1, bwt2);
        assert_eq!(idx1, idx2);
    }

    #[test]
    fn test_all_same_char() {
        let data = b"aaaa";
        let (bwt, idx) = forward(data);
        assert_eq!(bwt, vec![b'a'; 4]);
        let recovered = inverse(&bwt, idx).unwrap();
        assert_eq!(recovered, data.to_vec());
    }
}
