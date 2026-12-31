use {
    crate::Scalar,
    std::{
        hash::Hash,
        ops::{BitAnd, BitOr, BitXor, Not, Shl, Shr},
    },
};

pub trait Integer:
    Scalar
    + Eq
    + Ord
    + Hash
    + BitAnd<Output = Self>
    + BitOr<Output = Self>
    + BitXor<Output = Self>
    + Not<Output = Self>
    + Shl<u32, Output = Self>
    + Shr<u32, Output = Self>
{
    const BITS: u32;

    fn count_ones(self) -> u32;
    fn leading_zeros(self) -> u32;
    fn trailing_zeros(self) -> u32;
    fn reverse_bits(self) -> Self;
    fn swap_bytes(self) -> Self;
    fn rotate_left(self, n: u32) -> Self;
    fn rotate_right(self, n: u32) -> Self;
    fn extract_bits(self, offset: u32, count: u32) -> Self;
    fn insert_bits(self, other: Self, offset: u32, count: u32) -> Self;
    fn checked_add(self, other: Self) -> Option<Self>;
    fn checked_sub(self, other: Self) -> Option<Self>;
    fn checked_mul(self, other: Self) -> Option<Self>;
    fn checked_div(self, other: Self) -> Option<Self>;
    fn checked_rem(self, other: Self) -> Option<Self>;
    fn wrapping_add(self, other: Self) -> Self;
    fn wrapping_sub(self, other: Self) -> Self;
    fn wrapping_mul(self, other: Self) -> Self;
    fn saturating_add(self, other: Self) -> Self;
    fn saturating_sub(self, other: Self) -> Self;
    fn saturating_mul(self, other: Self) -> Self;
    fn overflowing_add(self, other: Self) -> (Self, bool);
    fn overflowing_sub(self, other: Self) -> (Self, bool);
    fn overflowing_mul(self, other: Self) -> (Self, bool);
    fn pow(self, n: u32) -> Self;
    fn div_euclid(self, other: Self) -> Self;
    fn rem_euclid(self, other: Self) -> Self;
    fn ilog2(self) -> u32;
    fn isqrt(self) -> Self;
}

macro_rules! integer {
    ($sign:expr, $($t:ty)*) => {$(
        impl Integer for $t {
            const BITS: u32 = <$t>::BITS;

            fn count_ones(self) -> u32 { <$t>::count_ones(self) }
            fn leading_zeros(self) -> u32 { <$t>::leading_zeros(self) }
            fn trailing_zeros(self) -> u32 { <$t>::trailing_zeros(self) }
            fn reverse_bits(self) -> Self { <$t>::reverse_bits(self) }
            fn swap_bytes(self) -> Self { <$t>::swap_bytes(self) }
            fn rotate_left(self, n: u32) -> Self { <$t>::rotate_left(self, n) }
            fn rotate_right(self, n: u32) -> Self { <$t>::rotate_right(self, n) }
            fn extract_bits(self, offset: u32, count: u32) -> Self {
                assert!(offset + count <= Self::BITS);
                if count == 0 {
                    return Self::ZERO;
                }
                let mask = if count >= Self::BITS { !Self::ZERO } else { !(!Self::ZERO << count) };
                let extracted = (self >> offset) & mask;
                if $sign && count < Self::BITS && (extracted >> (count - 1)) & Self::ONE != Self::ZERO {
                    extracted | !mask
                } else {
                    extracted
                }
            }
            fn insert_bits(self, other: Self, offset: u32, count: u32) -> Self {
                assert!(offset + count <= Self::BITS);
                if count == 0 {
                    return self;
                }
                let mask = if count >= Self::BITS { !Self::ZERO } else { !(!Self::ZERO << count) };
                (self & !(mask << offset)) | ((other & mask) << offset)
            }
            fn checked_add(self, other: Self) -> Option<Self> { <$t>::checked_add(self, other) }
            fn checked_sub(self, other: Self) -> Option<Self> { <$t>::checked_sub(self, other) }
            fn checked_mul(self, other: Self) -> Option<Self> { <$t>::checked_mul(self, other) }
            fn checked_div(self, other: Self) -> Option<Self> { <$t>::checked_div(self, other) }
            fn checked_rem(self, other: Self) -> Option<Self> { <$t>::checked_rem(self, other) }
            fn wrapping_add(self, other: Self) -> Self { <$t>::wrapping_add(self, other) }
            fn wrapping_sub(self, other: Self) -> Self { <$t>::wrapping_sub(self, other) }
            fn wrapping_mul(self, other: Self) -> Self { <$t>::wrapping_mul(self, other) }
            fn saturating_add(self, other: Self) -> Self { <$t>::saturating_add(self, other) }
            fn saturating_sub(self, other: Self) -> Self { <$t>::saturating_sub(self, other) }
            fn saturating_mul(self, other: Self) -> Self { <$t>::saturating_mul(self, other) }
            fn overflowing_add(self, other: Self) -> (Self, bool) { <$t>::overflowing_add(self, other) }
            fn overflowing_sub(self, other: Self) -> (Self, bool) { <$t>::overflowing_sub(self, other) }
            fn overflowing_mul(self, other: Self) -> (Self, bool) { <$t>::overflowing_mul(self, other) }
            fn pow(self, n: u32) -> Self { <$t>::pow(self, n) }
            fn div_euclid(self, other: Self) -> Self { <$t>::div_euclid(self, other) }
            fn rem_euclid(self, other: Self) -> Self { <$t>::rem_euclid(self, other) }
            fn ilog2(self) -> u32 { <$t>::ilog2(self) }
            fn isqrt(self) -> Self { <$t>::isqrt(self) }
        }
    )*};
}

integer!(false, u8 u16 u32 u64 usize);
integer!(true, i8 i16 i32 i64 isize);
