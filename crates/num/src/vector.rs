use {
    crate::{Float, Scalar, Signed},
    std::{
        fmt::Debug,
        ops::{
            Add, AddAssign, Div, DivAssign, Index, IndexMut, Mul, MulAssign, Rem, RemAssign, Sub,
            SubAssign,
        },
    },
};

pub trait Vector:
    Copy
    + PartialEq
    + Default
    + Debug
    + Index<usize, Output = Self::Scalar>
    + IndexMut<usize, Output = Self::Scalar>
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Rem<Output = Self>
    + Mul<Self::Scalar, Output = Self>
    + Div<Self::Scalar, Output = Self>
    + Rem<Self::Scalar, Output = Self>
    + AddAssign
    + SubAssign
    + MulAssign
    + DivAssign
    + RemAssign
{
    type Scalar: Scalar;
    type Mask;
    const DIM: usize;
    const ZERO: Self;

    // required
    fn from_fn(f: impl FnMut(usize) -> Self::Scalar) -> Self;
    fn map(self, f: impl FnMut(Self::Scalar) -> Self::Scalar) -> Self;
    fn zip(self, other: Self, f: impl FnMut(Self::Scalar, Self::Scalar) -> Self::Scalar) -> Self;
    fn fold<A>(self, init: A, f: impl FnMut(A, Self::Scalar) -> A) -> A;
    fn compare(self, other: Self, f: impl FnMut(Self::Scalar, Self::Scalar) -> bool) -> Self::Mask;
    fn select(mask: Self::Mask, a: Self, b: Self) -> Self;

    // any scalar
    fn splat(n: Self::Scalar) -> Self {
        Self::from_fn(|_| n)
    }

    fn dot(self, other: Self) -> Self::Scalar {
        self.zip(other, |a, b| a * b)
            .fold(Self::Scalar::ZERO, |acc, x| acc + x)
    }

    fn length_squared(self) -> Self::Scalar {
        self.dot(self)
    }

    fn distance_squared(self, other: Self) -> Self::Scalar {
        (self - other).length_squared()
    }

    fn min(self, other: Self) -> Self {
        self.zip(other, |a, b| if b < a { b } else { a })
    }

    fn max(self, other: Self) -> Self {
        self.zip(other, |a, b| if a < b { b } else { a })
    }

    fn clamp(self, lo: Self, hi: Self) -> Self {
        for i in 0..Self::DIM {
            assert!(!(lo[i] > hi[i]));
        }
        self.clamp_gl(lo, hi)
    }

    fn clamp_gl(self, lo: Self, hi: Self) -> Self {
        Self::from_fn(|i| self[i].clamp_gl(lo[i], hi[i]))
    }

    fn min_element(self) -> Self::Scalar {
        self.fold(Self::Scalar::MAX, |acc, x| if x < acc { x } else { acc })
    }

    fn max_element(self) -> Self::Scalar {
        self.fold(Self::Scalar::MIN, |acc, x| if x > acc { x } else { acc })
    }

    fn element_sum(self) -> Self::Scalar {
        self.fold(Self::Scalar::ZERO, |acc, x| acc + x)
    }

    fn element_product(self) -> Self::Scalar {
        self.fold(Self::Scalar::ONE, |acc, x| acc * x)
    }

    fn eq_mask(self, other: Self) -> Self::Mask {
        self.compare(other, |a, b| a == b)
    }

    fn ne_mask(self, other: Self) -> Self::Mask {
        self.compare(other, |a, b| a != b)
    }

    fn lt_mask(self, other: Self) -> Self::Mask {
        self.compare(other, |a, b| a < b)
    }

    fn le_mask(self, other: Self) -> Self::Mask {
        self.compare(other, |a, b| a <= b)
    }

    fn gt_mask(self, other: Self) -> Self::Mask {
        self.compare(other, |a, b| a > b)
    }

    fn ge_mask(self, other: Self) -> Self::Mask {
        self.compare(other, |a, b| a >= b)
    }

    // signed scalar
    fn abs(self) -> Self
    where
        Self::Scalar: Signed,
    {
        self.map(|a| a.abs())
    }

    fn sign(self) -> Self
    where
        Self::Scalar: Signed,
    {
        self.map(|a| a.sign())
    }

    fn copysign(self, other: Self) -> Self
    where
        Self::Scalar: Signed,
    {
        self.zip(other, |a, b| a.copysign(b))
    }

    // float scalar
    fn fract_gl(self) -> Self
    where
        Self::Scalar: Float,
    {
        self.map(|a| a.fract_gl())
    }

    fn length(self) -> Self::Scalar
    where
        Self::Scalar: Float,
    {
        self.length_squared().sqrt()
    }

    fn distance(self, other: Self) -> Self::Scalar
    where
        Self::Scalar: Float,
    {
        (self - other).length()
    }

    fn normalize(self) -> Self
    where
        Self::Scalar: Float,
    {
        self * self.length().recip()
    }

    fn try_normalize(self) -> Option<Self>
    where
        Self::Scalar: Float,
    {
        let len = self.length();
        if len.is_finite() && len > Self::Scalar::ZERO {
            Some(self.normalize())
        } else {
            None
        }
    }

    fn reflect(self, normal: Self) -> Self
    where
        Self::Scalar: Float,
    {
        self - normal * (Self::Scalar::TWO * self.dot(normal))
    }

    fn refract(self, normal: Self, eta: Self::Scalar) -> Self
    where
        Self::Scalar: Float,
    {
        let dot_ni = normal.dot(self);
        let k = Self::Scalar::ONE - eta * eta * (Self::Scalar::ONE - dot_ni * dot_ni);
        if k < Self::Scalar::ZERO {
            Self::ZERO
        } else {
            self * eta - normal * (eta * dot_ni + k.sqrt())
        }
    }

    fn face_forward(self, incident: Self, reference: Self) -> Self
    where
        Self::Scalar: Float,
    {
        if reference.dot(incident) < Self::Scalar::ZERO {
            self
        } else {
            self * <Self::Scalar as Signed>::NEG_ONE
        }
    }

    fn project_onto(self, other: Self) -> Self
    where
        Self::Scalar: Float,
    {
        other * (self.dot(other) / other.dot(other))
    }

    fn reject_from(self, other: Self) -> Self
    where
        Self::Scalar: Float,
    {
        self - self.project_onto(other)
    }

    fn angle_between(self, other: Self) -> Self::Scalar
    where
        Self::Scalar: Float,
    {
        self.normalize().dot(other.normalize()).acos()
    }

    fn mix(self, other: Self, t: Self::Scalar) -> Self
    where
        Self::Scalar: Float,
    {
        self.zip(other, |a, b| a.mix(b, t))
    }

    fn step(self, edge: Self) -> Self
    where
        Self::Scalar: Float,
    {
        self.zip(edge, |a, b| a.step(b))
    }

    fn smoothstep(self, lo: Self, hi: Self) -> Self
    where
        Self::Scalar: Float,
    {
        Self::from_fn(|i| self[i].smoothstep(lo[i], hi[i]))
    }

    fn saturate(self) -> Self
    where
        Self::Scalar: Float,
    {
        self.map(|a| a.saturate())
    }

    fn floor(self) -> Self
    where
        Self::Scalar: Float,
    {
        self.map(|a| a.floor())
    }

    fn ceil(self) -> Self
    where
        Self::Scalar: Float,
    {
        self.map(|a| a.ceil())
    }

    fn round(self) -> Self
    where
        Self::Scalar: Float,
    {
        self.map(|a| a.round())
    }

    fn round_even(self) -> Self
    where
        Self::Scalar: Float,
    {
        self.map(|a| a.round_even())
    }

    fn trunc(self) -> Self
    where
        Self::Scalar: Float,
    {
        self.map(|a| a.trunc())
    }

    fn fract(self) -> Self
    where
        Self::Scalar: Float,
    {
        self.map(|a| a.fract())
    }

    fn modulo(self, other: Self) -> Self
    where
        Self::Scalar: Float,
    {
        self.zip(other, |a, b| a.modulo(b))
    }

    fn sqrt(self) -> Self
    where
        Self::Scalar: Float,
    {
        self.map(|a| a.sqrt())
    }

    fn inverse_sqrt(self) -> Self
    where
        Self::Scalar: Float,
    {
        self.map(|a| a.inverse_sqrt())
    }

    fn recip(self) -> Self
    where
        Self::Scalar: Float,
    {
        self.map(|a| a.recip())
    }

    fn powf(self, other: Self) -> Self
    where
        Self::Scalar: Float,
    {
        self.zip(other, |a, b| a.powf(b))
    }

    fn exp(self) -> Self
    where
        Self::Scalar: Float,
    {
        self.map(|a| a.exp())
    }

    fn exp2(self) -> Self
    where
        Self::Scalar: Float,
    {
        self.map(|a| a.exp2())
    }

    fn exp_m1(self) -> Self
    where
        Self::Scalar: Float,
    {
        self.map(|a| a.exp_m1())
    }

    fn ln(self) -> Self
    where
        Self::Scalar: Float,
    {
        self.map(|a| a.ln())
    }

    fn log2(self) -> Self
    where
        Self::Scalar: Float,
    {
        self.map(|a| a.log2())
    }

    fn sin(self) -> Self
    where
        Self::Scalar: Float,
    {
        self.map(|a| a.sin())
    }

    fn cos(self) -> Self
    where
        Self::Scalar: Float,
    {
        self.map(|a| a.cos())
    }

    fn tan(self) -> Self
    where
        Self::Scalar: Float,
    {
        self.map(|a| a.tan())
    }

    fn asin(self) -> Self
    where
        Self::Scalar: Float,
    {
        self.map(|a| a.asin())
    }

    fn acos(self) -> Self
    where
        Self::Scalar: Float,
    {
        self.map(|a| a.acos())
    }

    fn atan(self) -> Self
    where
        Self::Scalar: Float,
    {
        self.map(|a| a.atan())
    }

    fn atan2(self, other: Self) -> Self
    where
        Self::Scalar: Float,
    {
        self.zip(other, |a, b| a.atan2(b))
    }

    fn sinh(self) -> Self
    where
        Self::Scalar: Float,
    {
        self.map(|a| a.sinh())
    }

    fn cosh(self) -> Self
    where
        Self::Scalar: Float,
    {
        self.map(|a| a.cosh())
    }

    fn tanh(self) -> Self
    where
        Self::Scalar: Float,
    {
        self.map(|a| a.tanh())
    }

    fn asinh(self) -> Self
    where
        Self::Scalar: Float,
    {
        self.map(|a| a.asinh())
    }

    fn acosh(self) -> Self
    where
        Self::Scalar: Float,
    {
        self.map(|a| a.acosh())
    }

    fn atanh(self) -> Self
    where
        Self::Scalar: Float,
    {
        self.map(|a| a.atanh())
    }

    fn to_radians(self) -> Self
    where
        Self::Scalar: Float,
    {
        self.map(|a| a.to_radians())
    }

    fn to_degrees(self) -> Self
    where
        Self::Scalar: Float,
    {
        self.map(|a| a.to_degrees())
    }

    fn mul_add(self, a: Self, b: Self) -> Self
    where
        Self::Scalar: Float,
    {
        Self::from_fn(|i| self[i].mul_add(a[i], b[i]))
    }

    fn is_nan(self) -> Self::Mask
    where
        Self::Scalar: Float,
    {
        self.compare(self, |a, _| a.is_nan())
    }

    fn is_finite(self) -> Self::Mask
    where
        Self::Scalar: Float,
    {
        self.compare(self, |a, _| a.is_finite())
    }
}
