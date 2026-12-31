use {
    crate::{Integer, Signed},
    std::cmp::Ordering,
};

pub trait Float: Signed {
    type Bits: Integer;

    const HALF: Self;
    const EPSILON: Self;
    const MIN_POSITIVE: Self;
    const INFINITY: Self;
    const NEG_INFINITY: Self;
    const NAN: Self;
    const PI: Self;
    const TAU: Self;
    const E: Self;
    const SQRT_2: Self;
    const LN_2: Self;
    const LN_10: Self;
    const FRAC_PI_2: Self;
    const FRAC_1_PI: Self;
    const FRAC_1_SQRT_2: Self;

    fn is_nan(self) -> bool;
    fn is_infinite(self) -> bool;
    fn is_finite(self) -> bool;
    fn to_bits(self) -> Self::Bits;
    fn from_bits(n: Self::Bits) -> Self;
    fn total_cmp(&self, other: &Self) -> Ordering;
    fn floor(self) -> Self;
    fn ceil(self) -> Self;
    fn round(self) -> Self;
    fn round_even(self) -> Self;
    fn trunc(self) -> Self;
    fn fract(self) -> Self;
    fn modulo(self, other: Self) -> Self;
    fn sqrt(self) -> Self;
    fn inverse_sqrt(self) -> Self;
    fn cbrt(self) -> Self;
    fn recip(self) -> Self;
    fn powi(self, n: i32) -> Self;
    fn powf(self, other: Self) -> Self;
    fn exp(self) -> Self;
    fn exp2(self) -> Self;
    fn exp_m1(self) -> Self;
    fn ln(self) -> Self;
    fn log2(self) -> Self;
    fn log10(self) -> Self;
    fn ln_1p(self) -> Self;
    fn sin(self) -> Self;
    fn cos(self) -> Self;
    fn tan(self) -> Self;
    fn asin(self) -> Self;
    fn acos(self) -> Self;
    fn atan(self) -> Self;
    fn atan2(self, other: Self) -> Self;
    fn sin_cos(self) -> (Self, Self);
    fn sinh(self) -> Self;
    fn cosh(self) -> Self;
    fn tanh(self) -> Self;
    fn asinh(self) -> Self;
    fn acosh(self) -> Self;
    fn atanh(self) -> Self;
    fn to_radians(self) -> Self;
    fn to_degrees(self) -> Self;
    fn mul_add(self, a: Self, b: Self) -> Self;
    fn hypot(self, other: Self) -> Self;
    fn mix(self, other: Self, t: Self) -> Self;
    fn step(self, edge: Self) -> Self;
    fn smoothstep(self, lo: Self, hi: Self) -> Self;
    fn saturate(self) -> Self;
}

// TODO: implement `Float` for `f32` and `f64` in this file.
