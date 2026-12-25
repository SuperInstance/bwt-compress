//! BWT-based compression pipeline.
//!
//! Combines BWT, move-to-front and run-length coding.
//!
//! Output layout, numbers big-endian: original length (4 bytes), CRC-32 of
//! everything else (4 bytes), BWT index (4 bytes), then tokens. A token byte
//! `c < 128` is followed by `c + 1` literal bytes. `c >= 128` is followed by
//! one byte that stands for `c - 125` copies (3 to 130).

use std::fmt;

use crate::bwt::{bwt_inverse, bwt_transform};
use crate::mtf::{mtf_decode, mtf_encode};

const HEADER: usize = 12;

/// The data is damaged, truncated or not made by [`compress`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Corrupt;

impl fmt::Display for Corrupt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "compressed data is damaged")
    }
}

impl std::error::Error for Corrupt {}

/// CRC-32 of the stream, leaving out the four bytes that hold it.
fn crc32(stream: &[u8]) -> u32 {
    !stream[..4]
        .iter()
        .chain(&stream[8..])
        .fold(!0u32, |mut crc, &b| {
            crc ^= u32::from(b);
            for _ in 0..8 {
                crc = (crc >> 1) ^ (0xEDB8_8320 & 0u32.wrapping_sub(crc & 1));
            }
            crc
        })
}

fn pack_runs(data: &[u8], out: &mut Vec<u8>) {
    let mut literals = 0; // Start of the bytes not yet written.
    let mut i = 0;
    let flush = |out: &mut Vec<u8>, bytes: &[u8]| {
        for chunk in bytes.chunks(128) {
            out.push((chunk.len() - 1) as u8);
            out.extend_from_slice(chunk);
        }
    };
    while i < data.len() {
        let run = data[i..]
            .iter()
            .take(130)
            .take_while(|&&b| b == data[i])
            .count();
        if run >= 3 {
            flush(out, &data[literals..i]);
            out.extend_from_slice(&[(run + 125) as u8, data[i]]);
            literals = i + run;
        }
        i += run;
    }
    flush(out, &data[literals..]);
}

fn unpack_runs(mut tokens: &[u8], len: usize) -> Result<Vec<u8>, Corrupt> {
    // Two token bytes give at most 130 bytes.
    if len > tokens.len().saturating_mul(65) {
        return Err(Corrupt);
    }
    let mut out = Vec::new();
    while let Some((&c, rest)) = tokens.split_first() {
        let c = usize::from(c);
        if c < 128 {
            out.extend_from_slice(rest.get(..=c).ok_or(Corrupt)?);
            tokens = &rest[c + 1..];
        } else {
            let &byte = rest.first().ok_or(Corrupt)?;
            out.resize(out.len() + c - 125, byte);
            tokens = &rest[1..];
        }
        if out.len() > len {
            return Err(Corrupt);
        }
    }
    if out.len() == len {
        Ok(out)
    } else {
        Err(Corrupt)
    }
}

/// Compress data using the BWT → MTF → run-length pipeline.
///
/// There is no entropy coder, so only data with long repeats gets smaller.
/// The output is never more than 13 bytes plus 1 in 128 longer than the input.
///
/// # Panics
///
/// If `data` is longer than `u32::MAX` bytes.
pub fn compress(data: &[u8]) -> Vec<u8> {
    let len = u32::try_from(data.len()).expect("input longer than u32::MAX bytes");
    let (bwt_data, orig_idx) = bwt_transform(data);

    let mut result = Vec::new();
    result.extend_from_slice(&len.to_be_bytes());
    result.extend_from_slice(&[0; 4]);
    result.extend_from_slice(&(orig_idx as u32).to_be_bytes());
    pack_runs(&mtf_encode(&bwt_data), &mut result);

    let crc = crc32(&result);
    result[4..8].copy_from_slice(&crc.to_be_bytes());
    result
}

/// Decompress data compressed by the BWT pipeline.
///
/// Returns an empty vector for damaged data. Use [`try_decompress`] to tell
/// that apart from an empty input.
pub fn decompress(data: &[u8]) -> Vec<u8> {
    try_decompress(data).unwrap_or_default()
}

/// Decompress, reporting damaged input as an error.
///
/// The output is never more than 65 times the size of the input.
pub fn try_decompress(data: &[u8]) -> Result<Vec<u8>, Corrupt> {
    if data.len() < HEADER {
        return Err(Corrupt);
    }
    let word = |at: usize| u32::from_be_bytes([data[at], data[at + 1], data[at + 2], data[at + 3]]);
    let (len, crc, orig_idx) = (word(0) as usize, word(4), word(8) as usize);
    if crc != crc32(data) || (orig_idx != 0 && orig_idx >= len) {
        return Err(Corrupt);
    }
    let mtf_data = unpack_runs(&data[HEADER..], len)?;
    Ok(bwt_inverse(&mtf_decode(&mtf_data), orig_idx))
}
