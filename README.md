# bwt-compress

A pure-Rust library implementing the Burrows-Wheeler Transform and related algorithms for data compression.

## Features

- **Suffix array construction** — Efficient suffix array building for BWT
- **BWT forward/inverse** — Complete Burrows-Wheeler Transform with lossless inversion
- **Move-to-front transform** — MTF encoding/decoding to exploit locality
- **RLE after BWT** — Run-length encoding applied post-BWT for better compression
- **Full pipeline** — Complete compression/decompression pipeline combining all stages

## Usage

```rust
use bwt_compress::{bwt, pipeline};

let data = b"banana";
let (bwt_data, primary_index) = bwt::forward(data);
let recovered = bwt::inverse(&bwt_data, primary_index).unwrap();
assert_eq!(recovered, data.to_vec());
```

## Modules

- `suffix` — Suffix array construction
- `bwt` — Burrows-Wheeler Transform forward and inverse
- `mtf` — Move-to-front transform
- `rle_after` — Run-length encoding optimized for post-BWT data
- `pipeline` — Full compression pipeline

## License

MIT
