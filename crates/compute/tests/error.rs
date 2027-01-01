use compute::{Error, Shape, SizeId, ir::ValueId, store::Digest};

// [compute::Error.1]
#[test]
fn shape_mismatch_display() {
    let err = Error::ShapeMismatch {
        expected: Shape(vec![]),
        found: Shape(vec![]),
    };
    assert_eq!(err.to_string(), "shape mismatch");
}

// [compute::Error.1]
#[test]
fn data_length_display() {
    let err = Error::DataLength {
        expected: 10,
        found: 5,
    };
    assert_eq!(err.to_string(), "expected 10 elements, found 5");
}

// [compute::Error.1]
#[test]
fn data_length_display_zero() {
    let err = Error::DataLength {
        expected: 0,
        found: 1,
    };
    assert_eq!(err.to_string(), "expected 0 elements, found 1");
}

// [compute::Error.1]
#[test]
fn foreign_buffer_display() {
    let err = Error::ForeignBuffer;
    assert_eq!(err.to_string(), "buffer belongs to another graph");
}

// [compute::Error.2]
#[test]
fn not_input_display() {
    let err = Error::NotInput(ValueId(3));
    assert_eq!(err.to_string(), "value 3 is not an input");
}

// [compute::Error.2]
#[test]
fn not_input_display_zero() {
    let err = Error::NotInput(ValueId(0));
    assert_eq!(err.to_string(), "value 0 is not an input");
}

// [compute::Error.2]
#[test]
fn missing_feed_display() {
    let err = Error::MissingFeed(ValueId(7));
    assert_eq!(err.to_string(), "input 7 was not fed");
}

// [compute::Error.2]
#[test]
fn missing_feed_display_large() {
    let err = Error::MissingFeed(ValueId(999));
    assert_eq!(err.to_string(), "input 999 was not fed");
}

// [compute::Error.2]
#[test]
fn missing_size_display() {
    let err = Error::MissingSize(SizeId(2));
    assert_eq!(err.to_string(), "size 2 is missing");
}

// [compute::Error.2]
#[test]
fn missing_size_display_zero() {
    let err = Error::MissingSize(SizeId(0));
    assert_eq!(err.to_string(), "size 0 is missing");
}

// [compute::Error.2]
#[test]
fn size_out_of_range_display() {
    let err = Error::SizeOutOfRange {
        size: SizeId(4),
        value: 100,
    };
    assert_eq!(err.to_string(), "size 4 cannot be 100");
}

// [compute::Error.2]
#[test]
fn size_out_of_range_display_zero_value() {
    let err = Error::SizeOutOfRange {
        size: SizeId(1),
        value: 0,
    };
    assert_eq!(err.to_string(), "size 1 cannot be 0");
}

// [compute::Error.3]
#[test]
fn missing_constant_display_all_zeros() {
    let digest = Digest([0u8; 32]);
    let err = Error::MissingConstant(digest);
    let expected = format!("constant {} is not in the store", "0".repeat(64));
    assert_eq!(err.to_string(), expected);
}

// [compute::Error.3]
#[test]
fn missing_constant_display_hex_lower_case() {
    let mut bytes = [0u8; 32];
    bytes[0] = 0xab;
    bytes[1] = 0xcd;
    bytes[30] = 0xef;
    bytes[31] = 0x12;
    let digest = Digest(bytes);
    let err = Error::MissingConstant(digest);
    let hex: String = bytes.iter().map(|b| format!("{:02x}", b)).collect();
    assert_eq!(
        err.to_string(),
        format!("constant {} is not in the store", hex)
    );
}

// [compute::Error.3] — verify the hex is exactly 64 characters
#[test]
fn missing_constant_display_hex_length() {
    let bytes = [0xffu8; 32];
    let digest = Digest(bytes);
    let err = Error::MissingConstant(digest);
    let s = err.to_string();
    // Format: "constant <64 hex chars> is not in the store"
    assert!(s.starts_with("constant "));
    assert!(s.ends_with(" is not in the store"));
    let hex_part = &s["constant ".len()..s.len() - " is not in the store".len()];
    assert_eq!(hex_part.len(), 64);
    assert!(
        hex_part
            .chars()
            .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c))
    );
}

// [compute::Error.4]
#[test]
fn malformed_display() {
    let err = Error::Malformed { step: 5 };
    assert_eq!(err.to_string(), "step 5 is malformed");
}

// [compute::Error.4]
#[test]
fn malformed_display_zero() {
    let err = Error::Malformed { step: 0 };
    assert_eq!(err.to_string(), "step 0 is malformed");
}
