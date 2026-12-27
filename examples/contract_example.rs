// Compile-verified copy of the CONTRACT.md example.
fn main() {
    use bwt_compress::{compress, try_decompress};
    let data = b"banana banana banana";
    let packed = compress(data);
    assert_eq!(try_decompress(&packed).unwrap(), data);
}
