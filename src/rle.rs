//! Run-length encoding.
//!
//! Compresses sequences by replacing runs of identical values with (value, count) pairs.

/// Encode using run-length encoding.
///
/// Each run becomes three bytes: value, count_high, count_low. A single byte has
/// count 0. Data without runs grows three times.
///
/// [`compress`](crate::compress) does not use this format.
pub fn rle_encode(data: &[u8]) -> Vec<u8> {
    if data.is_empty() {
        return vec![];
    }

    let mut result = Vec::new();
    let mut i = 0;

    while i < data.len() {
        let val = data[i];
        let mut count = 1usize;
        while i + count < data.len() && data[i + count] == val && count < 65535 {
            count += 1;
        }

        if count == 1 {
            result.push(val);
            result.push(0); // count_high = 0 means single occurrence
            result.push(0);
        } else {
            result.push(val);
            result.push((count >> 8) as u8);
            result.push((count & 0xFF) as u8);
        }
        i += count;
    }

    result
}

/// Decode run-length encoded data.
pub fn rle_decode(data: &[u8]) -> Vec<u8> {
    if data.is_empty() {
        return vec![];
    }

    let mut result = Vec::new();
    let mut i = 0;

    while i + 2 < data.len() {
        let val = data[i];
        let count = ((data[i + 1] as usize) << 8) | data[i + 2] as usize;
        let count = if count == 0 { 1 } else { count };
        for _ in 0..count {
            result.push(val);
        }
        i += 3;
    }

    result
}
