#[path = "lib.rs"]
mod codec;

use std::env;
use std::process::ExitCode;

fn usage() -> String {
    "usage: varint encode <u64> | varint decode <byte>...".to_string()
}

fn parse_u64(token: &str) -> Result<u64, String> {
    token
        .parse::<u64>()
        .map_err(|_| format!("invalid u64: {token}"))
}

fn parse_byte(token: &str) -> Result<u8, String> {
    let (digits, radix) = if let Some(rest) = token
        .strip_prefix("0x")
        .or_else(|| token.strip_prefix("0X"))
    {
        (rest, 16)
    } else {
        (token, 10)
    };
    u8::from_str_radix(digits, radix).map_err(|_| format!("invalid byte: {token}"))
}

fn format_bytes(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(u8::to_string)
        .collect::<Vec<_>>()
        .join(" ")
}

fn format_values(values: &[u64]) -> String {
    values
        .iter()
        .map(u64::to_string)
        .collect::<Vec<_>>()
        .join(" ")
}

fn run(args: Vec<String>) -> Result<String, String> {
    let (command, rest) = args.split_first().ok_or_else(usage)?;
    match command.as_str() {
        "encode" => {
            let token = rest.first().ok_or_else(usage)?;
            let value = parse_u64(token)?;
            Ok(format_bytes(&codec::encode_u64(value)))
        }
        "decode" => {
            if rest.is_empty() {
                return Err("decode needs at least one byte".to_string());
            }
            let bytes = rest
                .iter()
                .map(|token| parse_byte(token))
                .collect::<Result<Vec<_>, _>>()?;
            let values = codec::decode_all(&bytes).map_err(|error| error.to_string())?;
            Ok(format_values(&values))
        }
        _ => Err(usage()),
    }
}

fn main() -> ExitCode {
    match run(env::args().skip(1).collect()) {
        Ok(output) => {
            println!("{output}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::from(2)
        }
    }
}
