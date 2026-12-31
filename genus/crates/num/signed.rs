use {crate::Scalar, std::ops::Neg};

pub trait Signed: Scalar + Neg<Output = Self> {
    const NEG_ONE: Self;

    fn abs(self) -> Self;
    fn sign(self) -> Self;
    fn is_negative(self) -> bool;
    fn copysign(self, other: Self) -> Self;
}

// TODO: implement `Signed` for every signed primitive, in this file.
