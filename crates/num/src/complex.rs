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
        Complex {
            re: abs * arg.cos(),
            im: abs * arg.sin(),
        }
    }

    pub fn to_polar(self) -> (T, T) {
        (self.abs(), self.arg())
    }

    pub fn abs(self) -> T {
        self.re.hypot(self.im)
    }

    pub fn abs_squared(self) -> T {
        self.re * self.re + self.im * self.im
    }

    pub fn arg(self) -> T {
        self.im.atan2(self.re)
    }

    pub fn conj(self) -> Self {
        Complex {
            re: self.re,
            im: -self.im,
        }
    }

    pub fn recip(self) -> Self {
        let d = self.abs_squared();
        Complex {
            re: self.re / d,
            im: -self.im / d,
        }
    }

    pub fn exp(self) -> Self {
        Complex::from_polar(self.re.exp(), self.im)
    }

    pub fn ln(self) -> Self {
        Complex {
            re: self.abs().ln(),
            im: self.arg(),
        }
    }

    pub fn sqrt(self) -> Self {
        Complex::from_polar(self.abs().sqrt(), self.arg() / (T::ONE + T::ONE))
    }

    pub fn powf(self, n: T) -> Self {
        Complex::from_polar(self.abs().powf(n), self.arg() * n)
    }

    pub fn is_nan(self) -> bool {
        self.re.is_nan() || self.im.is_nan()
    }

    pub fn is_finite(self) -> bool {
        self.re.is_finite() && self.im.is_finite()
    }
}

impl<T: Float> From<T> for Complex<T> {
    fn from(re: T) -> Self {
        Complex { re, im: T::ZERO }
    }
}

impl<T: Float> Add for Complex<T> {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Complex {
            re: self.re + other.re,
            im: self.im + other.im,
        }
    }
}

impl<T: Float> Sub for Complex<T> {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Complex {
            re: self.re - other.re,
            im: self.im - other.im,
        }
    }
}

impl<T: Float> Mul for Complex<T> {
    type Output = Self;
    fn mul(self, other: Self) -> Self {
        Complex {
            re: self.re * other.re - self.im * other.im,
            im: self.re * other.im + self.im * other.re,
        }
    }
}

impl<T: Float> Div for Complex<T> {
    type Output = Self;
    fn div(self, other: Self) -> Self {
        let d = other.abs_squared();
        Complex {
            re: (self.re * other.re + self.im * other.im) / d,
            im: (self.im * other.re - self.re * other.im) / d,
        }
    }
}

impl<T: Float> Mul<T> for Complex<T> {
    type Output = Self;
    fn mul(self, other: T) -> Self {
        Complex {
            re: self.re * other,
            im: self.im * other,
        }
    }
}

impl<T: Float> Div<T> for Complex<T> {
    type Output = Self;
    fn div(self, other: T) -> Self {
        Complex {
            re: self.re / other,
            im: self.im / other,
        }
    }
}

impl<T: Float> AddAssign for Complex<T> {
    fn add_assign(&mut self, other: Self) {
        *self = *self + other;
    }
}

impl<T: Float> SubAssign for Complex<T> {
    fn sub_assign(&mut self, other: Self) {
        *self = *self - other;
    }
}

impl<T: Float> MulAssign for Complex<T> {
    fn mul_assign(&mut self, other: Self) {
        *self = *self * other;
    }
}

impl<T: Float> DivAssign for Complex<T> {
    fn div_assign(&mut self, other: Self) {
        *self = *self / other;
    }
}

impl<T: Float> MulAssign<T> for Complex<T> {
    fn mul_assign(&mut self, other: T) {
        *self = *self * other;
    }
}

impl<T: Float> DivAssign<T> for Complex<T> {
    fn div_assign(&mut self, other: T) {
        *self = *self / other;
    }
}

impl<T: Float> Neg for Complex<T> {
    type Output = Self;
    fn neg(self) -> Self {
        Complex {
            re: -self.re,
            im: -self.im,
        }
    }
}
