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

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "f47ac10b-58cc-4372-a567-0e02b2c3d479";

    #[test]
    fn parses_and_formats_known_value() {
        let bytes = parse(SAMPLE).expect("parse sample");
        assert_eq!(format(&bytes, false), SAMPLE);
    }

    #[test]
    fn parses_uppercase_input() {
        let bytes = parse("F47AC10B-58CC-4372-A567-0E02B2C3D479").expect("parse uppercase");
        assert_eq!(format(&bytes, true), "F47AC10B-58CC-4372-A567-0E02B2C3D479");
    }

    #[test]
    fn rejects_bad_length() {
        assert_eq!(parse("f47ac10b"), Err(UuidError::BadLength));
    }

    #[test]
    fn rejects_bad_hyphen() {
        assert_eq!(
            parse("f47ac10b_58cc-4372-a567-0e02b2c3d479"),
            Err(UuidError::BadHyphen)
        );
    }

    #[test]
    fn rejects_bad_hex() {
        assert_eq!(
            parse("f47ac10b-58cc-4372-a56z-0e02b2c3d479"),
            Err(UuidError::BadHex)
        );
    }

    #[test]
    fn validates_version_and_variant() {
        assert!(validate(SAMPLE).is_ok());
        assert_eq!(
            validate("f47ac10b-58cc-3372-a567-0e02b2c3d479"),
            Err(UuidError::BadVersion)
        );
        assert_eq!(
            validate("f47ac10b-58cc-4372-7567-0e02b2c3d479"),
            Err(UuidError::BadVariant)
        );
    }

    #[test]
    fn generated_values_are_version_four() {
        for _ in 0..32 {
            let bytes = generate_v4();
            assert_eq!(bytes[6] >> 4, 4);
            assert_eq!(bytes[8] & 0b1100_0000, 0b1000_0000);
            let text = format(&bytes, false);
            assert_eq!(parse(&text).expect("generated value parses"), bytes);
        }
    }
}
