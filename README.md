# varint-codec

Unsigned LEB128 varint encoder and decoder for `u64` values, with a small command-line front end.

Run `cargo run -- encode 300` to print `172 2`. Decode the same bytes with `cargo run -- decode 172 2`.

Byte arguments may be decimal or `0x`-prefixed hexadecimal, so `cargo run -- decode 0xac 0x02` also prints `300`. The codec accepts values up to `u64::MAX` and rejects empty, truncated, or overflowing byte sequences.

The decoder reports `Empty`, `Truncated`, and `Overflow` errors through `DecodeError`. The library exposes `encode_u64`, `decode_u64`, and `decode_all`.

Tests: `cargo test`.
