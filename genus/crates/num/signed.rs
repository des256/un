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

            fn abs(self) -> Self { todo!() }
            fn sign(self) -> Self { todo!() }
            fn is_negative(self) -> bool { todo!() }
            fn copysign(self, other: Self) -> Self { todo!() }
        }
    )*};
}

macro_rules! signed_float {
    ($($t:ty)*) => {$(
        impl Signed for $t {
            const NEG_ONE: Self = -<$t>::ONE;

            fn abs(self) -> Self { todo!() }
            fn sign(self) -> Self { todo!() }
            fn is_negative(self) -> bool { todo!() }
            fn copysign(self, other: Self) -> Self { todo!() }
        }
    )*};
}

signed_int!(i8 i16 i32 i64 isize);
signed_float!(f32 f64);
