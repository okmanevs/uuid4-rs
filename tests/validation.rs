use uuid4_core::{format, parse, validate, UuidError};

#[test]
fn validates_known_v4() {
    let text = "f47ac10b-58cc-4372-a567-0e02b2c3d479";
    let bytes = validate(text).expect("valid v4");
    assert_eq!(format(&bytes, false), text);
}

#[test]
fn rejects_non_v4_versions() {
    let text = "f47ac10b-58cc-3372-a567-0e02b2c3d479";
    assert_eq!(validate(text), Err(UuidError::BadVersion));
}

#[test]
fn rejects_non_rfc_variant() {
    let text = "f47ac10b-58cc-4372-7567-0e02b2c3d479";
    assert_eq!(validate(text), Err(UuidError::BadVariant));
}

#[test]
fn parse_ignores_case() {
    let bytes = parse("F47AC10B-58CC-4372-A567-0E02B2C3D479").expect("parse");
    assert_eq!(format(&bytes, true), "F47AC10B-58CC-4372-A567-0E02B2C3D479");
}
