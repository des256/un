use {
    crate::{Integer, Scalar, Signed},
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

    fn min(self, other: Self) -> Self;
    fn max(self, other: Self) -> Self;
    fn clamp(self, lo: Self, hi: Self) -> Self;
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
    fn fract_gl(self) -> Self;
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

impl Float for f32 {
    type Bits = u32;

    const HALF: Self = 0.5;
    const EPSILON: Self = f32::EPSILON;
    const MIN_POSITIVE: Self = f32::MIN_POSITIVE;
    const INFINITY: Self = f32::INFINITY;
    const NEG_INFINITY: Self = f32::NEG_INFINITY;
    const NAN: Self = f32::NAN;
    const PI: Self = std::f32::consts::PI;
    const TAU: Self = std::f32::consts::TAU;
    const E: Self = std::f32::consts::E;
    const SQRT_2: Self = std::f32::consts::SQRT_2;
    const LN_2: Self = std::f32::consts::LN_2;
    const LN_10: Self = std::f32::consts::LN_10;
    const FRAC_PI_2: Self = std::f32::consts::FRAC_PI_2;
    const FRAC_1_PI: Self = std::f32::consts::FRAC_1_PI;
    const FRAC_1_SQRT_2: Self = std::f32::consts::FRAC_1_SQRT_2;

    fn min(self, other: Self) -> Self {
        if self.is_nan() {
            other
        } else if other.is_nan() {
            self
        } else if self <= other {
            self
        } else {
            other
        }
    }

    fn max(self, other: Self) -> Self {
        if self.is_nan() {
            other
        } else if other.is_nan() {
            self
        } else if self >= other {
            self
        } else {
            other
        }
    }

    fn clamp(self, lo: Self, hi: Self) -> Self {
        f32::clamp(self, lo, hi)
    }

    fn is_nan(self) -> bool {
        f32::is_nan(self)
    }

    fn is_infinite(self) -> bool {
        f32::is_infinite(self)
    }

    fn is_finite(self) -> bool {
        f32::is_finite(self)
    }

    fn to_bits(self) -> Self::Bits {
        f32::to_bits(self)
    }

    fn from_bits(n: Self::Bits) -> Self {
        f32::from_bits(n)
    }

    fn total_cmp(&self, other: &Self) -> Ordering {
        f32::total_cmp(self, other)
    }

    fn floor(self) -> Self {
        f32::floor(self)
    }

    fn ceil(self) -> Self {
        f32::ceil(self)
    }

    fn round(self) -> Self {
        f32::round(self)
    }

    fn round_even(self) -> Self {
        let f = self.floor();
        let diff = self - f;
        if diff < Self::HALF {
            f
        } else if diff > Self::HALF {
            f + Self::ONE
        } else if (f % Self::TWO) == Self::ZERO {
            f
        } else {
            f + Self::ONE
        }
    }

    fn trunc(self) -> Self {
        f32::trunc(self)
    }

    fn fract(self) -> Self {
        f32::fract(self)
    }

    fn fract_gl(self) -> Self {
        self - self.floor()
    }

    fn modulo(self, other: Self) -> Self {
        self - other * (self / other).floor()
    }

    fn sqrt(self) -> Self {
        f32::sqrt(self)
    }

    fn inverse_sqrt(self) -> Self {
        Self::ONE / f32::sqrt(self)
    }

    fn cbrt(self) -> Self {
        f32::cbrt(self)
    }

    fn recip(self) -> Self {
        f32::recip(self)
    }

    fn powi(self, n: i32) -> Self {
        f32::powi(self, n)
    }

    fn powf(self, other: Self) -> Self {
        f32::powf(self, other)
    }

    fn exp(self) -> Self {
        f32::exp(self)
    }

    fn exp2(self) -> Self {
        f32::exp2(self)
    }

    fn exp_m1(self) -> Self {
        f32::exp_m1(self)
    }

    fn ln(self) -> Self {
        f32::ln(self)
    }

    fn log2(self) -> Self {
        f32::log2(self)
    }

    fn log10(self) -> Self {
        f32::log10(self)
    }

    fn ln_1p(self) -> Self {
        f32::ln_1p(self)
    }

    fn sin(self) -> Self {
        f32::sin(self)
    }

    fn cos(self) -> Self {
        f32::cos(self)
    }

    fn tan(self) -> Self {
        f32::tan(self)
    }

    fn asin(self) -> Self {
        f32::asin(self)
    }

    fn acos(self) -> Self {
        f32::acos(self)
    }

    fn atan(self) -> Self {
        f32::atan(self)
    }

    fn atan2(self, other: Self) -> Self {
        f32::atan2(self, other)
    }

    fn sin_cos(self) -> (Self, Self) {
        f32::sin_cos(self)
    }

    fn sinh(self) -> Self {
        f32::sinh(self)
    }

    fn cosh(self) -> Self {
        f32::cosh(self)
    }

    fn tanh(self) -> Self {
        f32::tanh(self)
    }

    fn asinh(self) -> Self {
        f32::asinh(self)
    }

    fn acosh(self) -> Self {
        f32::acosh(self)
    }

    fn atanh(self) -> Self {
        f32::atanh(self)
    }

    fn to_radians(self) -> Self {
        f32::to_radians(self)
    }

    fn to_degrees(self) -> Self {
        f32::to_degrees(self)
    }

    fn mul_add(self, a: Self, b: Self) -> Self {
        f32::mul_add(self, a, b)
    }

    fn hypot(self, other: Self) -> Self {
        f32::hypot(self, other)
    }

    fn mix(self, other: Self, t: Self) -> Self {
        self * (Self::ONE - t) + other * t
    }

    fn step(self, edge: Self) -> Self {
        if self < edge { Self::ZERO } else { Self::ONE }
    }

    fn smoothstep(self, lo: Self, hi: Self) -> Self {
        let t = ((self - lo) / (hi - lo)).clamp(Self::ZERO, Self::ONE);
        t * t * ((Self::ONE + Self::TWO) - Self::TWO * t)
    }

    fn saturate(self) -> Self {
        self.clamp(Self::ZERO, Self::ONE)
    }
}

impl Float for f64 {
    type Bits = u64;

    const HALF: Self = 0.5;
    const EPSILON: Self = f64::EPSILON;
    const MIN_POSITIVE: Self = f64::MIN_POSITIVE;
    const INFINITY: Self = f64::INFINITY;
    const NEG_INFINITY: Self = f64::NEG_INFINITY;
    const NAN: Self = f64::NAN;
    const PI: Self = std::f64::consts::PI;
    const TAU: Self = std::f64::consts::TAU;
    const E: Self = std::f64::consts::E;
    const SQRT_2: Self = std::f64::consts::SQRT_2;
    const LN_2: Self = std::f64::consts::LN_2;
    const LN_10: Self = std::f64::consts::LN_10;
    const FRAC_PI_2: Self = std::f64::consts::FRAC_PI_2;
    const FRAC_1_PI: Self = std::f64::consts::FRAC_1_PI;
    const FRAC_1_SQRT_2: Self = std::f64::consts::FRAC_1_SQRT_2;

    fn min(self, other: Self) -> Self {
        if self.is_nan() {
            other
        } else if other.is_nan() {
            self
        } else if self <= other {
            self
        } else {
            other
        }
    }

    fn max(self, other: Self) -> Self {
        if self.is_nan() {
            other
        } else if other.is_nan() {
            self
        } else if self >= other {
            self
        } else {
            other
        }
    }

    fn clamp(self, lo: Self, hi: Self) -> Self {
        f64::clamp(self, lo, hi)
    }

    fn is_nan(self) -> bool {
        f64::is_nan(self)
    }

    fn is_infinite(self) -> bool {
        f64::is_infinite(self)
    }

    fn is_finite(self) -> bool {
        f64::is_finite(self)
    }

    fn to_bits(self) -> Self::Bits {
        f64::to_bits(self)
    }

    fn from_bits(n: Self::Bits) -> Self {
        f64::from_bits(n)
    }

    fn total_cmp(&self, other: &Self) -> Ordering {
        f64::total_cmp(self, other)
    }

    fn floor(self) -> Self {
        f64::floor(self)
    }

    fn ceil(self) -> Self {
        f64::ceil(self)
    }

    fn round(self) -> Self {
        f64::round(self)
    }

    fn round_even(self) -> Self {
        let f = self.floor();
        let diff = self - f;
        if diff < Self::HALF {
            f
        } else if diff > Self::HALF {
            f + Self::ONE
        } else if (f % Self::TWO) == Self::ZERO {
            f
        } else {
            f + Self::ONE
        }
    }

    fn trunc(self) -> Self {
        f64::trunc(self)
    }

    fn fract(self) -> Self {
        f64::fract(self)
    }

    fn fract_gl(self) -> Self {
        self - self.floor()
    }

    fn modulo(self, other: Self) -> Self {
        self - other * (self / other).floor()
    }

    fn sqrt(self) -> Self {
        f64::sqrt(self)
    }

    fn inverse_sqrt(self) -> Self {
        Self::ONE / f64::sqrt(self)
    }

    fn cbrt(self) -> Self {
        f64::cbrt(self)
    }

    fn recip(self) -> Self {
        f64::recip(self)
    }

    fn powi(self, n: i32) -> Self {
        f64::powi(self, n)
    }

    fn powf(self, other: Self) -> Self {
        f64::powf(self, other)
    }

    fn exp(self) -> Self {
        f64::exp(self)
    }

    fn exp2(self) -> Self {
        f64::exp2(self)
    }

    fn exp_m1(self) -> Self {
        f64::exp_m1(self)
    }

    fn ln(self) -> Self {
        f64::ln(self)
    }

    fn log2(self) -> Self {
        f64::log2(self)
    }

    fn log10(self) -> Self {
        f64::log10(self)
    }

    fn ln_1p(self) -> Self {
        f64::ln_1p(self)
    }

    fn sin(self) -> Self {
        f64::sin(self)
    }

    fn cos(self) -> Self {
        f64::cos(self)
    }

    fn tan(self) -> Self {
        f64::tan(self)
    }

    fn asin(self) -> Self {
        f64::asin(self)
    }

    fn acos(self) -> Self {
        f64::acos(self)
    }

    fn atan(self) -> Self {
        f64::atan(self)
    }

    fn atan2(self, other: Self) -> Self {
        f64::atan2(self, other)
    }

    fn sin_cos(self) -> (Self, Self) {
        f64::sin_cos(self)
    }

    fn sinh(self) -> Self {
        f64::sinh(self)
    }

    fn cosh(self) -> Self {
        f64::cosh(self)
    }

    fn tanh(self) -> Self {
        f64::tanh(self)
    }

    fn asinh(self) -> Self {
        f64::asinh(self)
    }

    fn acosh(self) -> Self {
        f64::acosh(self)
    }

    fn atanh(self) -> Self {
        f64::atanh(self)
    }

    fn to_radians(self) -> Self {
        f64::to_radians(self)
    }

    fn to_degrees(self) -> Self {
        f64::to_degrees(self)
    }

    fn mul_add(self, a: Self, b: Self) -> Self {
        f64::mul_add(self, a, b)
    }

    fn hypot(self, other: Self) -> Self {
        f64::hypot(self, other)
    }

    fn mix(self, other: Self, t: Self) -> Self {
        self * (Self::ONE - t) + other * t
    }

    fn step(self, edge: Self) -> Self {
        if self < edge { Self::ZERO } else { Self::ONE }
    }

    fn smoothstep(self, lo: Self, hi: Self) -> Self {
        let t = ((self - lo) / (hi - lo)).clamp(Self::ZERO, Self::ONE);
        t * t * ((Self::ONE + Self::TWO) - Self::TWO * t)
    }

    fn saturate(self) -> Self {
        self.clamp(Self::ZERO, Self::ONE)
    }
}
