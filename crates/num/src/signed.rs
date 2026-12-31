use {crate::Scalar, std::ops::Neg};

pub trait Signed: Scalar + Neg<Output = Self> {
    const NEG_ONE: Self;

    fn abs(self) -> Self;
    fn sign(self) -> Self;
    fn is_negative(self) -> bool;
    fn copysign(self, other: Self) -> Self;
}

macro_rules! signed_int {
    ($($t:ty)*) => {$(
        impl Signed for $t {
            const NEG_ONE: Self = -<$t>::ONE;

            fn abs(self) -> Self {
                <$t>::abs(self)
            }

            fn sign(self) -> Self {
                if self < Self::ZERO {
                    Self::NEG_ONE
                } else if self > Self::ZERO {
                    Self::ONE
                } else {
                    Self::ZERO
                }
            }

            fn is_negative(self) -> bool {
                self < Self::ZERO
            }

            fn copysign(self, other: Self) -> Self {
                if other < Self::ZERO {
                    -self.abs()
                } else {
                    self.abs()
                }
            }
        }
    )*};
}

macro_rules! signed_float {
    ($($t:ty)*) => {$(
        impl Signed for $t {
            const NEG_ONE: Self = -<$t>::ONE;

            fn abs(self) -> Self {
                <$t>::abs(self)
            }

            fn sign(self) -> Self {
                if self.is_nan() {
                    <$t>::NAN
                } else if self == Self::ZERO {
                    Self::ZERO
                } else if self < Self::ZERO {
                    Self::NEG_ONE
                } else {
                    Self::ONE
                }
            }

            fn is_negative(self) -> bool {
                self < Self::ZERO
            }

            fn copysign(self, other: Self) -> Self {
                <$t>::copysign(self, other)
            }
        }
    )*};
}

signed_int!(i8 i16 i32 i64 isize);
signed_float!(f32 f64);
