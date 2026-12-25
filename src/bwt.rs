//! Burrows-Wheeler Transform.
//!
//! Forward and inverse BWT over the sorted rotations of the input.

use crate::suffix::sort_rotations;

/// Compute the BWT of the input data.
///
/// Returns (transformed_data, original_index).
pub fn bwt_transform(data: &[u8]) -> (Vec<u8>, usize) {
    if data.is_empty() {
        return (vec![], 0);
    }

    let n = data.len();
    // Rotations, not suffixes: without an end marker the two orders differ,
    // and only the rotation order can be inverted.
    let order = sort_rotations(data);

    // Find the index of the original string in the sorted rotation list
    let mut orig_idx = 0;
    for (i, &start) in order.iter().enumerate() {
        if start == 0 {
            orig_idx = i;
            break;
        }
    }

    // The BWT is the last column of the sorted rotation matrix
    let bwt: Vec<u8> = order.iter().map(|&i| data[(i + n - 1) % n]).collect();

    (bwt, orig_idx)
}

/// Inverse BWT: recover original data from transformed data and original index.
///
/// Returns an empty vector if `orig_idx` is out of range.
pub fn bwt_inverse(transformed: &[u8], orig_idx: usize) -> Vec<u8> {
    if orig_idx >= transformed.len() {
        return vec![];
    }

    let n = transformed.len();

    // Count occurrences of each byte
    let mut count = [0usize; 256];
    for &b in transformed {
        count[b as usize] += 1;
    }

    // Cumulative counts (first occurrence of each byte in first column)
    let mut first_occurrence = [0usize; 256];
    let mut sum = 0;
    for (first, c) in first_occurrence.iter_mut().zip(count) {
        *first = sum;
        sum += c;
    }

    // Build LF-mapping: for each position in last column, find position in first column
    let mut occ_count = [0usize; 256];
    let lf: Vec<usize> = transformed
        .iter()
        .map(|&b| {
            let b = b as usize;
            occ_count[b] += 1;
            first_occurrence[b] + occ_count[b] - 1
        })
        .collect();

    // Reconstruct by following LF-mapping from orig_idx
    let mut result = vec![0u8; n];
    let mut idx = orig_idx;
    for i in (0..n).rev() {
        result[i] = transformed[idx];
        idx = lf[idx];
    }

    result
}
