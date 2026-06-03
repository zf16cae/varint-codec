#[path = "../src/lib.rs"]
mod codec;

use codec::{decode_all, decode_u64, encode_u64, DecodeError};

#[test]
fn encodes_known_boundaries() {
    assert_eq!(encode_u64(0), vec![0]);
    assert_eq!(encode_u64(1), vec![1]);
    assert_eq!(encode_u64(127), vec![127]);
    assert_eq!(encode_u64(128), vec![128, 1]);
    assert_eq!(encode_u64(300), vec![172, 2]);
}

#[test]
fn encodes_max_value() {
    let bytes = encode_u64(u64::MAX);
    assert_eq!(bytes.len(), 10);
    assert!(bytes[..9].iter().all(|&byte| byte == 0xff));
    assert_eq!(bytes[9], 0x01);
}

#[test]
fn round_trips_values() {
    for value in [0, 1, 2, 127, 128, 255, 300, 16_383, 16_384, 1 << 32, u64::MAX] {
        let bytes = encode_u64(value);
        assert_eq!(decode_u64(&bytes), Ok((value, bytes.len())));
    }
}

#[test]
fn reports_empty_input() {
    assert_eq!(decode_u64(&[]), Err(DecodeError::Empty));
}

#[test]
fn reports_truncated_input() {
    assert_eq!(decode_u64(&[0x80]), Err(DecodeError::Truncated));
    assert_eq!(decode_u64(&[0x80, 0x80, 0x80]), Err(DecodeError::Truncated));
}

#[test]
fn reports_overflow() {
    assert_eq!(decode_u64(&[0xff; 10]), Err(DecodeError::Overflow));
    let mut bytes = vec![0xff; 9];
    bytes.push(0x02);
    assert_eq!(decode_u64(&bytes), Err(DecodeError::Overflow));
}

#[test]
fn decodes_consecutive_values() {
    let bytes = [0xac, 0x02, 0x00, 0x7f];
    assert_eq!(decode_all(&bytes), Ok(vec![300, 0, 127]));
}

#[test]
fn decodes_one_value_and_reports_consumed_bytes() {
    let bytes = [0xac, 0x02, 0xff];
    assert_eq!(decode_u64(&bytes), Ok((300, 2)));
}

#[test]
fn decode_all_reports_truncated_tail() {
    let bytes = [0x00, 0x80];
    assert_eq!(decode_all(&bytes), Err(DecodeError::Truncated));
}
