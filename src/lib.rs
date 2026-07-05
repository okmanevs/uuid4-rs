mod entropy;
pub use entropy::generate_v4;

use std::fmt::Write as _;

pub const HYPHEN_POSITIONS: [usize; 4] = [8, 13, 18, 23];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UuidError {
    BadLength,
    BadHyphen,
    BadHex,
    BadVersion,
    BadVariant,
}

impl std::fmt::Display for UuidError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let message = match self {
            UuidError::BadLength => "expected 36 characters",
            UuidError::BadHyphen => "expected hyphens at 8, 13, 18, 23",
            UuidError::BadHex => "expected hexadecimal digits",
            UuidError::BadVersion => "expected version 4",
            UuidError::BadVariant => "expected RFC 4122 variant",
        };
        f.write_str(message)
    }
}

impl std::error::Error for UuidError {}

pub fn parse(input: &str) -> Result<[u8; 16], UuidError> {
    let bytes = input.as_bytes();
    if bytes.len() != 36 {
        return Err(UuidError::BadLength);
    }
    for &position in &HYPHEN_POSITIONS {
        if bytes[position] != b'-' {
            return Err(UuidError::BadHyphen);
        }
    }
    let mut output = [0u8; 16];
    let mut index = 0usize;
    for (position, &byte) in bytes.iter().enumerate() {
        if HYPHEN_POSITIONS.contains(&position) {
            continue;
        }
        let value = hex_value(byte).ok_or(UuidError::BadHex)?;
        if index % 2 == 0 {
            output[index / 2] = value << 4;
        } else {
            output[index / 2] |= value;
        }
        index += 1;
    }
    Ok(output)
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

pub fn validate(input: &str) -> Result<[u8; 16], UuidError> {
    let bytes = parse(input)?;
    validate_bytes(&bytes)?;
    Ok(bytes)
}

pub fn validate_bytes(bytes: &[u8; 16]) -> Result<(), UuidError> {
    if bytes[6] >> 4 != 4 {
        return Err(UuidError::BadVersion);
    }
    if bytes[8] & 0b1100_0000 != 0b1000_0000 {
        return Err(UuidError::BadVariant);
    }
    Ok(())
}

pub fn format(bytes: &[u8; 16], upper: bool) -> String {
    let mut output = String::with_capacity(36);
    for (index, byte) in bytes.iter().enumerate() {
        if index == 4 || index == 6 || index == 8 || index == 10 {
            output.push('-');
        }
        if upper {
            write!(&mut output, "{byte:02X}").expect("write to string");
        } else {
            write!(&mut output, "{byte:02x}").expect("write to string");
        }
    }
    output
}
