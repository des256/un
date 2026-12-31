use num::Integer;

fn assert_integer<T: Integer>() {}

// [num::Integer.1]
#[test]
fn all_integer_types_implement_integer() {
    assert_integer::<u8>();
    assert_integer::<u16>();
    assert_integer::<u32>();
    assert_integer::<u64>();
    assert_integer::<usize>();
    assert_integer::<i8>();
    assert_integer::<i16>();
    assert_integer::<i32>();
    assert_integer::<i64>();
    assert_integer::<isize>();
}

// [num::Integer::BITS.1]
#[test]
fn bits_is_size_in_bits() {
    assert_eq!(<u8 as Integer>::BITS, 8u32);
    assert_eq!(<u16 as Integer>::BITS, 16u32);
    assert_eq!(<u32 as Integer>::BITS, 32u32);
    assert_eq!(<u64 as Integer>::BITS, 64u32);
    assert_eq!(<i8 as Integer>::BITS, 8u32);
    assert_eq!(<i16 as Integer>::BITS, 16u32);
    assert_eq!(<i32 as Integer>::BITS, 32u32);
    assert_eq!(<i64 as Integer>::BITS, 64u32);
    // usize and isize are platform-dependent; check they match the primitive
    assert_eq!(<usize as Integer>::BITS, usize::BITS);
    assert_eq!(<isize as Integer>::BITS, isize::BITS);
}

// [num::Integer.2] - count_ones
#[test]
fn count_ones_matches_primitive() {
    assert_eq!(
        Integer::count_ones(0b1010_1010u8),
        0b1010_1010u8.count_ones()
    );
    assert_eq!(Integer::count_ones(0xFFFFu16), 0xFFFFu16.count_ones());
    assert_eq!(Integer::count_ones(0u32), 0u32.count_ones());
    assert_eq!(Integer::count_ones(u32::MAX), u32::MAX.count_ones());
    assert_eq!(
        Integer::count_ones(0b0000_1111_0000_1111u64),
        0b0000_1111_0000_1111u64.count_ones()
    );
    assert_eq!(Integer::count_ones(0i32), 0i32.count_ones());
    assert_eq!(Integer::count_ones(-1i32), (-1i32).count_ones());
    assert_eq!(Integer::count_ones(i64::MIN), i64::MIN.count_ones());
}

// [num::Integer.2] - leading_zeros
#[test]
fn leading_zeros_matches_primitive() {
    assert_eq!(Integer::leading_zeros(0u8), 0u8.leading_zeros());
    assert_eq!(Integer::leading_zeros(1u8), 1u8.leading_zeros());
    assert_eq!(Integer::leading_zeros(u8::MAX), u8::MAX.leading_zeros());
    assert_eq!(Integer::leading_zeros(0u32), 0u32.leading_zeros());
    assert_eq!(Integer::leading_zeros(1u32), 1u32.leading_zeros());
    assert_eq!(Integer::leading_zeros(0i32), 0i32.leading_zeros());
    assert_eq!(Integer::leading_zeros(-1i32), (-1i32).leading_zeros());
    assert_eq!(Integer::leading_zeros(i32::MIN), i32::MIN.leading_zeros());
}

// [num::Integer.2] - trailing_zeros
#[test]
fn trailing_zeros_matches_primitive() {
    assert_eq!(Integer::trailing_zeros(0u8), 0u8.trailing_zeros());
    assert_eq!(Integer::trailing_zeros(1u8), 1u8.trailing_zeros());
    assert_eq!(Integer::trailing_zeros(4u8), 4u8.trailing_zeros());
    assert_eq!(Integer::trailing_zeros(u8::MAX), u8::MAX.trailing_zeros());
    assert_eq!(Integer::trailing_zeros(0u32), 0u32.trailing_zeros());
    assert_eq!(Integer::trailing_zeros(8u32), 8u32.trailing_zeros());
    assert_eq!(Integer::trailing_zeros(-4i32), (-4i32).trailing_zeros());
}

// [num::Integer.2] - reverse_bits
#[test]
fn reverse_bits_matches_primitive() {
    assert_eq!(
        Integer::reverse_bits(0b1010_1010u8),
        0b1010_1010u8.reverse_bits()
    );
    assert_eq!(
        Integer::reverse_bits(0b0000_0001u8),
        0b0000_0001u8.reverse_bits()
    );
    assert_eq!(Integer::reverse_bits(0u32), 0u32.reverse_bits());
    assert_eq!(Integer::reverse_bits(u32::MAX), u32::MAX.reverse_bits());
    assert_eq!(
        Integer::reverse_bits(0x0F0F_0F0Fu32),
        0x0F0F_0F0Fu32.reverse_bits()
    );
    assert_eq!(Integer::reverse_bits(-1i32), (-1i32).reverse_bits());
    assert_eq!(Integer::reverse_bits(i32::MIN), i32::MIN.reverse_bits());
}

// [num::Integer.2] - swap_bytes
#[test]
fn swap_bytes_matches_primitive() {
    assert_eq!(Integer::swap_bytes(0x12u8), 0x12u8.swap_bytes());
    assert_eq!(Integer::swap_bytes(0x1234u16), 0x1234u16.swap_bytes());
    assert_eq!(
        Integer::swap_bytes(0x1234_5678u32),
        0x1234_5678u32.swap_bytes()
    );
    assert_eq!(
        Integer::swap_bytes(0x1234_5678_9ABC_DEF0u64),
        0x1234_5678_9ABC_DEF0u64.swap_bytes()
    );
    assert_eq!(
        Integer::swap_bytes(0x1234_5678i32),
        0x1234_5678i32.swap_bytes()
    );
    assert_eq!(Integer::swap_bytes(-1i16), (-1i16).swap_bytes());
}

// [num::Integer.2] - rotate_left
#[test]
fn rotate_left_matches_primitive() {
    assert_eq!(Integer::rotate_left(0xABu8, 4), 0xABu8.rotate_left(4));
    assert_eq!(Integer::rotate_left(1u32, 1), 1u32.rotate_left(1));
    assert_eq!(
        Integer::rotate_left(0x1234_5678u32, 8),
        0x1234_5678u32.rotate_left(8)
    );
    assert_eq!(
        Integer::rotate_left(0x8000_0000u32, 1),
        0x8000_0000u32.rotate_left(1)
    );
    assert_eq!(Integer::rotate_left(1i32, 1), 1i32.rotate_left(1));
    assert_eq!(Integer::rotate_left(i32::MIN, 1), i32::MIN.rotate_left(1));
}

// [num::Integer.2] - rotate_right
#[test]
fn rotate_right_matches_primitive() {
    assert_eq!(Integer::rotate_right(0xABu8, 4), 0xABu8.rotate_right(4));
    assert_eq!(Integer::rotate_right(1u32, 1), 1u32.rotate_right(1));
    assert_eq!(
        Integer::rotate_right(0x1234_5678u32, 8),
        0x1234_5678u32.rotate_right(8)
    );
    assert_eq!(Integer::rotate_right(1i32, 1), 1i32.rotate_right(1));
    assert_eq!(Integer::rotate_right(i32::MIN, 1), i32::MIN.rotate_right(1));
}

// [num::Integer.2] - pow
#[test]
fn pow_matches_primitive() {
    assert_eq!(Integer::pow(2u32, 0), 2u32.pow(0));
    assert_eq!(Integer::pow(2u32, 1), 2u32.pow(1));
    assert_eq!(Integer::pow(2u32, 10), 2u32.pow(10));
    assert_eq!(Integer::pow(3u8, 4), 3u8.pow(4));
    assert_eq!(Integer::pow(2i32, 10), 2i32.pow(10));
    assert_eq!(Integer::pow(-3i32, 3), (-3i32).pow(3));
    assert_eq!(Integer::pow(0u32, 0), 0u32.pow(0));
}

// [num::Integer.2] - div_euclid
#[test]
fn div_euclid_matches_primitive() {
    assert_eq!(Integer::div_euclid(10u32, 3), 10u32.div_euclid(3));
    assert_eq!(Integer::div_euclid(7i32, 2), 7i32.div_euclid(2));
    assert_eq!(Integer::div_euclid(-7i32, 2), (-7i32).div_euclid(2));
    assert_eq!(Integer::div_euclid(7i32, -2), 7i32.div_euclid(-2));
    assert_eq!(Integer::div_euclid(-7i32, -2), (-7i32).div_euclid(-2));
    assert_eq!(Integer::div_euclid(0i32, 5), 0i32.div_euclid(5));
}

// [num::Integer.2] - rem_euclid
#[test]
fn rem_euclid_matches_primitive() {
    assert_eq!(Integer::rem_euclid(10u32, 3), 10u32.rem_euclid(3));
    assert_eq!(Integer::rem_euclid(7i32, 2), 7i32.rem_euclid(2));
    assert_eq!(Integer::rem_euclid(-7i32, 2), (-7i32).rem_euclid(2));
    assert_eq!(Integer::rem_euclid(7i32, -2), 7i32.rem_euclid(-2));
    assert_eq!(Integer::rem_euclid(-7i32, -2), (-7i32).rem_euclid(-2));
    assert_eq!(Integer::rem_euclid(0i32, 5), 0i32.rem_euclid(5));
}

// [num::Integer.2] - ilog2
#[test]
fn ilog2_matches_primitive() {
    assert_eq!(Integer::ilog2(1u32), 1u32.ilog2());
    assert_eq!(Integer::ilog2(2u32), 2u32.ilog2());
    assert_eq!(Integer::ilog2(8u32), 8u32.ilog2());
    assert_eq!(Integer::ilog2(1024u32), 1024u32.ilog2());
    assert_eq!(Integer::ilog2(u32::MAX), u32::MAX.ilog2());
    assert_eq!(Integer::ilog2(1u64), 1u64.ilog2());
    assert_eq!(Integer::ilog2(1i32), 1i32.ilog2());
    assert_eq!(Integer::ilog2(100i32), 100i32.ilog2());
}

// [num::Integer.2] - isqrt
#[test]
fn isqrt_matches_primitive() {
    assert_eq!(Integer::isqrt(0u32), 0u32.isqrt());
    assert_eq!(Integer::isqrt(1u32), 1u32.isqrt());
    assert_eq!(Integer::isqrt(4u32), 4u32.isqrt());
    assert_eq!(Integer::isqrt(9u32), 9u32.isqrt());
    assert_eq!(Integer::isqrt(10u32), 10u32.isqrt());
    assert_eq!(Integer::isqrt(100u32), 100u32.isqrt());
    assert_eq!(Integer::isqrt(u32::MAX), u32::MAX.isqrt());
    assert_eq!(Integer::isqrt(0i32), 0i32.isqrt());
    assert_eq!(Integer::isqrt(16i32), 16i32.isqrt());
}

// [num::Integer.2] - checked_add
#[test]
fn checked_add_matches_primitive() {
    assert_eq!(Integer::checked_add(100u8, 10), 100u8.checked_add(10));
    assert_eq!(Integer::checked_add(u8::MAX, 1), u8::MAX.checked_add(1));
    assert_eq!(Integer::checked_add(0u8, 0), 0u8.checked_add(0));
    assert_eq!(Integer::checked_add(100i32, 20), 100i32.checked_add(20));
    assert_eq!(Integer::checked_add(i32::MAX, 1), i32::MAX.checked_add(1));
    assert_eq!(Integer::checked_add(i32::MIN, -1), i32::MIN.checked_add(-1));
}

// [num::Integer.2] - checked_sub
#[test]
fn checked_sub_matches_primitive() {
    assert_eq!(Integer::checked_sub(100u8, 10), 100u8.checked_sub(10));
    assert_eq!(Integer::checked_sub(0u8, 1), 0u8.checked_sub(1));
    assert_eq!(Integer::checked_sub(100i32, 20), 100i32.checked_sub(20));
    assert_eq!(Integer::checked_sub(i32::MIN, 1), i32::MIN.checked_sub(1));
}

// [num::Integer.2] - checked_mul
#[test]
fn checked_mul_matches_primitive() {
    assert_eq!(Integer::checked_mul(10u8, 10), 10u8.checked_mul(10));
    assert_eq!(Integer::checked_mul(u8::MAX, 2), u8::MAX.checked_mul(2));
    assert_eq!(Integer::checked_mul(100i32, 100), 100i32.checked_mul(100));
    assert_eq!(Integer::checked_mul(i32::MAX, 2), i32::MAX.checked_mul(2));
}

// [num::Integer.2] - checked_div
#[test]
fn checked_div_matches_primitive() {
    assert_eq!(Integer::checked_div(10u32, 2), 10u32.checked_div(2));
    assert_eq!(Integer::checked_div(10u32, 0), 10u32.checked_div(0));
    assert_eq!(Integer::checked_div(10i32, 2), 10i32.checked_div(2));
    assert_eq!(Integer::checked_div(10i32, 0), 10i32.checked_div(0));
    assert_eq!(Integer::checked_div(i32::MIN, -1), i32::MIN.checked_div(-1));
}

// [num::Integer.2] - checked_rem
#[test]
fn checked_rem_matches_primitive() {
    assert_eq!(Integer::checked_rem(10u32, 3), 10u32.checked_rem(3));
    assert_eq!(Integer::checked_rem(10u32, 0), 10u32.checked_rem(0));
    assert_eq!(Integer::checked_rem(10i32, 3), 10i32.checked_rem(3));
    assert_eq!(Integer::checked_rem(10i32, 0), 10i32.checked_rem(0));
    assert_eq!(Integer::checked_rem(i32::MIN, -1), i32::MIN.checked_rem(-1));
}

// [num::Integer.2] - wrapping_add
#[test]
fn wrapping_add_matches_primitive() {
    assert_eq!(Integer::wrapping_add(100u8, 10), 100u8.wrapping_add(10));
    assert_eq!(Integer::wrapping_add(u8::MAX, 1), u8::MAX.wrapping_add(1));
    assert_eq!(Integer::wrapping_add(0u8, 255), 0u8.wrapping_add(255));
    assert_eq!(Integer::wrapping_add(i32::MAX, 1), i32::MAX.wrapping_add(1));
    assert_eq!(
        Integer::wrapping_add(i32::MIN, -1),
        i32::MIN.wrapping_add(-1)
    );
}

// [num::Integer.2] - wrapping_sub
#[test]
fn wrapping_sub_matches_primitive() {
    assert_eq!(Integer::wrapping_sub(100u8, 10), 100u8.wrapping_sub(10));
    assert_eq!(Integer::wrapping_sub(0u8, 1), 0u8.wrapping_sub(1));
    assert_eq!(Integer::wrapping_sub(i32::MIN, 1), i32::MIN.wrapping_sub(1));
    assert_eq!(
        Integer::wrapping_sub(i32::MAX, -1),
        i32::MAX.wrapping_sub(-1)
    );
}

// [num::Integer.2] - wrapping_mul
#[test]
fn wrapping_mul_matches_primitive() {
    assert_eq!(Integer::wrapping_mul(10u8, 10), 10u8.wrapping_mul(10));
    assert_eq!(Integer::wrapping_mul(u8::MAX, 2), u8::MAX.wrapping_mul(2));
    assert_eq!(Integer::wrapping_mul(i32::MAX, 2), i32::MAX.wrapping_mul(2));
    assert_eq!(
        Integer::wrapping_mul(i32::MIN, -1),
        i32::MIN.wrapping_mul(-1)
    );
}

// [num::Integer.2] - saturating_add
#[test]
fn saturating_add_matches_primitive() {
    assert_eq!(Integer::saturating_add(100u8, 10), 100u8.saturating_add(10));
    assert_eq!(
        Integer::saturating_add(u8::MAX, 1),
        u8::MAX.saturating_add(1)
    );
    assert_eq!(Integer::saturating_add(0u8, 0), 0u8.saturating_add(0));
    assert_eq!(
        Integer::saturating_add(i32::MAX, 1),
        i32::MAX.saturating_add(1)
    );
    assert_eq!(
        Integer::saturating_add(i32::MIN, -1),
        i32::MIN.saturating_add(-1)
    );
}

// [num::Integer.2] - saturating_sub
#[test]
fn saturating_sub_matches_primitive() {
    assert_eq!(Integer::saturating_sub(100u8, 10), 100u8.saturating_sub(10));
    assert_eq!(Integer::saturating_sub(0u8, 1), 0u8.saturating_sub(1));
    assert_eq!(
        Integer::saturating_sub(i32::MIN, 1),
        i32::MIN.saturating_sub(1)
    );
    assert_eq!(
        Integer::saturating_sub(i32::MAX, -1),
        i32::MAX.saturating_sub(-1)
    );
}

// [num::Integer.2] - saturating_mul
#[test]
fn saturating_mul_matches_primitive() {
    assert_eq!(Integer::saturating_mul(10u8, 10), 10u8.saturating_mul(10));
    assert_eq!(
        Integer::saturating_mul(u8::MAX, 2),
        u8::MAX.saturating_mul(2)
    );
    assert_eq!(
        Integer::saturating_mul(i32::MAX, 2),
        i32::MAX.saturating_mul(2)
    );
    assert_eq!(
        Integer::saturating_mul(i32::MIN, 2),
        i32::MIN.saturating_mul(2)
    );
}

// [num::Integer.2] - overflowing_add
#[test]
fn overflowing_add_matches_primitive() {
    assert_eq!(
        Integer::overflowing_add(100u8, 10),
        100u8.overflowing_add(10)
    );
    assert_eq!(
        Integer::overflowing_add(u8::MAX, 1),
        u8::MAX.overflowing_add(1)
    );
    assert_eq!(
        Integer::overflowing_add(i32::MAX, 1),
        i32::MAX.overflowing_add(1)
    );
    assert_eq!(
        Integer::overflowing_add(i32::MIN, -1),
        i32::MIN.overflowing_add(-1)
    );
    assert_eq!(
        Integer::overflowing_add(50i32, 50),
        50i32.overflowing_add(50)
    );
}

// [num::Integer.2] - overflowing_sub
#[test]
fn overflowing_sub_matches_primitive() {
    assert_eq!(
        Integer::overflowing_sub(100u8, 10),
        100u8.overflowing_sub(10)
    );
    assert_eq!(Integer::overflowing_sub(0u8, 1), 0u8.overflowing_sub(1));
    assert_eq!(
        Integer::overflowing_sub(i32::MIN, 1),
        i32::MIN.overflowing_sub(1)
    );
    assert_eq!(
        Integer::overflowing_sub(i32::MAX, -1),
        i32::MAX.overflowing_sub(-1)
    );
}

// [num::Integer.2] - overflowing_mul
#[test]
fn overflowing_mul_matches_primitive() {
    assert_eq!(Integer::overflowing_mul(10u8, 10), 10u8.overflowing_mul(10));
    assert_eq!(
        Integer::overflowing_mul(u8::MAX, 2),
        u8::MAX.overflowing_mul(2)
    );
    assert_eq!(
        Integer::overflowing_mul(i32::MAX, 2),
        i32::MAX.overflowing_mul(2)
    );
    assert_eq!(
        Integer::overflowing_mul(i32::MIN, -1),
        i32::MIN.overflowing_mul(-1)
    );
}
