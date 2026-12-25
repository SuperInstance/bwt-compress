//! Checks against slow, obvious versions of the same thing.

use bwt_compress::*;

struct Rng(u64);
impl Rng {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
}

/// Every input up to length 8 over three letters, then random ones.
fn inputs() -> Vec<Vec<u8>> {
    let mut all = vec![vec![]];
    for len in 1..=8u32 {
        for mut x in 0..3u32.pow(len) {
            all.push(
                (0..len)
                    .map(|_| {
                        let c = b'a' + (x % 3) as u8;
                        x /= 3;
                        c
                    })
                    .collect(),
            );
        }
    }
    let mut r = Rng(1);
    for _ in 0..2000 {
        let spread = 1 + r.below(256);
        all.push((0..r.below(200)).map(|_| r.below(spread) as u8).collect());
    }
    all
}

/// All 256 values, one byte, equal bytes, and lengths past 16 bits.
fn big_inputs() -> Vec<Vec<u8>> {
    let mut r = Rng(2);
    vec![
        (0..=255).collect(),
        vec![0],
        vec![255; 70_000],
        (0..70_000).map(|_| r.below(256) as u8).collect(),
        b"abcab".iter().copied().cycle().take(65_537).collect(),
    ]
}

#[test]
fn suffix_array_matches_sorting() {
    for data in inputs() {
        let mut want: Vec<usize> = (0..data.len()).collect();
        want.sort_by_key(|&i| &data[i..]);
        assert_eq!(build_suffix_array(&data), want, "{data:?}");
    }
}

#[test]
fn bwt_matches_sorted_rotations_and_inverts() {
    for data in inputs() {
        let mut rotations: Vec<Vec<u8>> = (0..data.len())
            .map(|i| [&data[i..], &data[..i]].concat())
            .collect();
        rotations.sort();
        let last: Vec<u8> = rotations.iter().map(|r| r[r.len() - 1]).collect();
        let (got, index) = bwt_transform(&data);
        assert_eq!(got, last, "{data:?}");
        if !data.is_empty() {
            assert_eq!(rotations[index], data);
        }
        assert_eq!(bwt_inverse(&got, index), data);
    }
}

#[test]
fn bwt_inverse_with_a_bad_index_does_not_panic() {
    assert!(bwt_inverse(b"abc", 3).is_empty());
    assert!(bwt_inverse(b"abc", usize::MAX).is_empty());
}

#[test]
fn mtf_and_rle_invert() {
    for data in inputs().into_iter().chain(big_inputs()) {
        assert_eq!(mtf_decode(&mtf_encode(&data)), data);
        assert_eq!(rle_decode(&rle_encode(&data)), data);
    }
}

#[test]
fn pipeline_round_trips() {
    for data in inputs().into_iter().chain(big_inputs()) {
        let packed = compress(&data);
        assert!(decompress(&packed) == data, "len {}", data.len());
        // 12 bytes of header and at most one extra byte in 128.
        assert!(packed.len() <= data.len() + data.len() / 128 + 13);
    }
}

#[test]
fn pipeline_never_panics_on_damage() {
    let mut r = Rng(3);
    for _ in 0..20_000 {
        let data: Vec<u8> = (0..r.below(30)).map(|_| r.below(256) as u8).collect();
        decompress(&data);
    }
}

#[test]
fn every_one_bit_flip_and_truncation_is_an_error() {
    for data in [&b""[..], b"a", b"banana banana banana", &[7u8; 500]] {
        let good = compress(data);
        assert_eq!(try_decompress(&good).as_deref(), Ok(data));
        for i in 0..good.len() * 8 {
            let mut bad = good.clone();
            bad[i / 8] ^= 1 << (i % 8);
            assert!(try_decompress(&bad).is_err(), "bit {i} of {data:?}");
        }
        for cut in 0..good.len() {
            assert!(try_decompress(&good[..cut]).is_err());
        }
    }
}

#[test]
fn hostile_header_with_a_right_checksum_is_refused() {
    // Claims 4 GiB. The CRC is computed the way the format defines it.
    let mut bad = vec![0xFF, 0xFF, 0xFF, 0xFF, 0, 0, 0, 0, 0, 0, 0, 0, 0xFF, 0];
    let mut crc = !0u32;
    for &b in bad[..4].iter().chain(&bad[8..]) {
        crc ^= u32::from(b);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xEDB8_8320 & 0u32.wrapping_sub(crc & 1));
        }
    }
    bad[4..8].copy_from_slice(&(!crc).to_be_bytes());
    assert_eq!(try_decompress(&bad), Err(Corrupt));
}
