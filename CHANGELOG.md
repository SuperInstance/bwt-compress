# Changelog

## 0.2.0

Data written by 0.1.0 cannot be read by 0.2.0, and the other way round.

Fixed:
- `bwt_transform` sorted suffixes, not rotations, so `bwt_inverse` and `decompress` returned wrong bytes for many inputs.
- The BWT index was stored in 16 bits and lost for inputs over 65536 bytes.
- `bwt_inverse` panicked on an index out of range, and `decompress` on damaged data.
- The pipeline made most data about three times larger.

Changed:
- New pipeline format with a length, a CRC-32 and a shorter run coding.
- `compress` of an empty input gives a 12-byte header, not an empty vector.

Added:
- `try_decompress` and `Corrupt`.
