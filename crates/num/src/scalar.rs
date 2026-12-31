use std::{
    fmt::{Debug, Display},
    iter::{Product, Sum},
    ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Rem, RemAssign, Sub, SubAssign},
};

pub trait Scalar:
    Copy
    + PartialEq
    + PartialOrd
    + Default
    + Debug
    + Display
    + 'static
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Rem<Output = Self>
    + AddAssign
    + SubAssign
    + MulAssign
    + DivAssign
    + RemAssign
    + Sum
    + Product
{
    const ZERO: Self;
    const ONE: Self;
    const TWO: Self;
    const MIN: Self;
    const MAX: Self;

    fn min(self, other: Self) -> Self;
    fn max(self, other: Self) -> Self;
    fn clamp(self, lo: Self, hi: Self) -> Self;
}

macro_rules! scalar_int {
    ($($t:ty)*) => {$(
        impl Scalar for $t {
            const ZERO: Self = 0 as $t;
            const ONE: Self = 1 as $t;
            const TWO: Self = 2 as $t;
            const MIN: Self = <$t>::MIN;
            const MAX: Self = <$t>::MAX;

            fn min(self, other: Self) -> Self { Ord::min(self, other) }
            fn max(self, other: Self) -> Self { Ord::max(self, other) }
            fn clamp(self, lo: Self, hi: Self) -> Self { Ord::min(Ord::max(self, lo), hi) }
        }
    )*};
}

macro_rules! scalar_float {
    ($($t:ty)*) => {$(
        impl Scalar for $t {
            const ZERO: Self = 0 as $t;
            const ONE: Self = 1 as $t;
            const TWO: Self = 2 as $t;
            const MIN: Self = <$t>::MIN;
            const MAX: Self = <$t>::MAX;

            fn min(self, other: Self) -> Self {
                if self.is_nan() { other } else if other.is_nan() { self } else if self <= other { self } else { other }
            }
            fn max(self, other: Self) -> Self {
                if self.is_nan() { other } else if other.is_nan() { self } else if self >= other { self } else { other }
            }
            fn clamp(self, lo: Self, hi: Self) -> Self {
                <$t as Scalar>::min(<$t as Scalar>::max(self, lo), hi)
            }
        }
    )*};
}

scalar_int!(u8 u16 u32 u64 usize);
scalar_int!(i8 i16 i32 i64 isize);
scalar_float!(f32 f64);
