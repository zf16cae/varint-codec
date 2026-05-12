//! Unsigned LEB128 varint encoding and decoding for `u64` values.

use std::fmt;

/// Maximum number of bytes needed to encode a `u64` varint.
pub const MAX_VARINT_BYTES: usize = 10;

/// Error returned when a byte sequence is not a complete varint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    /// The input slice was empty.
    Empty,
    /// The input ended before a terminating byte.
    Truncated,
    /// The value does not fit in a `u64`.
    Overflow,
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DecodeError::Empty => write!(f, "empty input"),
            DecodeError::Truncated => write!(f, "truncated varint"),
            DecodeError::Overflow => write!(f, "varint overflows u64"),
        }
    }
}

impl std::error::Error for DecodeError {}

/// Append the unsigned LEB128 encoding of `value` to `out`.
pub fn encode_into(mut value: u64, out: &mut Vec<u8>) {
    loop {
        let mut byte = (value & 0x7f) as u8;
        value >>= 7;
        if value != 0 {
            byte |= 0x80;
        }
        out.push(byte);
        if value == 0 {
            break;
        }
    }
}

/// Return the unsigned LEB128 encoding of `value`.
pub fn encode_u64(value: u64) -> Vec<u8> {
    let mut out = Vec::with_capacity(MAX_VARINT_BYTES);
    encode_into(value, &mut out);
    out
}

/// Decode one varint from the start of `input`.
///
/// Returns the value and the number of bytes consumed. The decoder accepts
/// non-canonical encodings but rejects values that do not fit in a `u64`.
pub fn decode_u64(input: &[u8]) -> Result<(u64, usize), DecodeError> {
    if input.is_empty() {
        return Err(DecodeError::Empty);
    }

    let mut value = 0u64;
    let mut shift = 0u32;

    for (index, &byte) in input.iter().enumerate() {
        if index >= MAX_VARINT_BYTES {
            return Err(DecodeError::Overflow);
        }

        let payload = u64::from(byte & 0x7f);
        if shift == 63 && payload > 1 {
            return Err(DecodeError::Overflow);
        }
        value |= payload << shift;

        if byte & 0x80 == 0 {
            return Ok((value, index + 1));
        }
        shift += 7;
    }

    Err(DecodeError::Truncated)
}

/// Decode a buffer containing one or more consecutive varints.
pub fn decode_all(mut input: &[u8]) -> Result<Vec<u64>, DecodeError> {
    let mut values = Vec::new();
    while !input.is_empty() {
        let (value, used) = decode_u64(input)?;
        values.push(value);
        input = &input[used..];
    }
    Ok(values)
}
