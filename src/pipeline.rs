//! Full compression pipeline combining BWT, MTF, and RLE.

use crate::{bwt, mtf, rle_after};

/// Compressed output containing all data needed for decompression.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompressedData {
    /// RLE-encoded data after BWT + MTF
    pub data: Vec<u8>,
    /// Primary index from BWT
    pub primary_index: usize,
    /// Original data length
    pub original_len: usize,
}

/// Compress data using the full BWT + MTF + RLE pipeline.
pub fn compress(data: &[u8]) -> CompressedData {
    if data.is_empty() {
        return CompressedData {
            data: Vec::new(),
            primary_index: 0,
            original_len: 0,
        };
    }

    // Step 1: BWT
    let (bwt_data, primary_index) = bwt::forward(data);

    // Step 2: MTF
    let mtf_data = mtf::encode(&bwt_data);

    // Step 3: RLE (optimized for post-BWT data)
    let rle_data = rle_after::encode(&mtf_data);

    CompressedData {
        data: rle_data,
        primary_index,
        original_len: data.len(),
    }
}

/// Decompress data using the full pipeline.
pub fn decompress(compressed: &CompressedData) -> Result<Vec<u8>, String> {
    if compressed.original_len == 0 {
        return Ok(Vec::new());
    }

    // Step 1: Inverse RLE
    let mtf_data = rle_after::decode(&compressed.data);

    // Step 2: Inverse MTF
    let bwt_data = mtf::decode(&mtf_data);

    // Step 3: Inverse BWT
    let original = bwt::inverse(&bwt_data, compressed.primary_index)?;

    if original.len() != compressed.original_len {
        return Err(format!(
            "Length mismatch: expected {}, got {}",
            compressed.original_len,
            original.len()
        ));
    }

    Ok(original)
}

/// Compute the compression ratio for the given data.
pub fn compression_ratio(data: &[u8]) -> f64 {
    if data.is_empty() {
        return 1.0;
    }
    let compressed = compress(data);
    data.len() as f64 / compressed.data.len() as f64
}

/// Estimate the effectiveness of each pipeline stage.
#[derive(Debug, Clone)]
pub struct StageAnalysis {
    pub original_size: usize,
    pub bwt_size: usize,
    pub mtf_size: usize,
    pub rle_size: usize,
    pub bwt_ratio: f64,
    pub mtf_ratio: f64,
    pub rle_ratio: f64,
    pub total_ratio: f64,
}

/// Analyze the effectiveness of each pipeline stage.
pub fn analyze_pipeline(data: &[u8]) -> StageAnalysis {
    let original_size = data.len();
    let (bwt_data, _) = bwt::forward(data);
    let bwt_size = bwt_data.len();
    let mtf_data = mtf::encode(&bwt_data);
    let mtf_size = mtf_data.len();
    let rle_data = rle_after::encode(&mtf_data);
    let rle_size = rle_data.len();

    StageAnalysis {
        original_size,
        bwt_size,
        mtf_size,
        rle_size,
        bwt_ratio: if original_size > 0 {
            bwt_size as f64 / original_size as f64
        } else {
            1.0
        },
        mtf_ratio: if bwt_size > 0 {
            mtf_size as f64 / bwt_size as f64
        } else {
            1.0
        },
        rle_ratio: if mtf_size > 0 {
            rle_size as f64 / mtf_size as f64
        } else {
            1.0
        },
        total_ratio: if original_size > 0 {
            rle_size as f64 / original_size as f64
        } else {
            1.0
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty_roundtrip() {
        let compressed = compress(&[]);
        let decompressed = decompress(&compressed).unwrap();
        assert!(decompressed.is_empty());
    }

    #[test]
    fn test_simple_roundtrip() {
        let data = b"banana";
        let compressed = compress(data);
        let decompressed = decompress(&compressed).unwrap();
        assert_eq!(decompressed, data.to_vec());
    }

    #[test]
    fn test_repetitive_roundtrip() {
        let data = b"aaabbbcccd";
        let compressed = compress(data);
        let decompressed = decompress(&compressed).unwrap();
        assert_eq!(decompressed, data.to_vec());
    }

    #[test]
    fn test_longer_roundtrip() {
        let data = b"the quick brown fox jumps over a lazy dog";
        let compressed = compress(data);
        let decompressed = decompress(&compressed).unwrap();
        assert_eq!(decompressed, data.to_vec());
    }

    #[test]
    fn test_compression_ratio_repetitive() {
        let data = vec![b'a'; 1000];
        let ratio = compression_ratio(&data);
        assert!(ratio > 1.0, "Should compress repetitive data well");
    }

    #[test]
    fn test_pipeline_analysis() {
        let data = b"aaaaaabbbbbb";
        let analysis = analyze_pipeline(data);
        assert_eq!(analysis.original_size, data.len());
        assert!(analysis.total_ratio <= 1.0);
    }

    #[test]
    fn test_single_byte_roundtrip() {
        let data = b"x";
        let compressed = compress(data);
        let decompressed = decompress(&compressed).unwrap();
        assert_eq!(decompressed, data.to_vec());
    }
}
