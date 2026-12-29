#[path = "../src/lib.rs"]
mod codec;

use codec::{decode_u64, encode_u64};

#[test]
fn round_trips_byte_boundaries() {
    for value in [127, 128, 16_383, 16_384, 2_097_151, 2_097_152] {
        let bytes = encode_u64(value);
        assert_eq!(decode_u64(&bytes), Ok((value, bytes.len())));
    }
}

#[test]
fn round_trips_large_values() {
    for value in [u64::MAX - 1, u64::MAX] {
        let bytes = encode_u64(value);
        assert_eq!(decode_u64(&bytes), Ok((value, bytes.len())));
    }
}
