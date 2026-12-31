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
        todo!()
    }

    fn max(self, other: Self) -> Self {
        todo!()
    }

    fn clamp(self, lo: Self, hi: Self) -> Self {
        todo!()
    }

    fn min_element(self) -> Self::Scalar {
        self.fold(Self::Scalar::MAX, |acc, x| acc.min(x))
    }

    fn max_element(self) -> Self::Scalar {
        self.fold(Self::Scalar::MIN, |acc, x| acc.max(x))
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
        todo!()
    }

    fn sign(self) -> Self
    where
        Self::Scalar: Signed,
    {
        todo!()
    }

    fn copysign(self, other: Self) -> Self
    where
        Self::Scalar: Signed,
    {
        todo!()
    }

    // float scalar
    fn length(self) -> Self::Scalar
    where
        Self::Scalar: Float,
    {
        todo!()
    }

    fn distance(self, other: Self) -> Self::Scalar
    where
        Self::Scalar: Float,
    {
        todo!()
    }

    fn normalize(self) -> Self
    where
        Self::Scalar: Float,
    {
        todo!()
    }

    fn try_normalize(self) -> Option<Self>
    where
        Self::Scalar: Float,
    {
        todo!()
    }

    fn reflect(self, normal: Self) -> Self
    where
        Self::Scalar: Float,
    {
        todo!()
    }

    fn refract(self, normal: Self, eta: Self::Scalar) -> Self
    where
        Self::Scalar: Float,
    {
        todo!()
    }

    fn face_forward(self, incident: Self, reference: Self) -> Self
    where
        Self::Scalar: Float,
    {
        todo!()
    }

    fn project_onto(self, other: Self) -> Self
    where
        Self::Scalar: Float,
    {
        todo!()
    }

    fn reject_from(self, other: Self) -> Self
    where
        Self::Scalar: Float,
    {
        todo!()
    }

    fn angle_between(self, other: Self) -> Self::Scalar
    where
        Self::Scalar: Float,
    {
        todo!()
    }

    fn mix(self, other: Self, t: Self::Scalar) -> Self
    where
        Self::Scalar: Float,
    {
        todo!()
    }

    fn step(self, edge: Self) -> Self
    where
        Self::Scalar: Float,
    {
        todo!()
    }

    fn smoothstep(self, lo: Self, hi: Self) -> Self
    where
        Self::Scalar: Float,
    {
        todo!()
    }

    fn saturate(self) -> Self
    where
        Self::Scalar: Float,
    {
        todo!()
    }

    fn floor(self) -> Self
    where
        Self::Scalar: Float,
    {
        todo!()
    }

    fn ceil(self) -> Self
    where
        Self::Scalar: Float,
    {
        todo!()
    }

    fn round(self) -> Self
    where
        Self::Scalar: Float,
    {
        todo!()
    }

    fn round_even(self) -> Self
    where
        Self::Scalar: Float,
    {
        todo!()
    }

    fn trunc(self) -> Self
    where
        Self::Scalar: Float,
    {
        todo!()
    }

    fn fract(self) -> Self
    where
        Self::Scalar: Float,
    {
        todo!()
    }

    fn modulo(self, other: Self) -> Self
    where
        Self::Scalar: Float,
    {
        todo!()
    }

    fn sqrt(self) -> Self
    where
        Self::Scalar: Float,
    {
        todo!()
    }

    fn inverse_sqrt(self) -> Self
    where
        Self::Scalar: Float,
    {
        todo!()
    }

    fn recip(self) -> Self
    where
        Self::Scalar: Float,
    {
        todo!()
    }

    fn powf(self, other: Self) -> Self
    where
        Self::Scalar: Float,
    {
        todo!()
    }

    fn exp(self) -> Self
    where
        Self::Scalar: Float,
    {
        todo!()
    }

    fn exp2(self) -> Self
    where
        Self::Scalar: Float,
    {
        todo!()
    }

    fn exp_m1(self) -> Self
    where
        Self::Scalar: Float,
    {
        todo!()
    }

    fn ln(self) -> Self
    where
        Self::Scalar: Float,
    {
        todo!()
    }

    fn log2(self) -> Self
    where
        Self::Scalar: Float,
    {
        todo!()
    }

    fn sin(self) -> Self
    where
        Self::Scalar: Float,
    {
        todo!()
    }

    fn cos(self) -> Self
    where
        Self::Scalar: Float,
    {
        todo!()
    }

    fn tan(self) -> Self
    where
        Self::Scalar: Float,
    {
        todo!()
    }

    fn asin(self) -> Self
    where
        Self::Scalar: Float,
    {
        todo!()
    }

    fn acos(self) -> Self
    where
        Self::Scalar: Float,
    {
        todo!()
    }

    fn atan(self) -> Self
    where
        Self::Scalar: Float,
    {
        todo!()
    }

    fn atan2(self, other: Self) -> Self
    where
        Self::Scalar: Float,
    {
        todo!()
    }

    fn sinh(self) -> Self
    where
        Self::Scalar: Float,
    {
        todo!()
    }

    fn cosh(self) -> Self
    where
        Self::Scalar: Float,
    {
        todo!()
    }

    fn tanh(self) -> Self
    where
        Self::Scalar: Float,
    {
        todo!()
    }

    fn asinh(self) -> Self
    where
        Self::Scalar: Float,
    {
        todo!()
    }

    fn acosh(self) -> Self
    where
        Self::Scalar: Float,
    {
        todo!()
    }

    fn atanh(self) -> Self
    where
        Self::Scalar: Float,
    {
        todo!()
    }

    fn to_radians(self) -> Self
    where
        Self::Scalar: Float,
    {
        todo!()
    }

    fn to_degrees(self) -> Self
    where
        Self::Scalar: Float,
    {
        todo!()
    }

    fn mul_add(self, a: Self, b: Self) -> Self
    where
        Self::Scalar: Float,
    {
        todo!()
    }

    fn is_nan(self) -> Self::Mask
    where
        Self::Scalar: Float,
    {
        todo!()
    }

    fn is_finite(self) -> Self::Mask
    where
        Self::Scalar: Float,
    {
        todo!()
    }
}
