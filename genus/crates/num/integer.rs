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

            fn count_ones(self) -> u32 { todo!() }
            fn leading_zeros(self) -> u32 { todo!() }
            fn trailing_zeros(self) -> u32 { todo!() }
            fn reverse_bits(self) -> Self { todo!() }
            fn swap_bytes(self) -> Self { todo!() }
            fn rotate_left(self, n: u32) -> Self { todo!() }
            fn rotate_right(self, n: u32) -> Self { todo!() }
            fn extract_bits(self, offset: u32, count: u32) -> Self { todo!() }
            fn insert_bits(self, other: Self, offset: u32, count: u32) -> Self { todo!() }
            fn checked_add(self, other: Self) -> Option<Self> { todo!() }
            fn checked_sub(self, other: Self) -> Option<Self> { todo!() }
            fn checked_mul(self, other: Self) -> Option<Self> { todo!() }
            fn checked_div(self, other: Self) -> Option<Self> { todo!() }
            fn checked_rem(self, other: Self) -> Option<Self> { todo!() }
            fn wrapping_add(self, other: Self) -> Self { todo!() }
            fn wrapping_sub(self, other: Self) -> Self { todo!() }
            fn wrapping_mul(self, other: Self) -> Self { todo!() }
            fn saturating_add(self, other: Self) -> Self { todo!() }
            fn saturating_sub(self, other: Self) -> Self { todo!() }
            fn saturating_mul(self, other: Self) -> Self { todo!() }
            fn overflowing_add(self, other: Self) -> (Self, bool) { todo!() }
            fn overflowing_sub(self, other: Self) -> (Self, bool) { todo!() }
            fn overflowing_mul(self, other: Self) -> (Self, bool) { todo!() }
            fn pow(self, n: u32) -> Self { todo!() }
            fn div_euclid(self, other: Self) -> Self { todo!() }
            fn rem_euclid(self, other: Self) -> Self { todo!() }
            fn ilog2(self) -> u32 { todo!() }
            fn isqrt(self) -> Self { todo!() }
        }
    )*};
}

integer!(false, u8 u16 u32 u64 usize);
integer!(true, i8 i16 i32 i64 isize);
