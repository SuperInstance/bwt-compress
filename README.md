# bwt-compress

Burrows-Wheeler Transform based compression pipeline in pure Rust with no external dependencies.

## Features

- **Suffix array construction**: O(n log²n) suffix array builder, by prefix doubling
- **BWT forward/inverse**: Burrows-Wheeler Transform over sorted rotations, inverted with LF-mapping
- **Move-to-front encoding**: Improves compressibility after BWT
- **Run-length encoding**: `rle_encode` writes three bytes per run, so it only helps with long runs
- **Compression pipeline**: Complete BWT → MTF → run-length chain, with a checksum

## Usage

```rust
use bwt_compress::*;

// Compress and decompress
let input = b"the quick brown fox jumps over the lazy dog";
let compressed = compress(input);
let decompressed = decompress(&compressed);
assert_eq!(&decompressed[..], input);

// Damaged data is an error
assert!(try_decompress(&compressed[1..]).is_err());

// Individual transforms
let (bwt_data, idx) = bwt_transform(b"banana");
let restored = bwt_inverse(&bwt_data, idx);
assert_eq!(&restored[..], b"banana");
```

## How well it compresses

There is no entropy coder after the run-length step. Only long repeats shrink.

| Input | Bytes in | Bytes out |
|---|---|---|
| "the quick brown fox jumps over the lazy dog" | 43 | 56 |
| `src/lib.rs` as it was for 0.2.0 | 5051 | 2319 |
| "hello world\n" 1000 times | 12000 | 226 |
| 100000 zero bytes | 100000 | 1552 |

The output is at most 13 bytes plus 1 in 128 longer than the input. The CRC-32 catches accidents, not someone who means harm.

## License

MIT
