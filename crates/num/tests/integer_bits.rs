use num::Integer;

// [num::Integer::extract_bits.1]
#[test]
fn extract_bits_moves_bits_to_lsb() {
    // 0b10110100 = 180; bits 2..6 are (bit5,bit4,bit3,bit2) = (1,1,0,1) -> 0b1101 = 13
    assert_eq!(0b10110100u8.extract_bits(2, 4), 13u8);
    // bits 0..4: (bit3,bit2,bit1,bit0) = (0,1,0,0) -> 0b0100 = 4
    assert_eq!(0b10110100u8.extract_bits(0, 4), 4u8);
    // bits 4..8: (bit7,bit6,bit5,bit4) = (1,0,1,1) -> 0b1011 = 11
    assert_eq!(0b10110100u8.extract_bits(4, 4), 11u8);
    // bits 8..16 of 0x0000_FF00 -> 0xFF
    assert_eq!(0x0000_FF00u32.extract_bits(8, 8), 0xFFu32);
}

// [num::Integer::extract_bits.1]
#[test]
fn extract_bits_single_bit() {
    assert_eq!(0b00001000u32.extract_bits(3, 1), 1u32);
    assert_eq!(0b00000100u32.extract_bits(3, 1), 0u32);
}

// [num::Integer::extract_bits.2]
#[test]
fn extract_bits_signed_sign_extends_on_msb_one() {
    // 0b01111100i8 = 124; bits 2..6 = 0b1111; MSB (bit3 of 4-bit) = 1 -> sign-extend -> -1i8
    assert_eq!(0b01111100i8.extract_bits(2, 4), -1i8);
    // 0x0000_8000i32; bits 8..16 = 0x80 = 0b10000000; MSB=1 -> sign-extend -> -128i32
    assert_eq!(0x0000_8000i32.extract_bits(8, 8), -128i32);
}

// [num::Integer::extract_bits.2]
#[test]
fn extract_bits_signed_no_extension_on_msb_zero() {
    // 0b00001100i8 = 12; bits 2..6 = 0b0011; MSB = 0 -> result = 3i8 (positive)
    assert_eq!(0b00001100i8.extract_bits(2, 4), 3i8);
    // 0x0000_7F00i32; bits 8..16 = 0x7F; MSB=0 -> 127i32
    assert_eq!(0x0000_7F00i32.extract_bits(8, 8), 127i32);
}

// [num::Integer::extract_bits.3]
#[test]
fn extract_bits_unsigned_zero_fills() {
    // 0b10111100u8; bits 2..6 = 0b1111 -> zero-fill to 8 bits -> 0b00001111 = 15u8
    assert_eq!(0b10111100u8.extract_bits(2, 4), 15u8);
    // All-ones u32: extract 8 bits -> zero-filled result = 0xFF
    assert_eq!(0xFFFF_FFFFu32.extract_bits(0, 8), 0xFFu32);
    assert_eq!(0xFFFF_FFFFu32.extract_bits(16, 8), 0xFFu32);
}

// [num::Integer::extract_bits.2]
// [num::Integer::extract_bits.3]
#[test]
fn extract_bits_signed_vs_unsigned_same_bits() {
    // 124u8 and 124i8 have the same bit pattern 0b01111100.
    // Extracting bits 2..6 yields raw 0b1111 (MSB=1).
    // Unsigned: zero-fill -> 15u8; Signed: sign-extend -> -1i8.
    assert_eq!(124u8.extract_bits(2, 4), 15u8);
    assert_eq!(124i8.extract_bits(2, 4), -1i8);
}

// [num::Integer::extract_bits.4]
#[test]
fn extract_bits_count_zero_returns_zero() {
    assert_eq!(0b10101010u8.extract_bits(0, 0), 0u8);
    assert_eq!(0b10101010u8.extract_bits(7, 0), 0u8);
    assert_eq!(0xFFFF_FFFFu32.extract_bits(0, 0), 0u32);
    assert_eq!((-1i8).extract_bits(0, 0), 0i8);
    assert_eq!((-1i32).extract_bits(16, 0), 0i32);
    // offset at BITS with count=0: offset+count == BITS, must not panic and return zero
    assert_eq!(0xFFu8.extract_bits(8, 0), 0u8);
}

// [num::Integer::extract_bits.5]
#[test]
#[should_panic]
fn extract_bits_panics_u8_offset_plus_count_exceeds_bits() {
    // 1 + 8 = 9 > 8 = u8::BITS
    let _ = 0u8.extract_bits(1, 8);
}

// [num::Integer::extract_bits.5]
#[test]
#[should_panic]
fn extract_bits_panics_i8_offset_plus_count_exceeds_bits() {
    // 0 + 9 = 9 > 8 = i8::BITS
    let _ = 0i8.extract_bits(0, 9);
}

// [num::Integer::extract_bits.5]
#[test]
#[should_panic]
fn extract_bits_panics_u32_offset_plus_count_exceeds_bits() {
    // 1 + 32 = 33 > 32 = u32::BITS
    let _ = 0u32.extract_bits(1, 32);
}

// [num::Integer::extract_bits.5]
#[test]
fn extract_bits_no_panic_at_exact_bits_boundary() {
    // offset + count == BITS is NOT greater than BITS, must not panic
    let _ = 0u8.extract_bits(0, 8);
    let _ = 0u8.extract_bits(4, 4);
    let _ = 0i32.extract_bits(0, 32);
}

// [num::Integer::insert_bits.1]
#[test]
fn insert_bits_replaces_target_bits() {
    // Insert 4 LSB of 13 (0b1101) at offset 2 into 0: 0b00110100 = 52
    assert_eq!(0u8.insert_bits(13u8, 2, 4), 52u8);
    // Clear low nibble of 0xFF: bits 0..4 become 0, bits 4..8 remain 1 -> 0b11110000 = 240
    assert_eq!(0xFFu8.insert_bits(0u8, 0, 4), 0b11110000u8);
    // Insert 0xFF into blank u32 at bits 8..16 -> 0x0000_FF00
    assert_eq!(0u32.insert_bits(0xFFu32, 8, 8), 0x0000_FF00u32);
    // Replace bits 8..16 of all-ones with 0 -> 0xFFFF_00FF
    assert_eq!(0xFFFF_FFFFu32.insert_bits(0u32, 8, 8), 0xFFFF_00FFu32);
}

// [num::Integer::insert_bits.1]
#[test]
fn insert_bits_uses_count_lsb_of_other() {
    // other = 0b11001101 = 205; only the 4 LSB (0b1101 = 13) are used
    assert_eq!(0u8.insert_bits(0b11001101u8, 0, 4), 13u8);
    // other = 0xABCDu32; only lower 8 bits (0xCD = 205) inserted at offset 0
    assert_eq!(0u32.insert_bits(0xABCDu32, 0, 8), 0xCDu32);
}

// [num::Integer::insert_bits.1]
#[test]
fn insert_bits_signed() {
    // -1i8 = 0b11111111; replace bits 0..4 with 0 -> 0b11110000 = -16i8
    assert_eq!((-1i8).insert_bits(0i8, 0, 4), -16i8);
}

// [num::Integer::insert_bits.2]
#[test]
fn insert_bits_count_zero_returns_self() {
    assert_eq!(42u8.insert_bits(255u8, 0, 0), 42u8);
    assert_eq!(42u8.insert_bits(255u8, 4, 0), 42u8);
    assert_eq!((-1i32).insert_bits(-1i32, 0, 0), -1i32);
    assert_eq!(0u32.insert_bits(0xFFFF_FFFFu32, 16, 0), 0u32);
    // offset at BITS with count=0: must not panic and return self
    assert_eq!(42u8.insert_bits(255u8, 8, 0), 42u8);
}

// [num::Integer::insert_bits.3]
#[test]
#[should_panic]
fn insert_bits_panics_u8_offset_plus_count_exceeds_bits() {
    // 1 + 8 = 9 > 8 = u8::BITS
    let _ = 0u8.insert_bits(0u8, 1, 8);
}

// [num::Integer::insert_bits.3]
#[test]
#[should_panic]
fn insert_bits_panics_i32_offset_plus_count_exceeds_bits() {
    // 0 + 33 = 33 > 32 = i32::BITS
    let _ = 0i32.insert_bits(0i32, 0, 33);
}

// [num::Integer::insert_bits.3]
#[test]
#[should_panic]
fn insert_bits_panics_u32_mid_overflow() {
    // 16 + 17 = 33 > 32 = u32::BITS
    let _ = 0u32.insert_bits(0u32, 16, 17);
}

// [num::Integer::insert_bits.3]
#[test]
fn insert_bits_no_panic_at_exact_bits_boundary() {
    // offset + count == BITS is NOT greater than BITS, must not panic
    let _ = 0u8.insert_bits(0u8, 0, 8);
    let _ = 0u8.insert_bits(0u8, 4, 4);
    let _ = 0i32.insert_bits(0i32, 0, 32);
}
