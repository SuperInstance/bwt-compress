//! # bwt-compress
//!
//! Burrows-Wheeler Transform based compression in pure Rust.
//!
//! Provides suffix array construction, BWT, move-to-front encoding,
//! run-length encoding, and a complete compression pipeline.

#![forbid(unsafe_code)]
pub mod bwt;
pub mod mtf;
pub mod pipeline;
pub mod rle;
pub mod suffix;

pub use bwt::{bwt_inverse, bwt_transform};
pub use mtf::{mtf_decode, mtf_encode};
pub use pipeline::{compress, decompress, try_decompress, Corrupt};
pub use rle::{rle_decode, rle_encode};
pub use suffix::build_suffix_array;

#[cfg(test)]
mod tests {
    use super::*;

    // === BWT tests ===
    #[test]
    fn test_bwt_banana() {
        let input = b"banana";
        let (_, idx) = bwt_transform(input);
        assert_eq!(idx, 3); // Known index for "banana"
    }

    #[test]
    fn test_bwt_roundtrip() {
        let input = b"hello world!";
        let (transformed, idx) = bwt_transform(input);
        let restored = bwt_inverse(&transformed, idx);
        assert_eq!(&restored[..], input);
    }

    #[test]
    fn test_bwt_empty() {
        let input: &[u8] = b"";
        let (transformed, _) = bwt_transform(input);
        assert!(transformed.is_empty());
    }

    #[test]
    fn test_bwt_single_char() {
        let input = b"a";
        let (transformed, idx) = bwt_transform(input);
        assert_eq!(transformed, b"a");
        let restored = bwt_inverse(&transformed, idx);
        assert_eq!(&restored[..], b"a");
    }

    #[test]
    fn test_bwt_repeated() {
        let input = b"aaaaaaa";
        let (transformed, idx) = bwt_transform(input);
        assert_eq!(transformed, b"aaaaaaa");
        let restored = bwt_inverse(&transformed, idx);
        assert_eq!(&restored[..], input);
    }

    // === Suffix array tests ===
    #[test]
    fn test_suffix_array_banana() {
        let sa = build_suffix_array(b"banana");
        // Sorted rotations of "banana$" would give known suffix array
        assert_eq!(sa.len(), 6);
    }

    #[test]
    fn test_suffix_array_sorted() {
        let input = b"abcabc";
        let sa = build_suffix_array(input);
        // Verify suffixes are sorted
        for i in 1..sa.len() {
            assert!(input[sa[i - 1]..] <= input[sa[i]..]);
        }
    }

    #[test]
    fn test_suffix_array_single() {
        let sa = build_suffix_array(b"x");
        assert_eq!(sa, vec![0]);
    }

    // === MTF tests ===
    #[test]
    fn test_mtf_encode_decode() {
        let input = vec![3, 0, 1, 4, 2];
        let encoded = mtf_encode(&input);
        let decoded = mtf_decode(&encoded);
        assert_eq!(decoded, input);
    }

    #[test]
    fn test_mtf_empty() {
        assert!(mtf_encode(&[]).is_empty());
        assert!(mtf_decode(&[]).is_empty());
    }

    #[test]
    fn test_mtf_repeated() {
        let input = vec![5, 5, 5, 5];
        let encoded = mtf_encode(&input);
        // After first 5, subsequent 5s should encode as 0
        assert_eq!(encoded[0], 5);
        assert_eq!(encoded[1], 0);
        assert_eq!(encoded[2], 0);
        let decoded = mtf_decode(&encoded);
        assert_eq!(decoded, input);
    }

    #[test]
    fn test_mtf_small_alphabet() {
        let input = vec![0, 1, 0, 1, 0, 1];
        let encoded = mtf_encode(&input);
        let decoded = mtf_decode(&encoded);
        assert_eq!(decoded, input);
    }

    // === RLE tests ===
    #[test]
    fn test_rle_encode_decode() {
        let input = vec![1, 1, 1, 2, 2, 3];
        let encoded = rle_encode(&input);
        let decoded = rle_decode(&encoded);
        assert_eq!(decoded, input);
    }

    #[test]
    fn test_rle_empty() {
        let encoded = rle_encode(&[]);
        assert!(encoded.is_empty());
        let decoded = rle_decode(&[]);
        assert!(decoded.is_empty());
    }

    #[test]
    fn test_rle_no_runs() {
        let input = vec![1, 2, 3, 4, 5];
        let encoded = rle_encode(&input);
        let decoded = rle_decode(&encoded);
        assert_eq!(decoded, input);
    }

    #[test]
    fn test_rle_long_run() {
        let input = vec![7; 300];
        let encoded = rle_encode(&input);
        assert!(encoded.len() < input.len()); // Should compress significantly
        let decoded = rle_decode(&encoded);
        assert_eq!(decoded, input);
    }

    // === Pipeline tests ===
    #[test]
    fn test_pipeline_roundtrip() {
        let input = b"the quick brown fox jumps over the lazy dog";
        let compressed = compress(input);
        let decompressed = decompress(&compressed);
        assert_eq!(&decompressed[..], input);
    }

    #[test]
    fn test_pipeline_repetitive() {
        let input = b"aaaaaaaaaaabbbbbbbbbbccccccccccddddddddddeeeeeeeeee";
        let compressed = compress(input);
        assert!(compressed.len() < input.len());
        let decompressed = decompress(&compressed);
        assert_eq!(&decompressed[..], input);
    }

    #[test]
    fn test_pipeline_empty() {
        let compressed = compress(b"");
        assert!(compressed.is_empty() || decompress(&compressed) == b"");
    }
}
