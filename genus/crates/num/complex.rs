use {
    crate::Float,
    std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign},
};

#[repr(C)]
#[derive(Copy, Clone, PartialEq, Default, Debug)]
pub struct Complex<T> {
    pub re: T,
    pub im: T,
}

impl<T: Float> Complex<T> {
    pub const ZERO: Self = Complex {
        re: T::ZERO,
        im: T::ZERO,
    };
    pub const ONE: Self = Complex {
        re: T::ONE,
        im: T::ZERO,
    };
    pub const I: Self = Complex {
        re: T::ZERO,
        im: T::ONE,
    };

    pub fn from_polar(abs: T, arg: T) -> Self {
        todo!()
    }

    pub fn to_polar(self) -> (T, T) {
        todo!()
    }

    pub fn abs(self) -> T {
        todo!()
    }

    pub fn abs_squared(self) -> T {
        todo!()
    }

    pub fn arg(self) -> T {
        todo!()
    }

    pub fn conj(self) -> Self {
        todo!()
    }

    pub fn recip(self) -> Self {
        todo!()
    }

    pub fn exp(self) -> Self {
        todo!()
    }

    pub fn ln(self) -> Self {
        todo!()
    }

    pub fn sqrt(self) -> Self {
        todo!()
    }

    pub fn powi(self, n: i32) -> Self {
        todo!()
    }

    pub fn powf(self, n: T) -> Self {
        todo!()
    }

    pub fn is_nan(self) -> bool {
        todo!()
    }

    pub fn is_finite(self) -> bool {
        todo!()
    }
}

impl<T: Float> From<T> for Complex<T> {
    fn from(re: T) -> Self {
        todo!()
    }
}

impl<T: Float> Add for Complex<T> {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        todo!()
    }
}

impl<T: Float> Sub for Complex<T> {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        todo!()
    }
}

impl<T: Float> Mul for Complex<T> {
    type Output = Self;
    fn mul(self, other: Self) -> Self {
        todo!()
    }
}

impl<T: Float> Div for Complex<T> {
    type Output = Self;
    fn div(self, other: Self) -> Self {
        todo!()
    }
}

impl<T: Float> Mul<T> for Complex<T> {
    type Output = Self;
    fn mul(self, other: T) -> Self {
        todo!()
    }
}

impl<T: Float> Div<T> for Complex<T> {
    type Output = Self;
    fn div(self, other: T) -> Self {
        todo!()
    }
}

impl<T: Float> AddAssign for Complex<T> {
    fn add_assign(&mut self, other: Self) {
        todo!()
    }
}

impl<T: Float> SubAssign for Complex<T> {
    fn sub_assign(&mut self, other: Self) {
        todo!()
    }
}

impl<T: Float> MulAssign for Complex<T> {
    fn mul_assign(&mut self, other: Self) {
        todo!()
    }
}

impl<T: Float> DivAssign for Complex<T> {
    fn div_assign(&mut self, other: Self) {
        todo!()
    }
}

impl<T: Float> MulAssign<T> for Complex<T> {
    fn mul_assign(&mut self, other: T) {
        todo!()
    }
}

impl<T: Float> DivAssign<T> for Complex<T> {
    fn div_assign(&mut self, other: T) {
        todo!()
    }
}

impl<T: Float> Neg for Complex<T> {
    type Output = Self;
    fn neg(self) -> Self {
        todo!()
    }
}
