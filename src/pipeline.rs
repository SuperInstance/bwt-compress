//! BWT-based compression pipeline.
//!
//! Combines BWT, move-to-front, and RLE for a complete compression chain.

use crate::bwt::{bwt_transform, bwt_inverse};
use crate::mtf::{mtf_encode, mtf_decode};
use crate::rle::{rle_encode, rle_decode};

/// Compress data using the BWT → MTF → RLE pipeline.
///
/// Returns compressed bytes with a header containing the BWT original index.
pub fn compress(data: &[u8]) -> Vec<u8> {
    if data.is_empty() {
        return vec![];
    }

    // Step 1: BWT
    let (bwt_data, orig_idx) = bwt_transform(data);

    // Step 2: Move-to-front
    let mtf_data = mtf_encode(&bwt_data);

    // Step 3: RLE
    let rle_data = rle_encode(&mtf_data);

    // Pack: [idx_high, idx_low, ...compressed_data]
    let mut result = Vec::with_capacity(2 + rle_data.len());
    result.push((orig_idx >> 8) as u8);
    result.push((orig_idx & 0xFF) as u8);
    result.extend_from_slice(&rle_data);

    result
}

/// Decompress data compressed by the BWT pipeline.
pub fn decompress(data: &[u8]) -> Vec<u8> {
    if data.len() < 2 {
        return vec![];
    }

    // Extract BWT index
    let orig_idx = ((data[0] as usize) << 8) | data[1] as usize;

    // Step 1: Inverse RLE
    let rle_decoded = rle_decode(&data[2..]);

    // Step 2: Inverse MTF
    let mtf_decoded = mtf_decode(&rle_decoded);

    // Step 3: Inverse BWT
    bwt_inverse(&mtf_decoded, orig_idx)
}
