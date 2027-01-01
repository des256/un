use {
    crate::{Scalar, Signed, Vec3, Vector},
    std::ops::{
        Add, AddAssign, Div, DivAssign, Index, IndexMut, Mul, MulAssign, Neg, Rem, RemAssign, Sub,
        SubAssign,
    },
};

#[repr(C)]
#[derive(Copy, Clone, PartialEq, Default, Debug)]
pub struct Vec4<T> {
    pub x: T,
    pub y: T,
    pub z: T,
    pub w: T,
}

impl<T: Scalar> Vec4<T> {
    pub const X: Self = Vec4 {
        x: T::ONE,
        y: T::ZERO,
        z: T::ZERO,
        w: T::ZERO,
    };
    pub const Y: Self = Vec4 {
        x: T::ZERO,
        y: T::ONE,
        z: T::ZERO,
        w: T::ZERO,
    };
    pub const Z: Self = Vec4 {
        x: T::ZERO,
        y: T::ZERO,
        z: T::ONE,
        w: T::ZERO,
    };
    pub const W: Self = Vec4 {
        x: T::ZERO,
        y: T::ZERO,
        z: T::ZERO,
        w: T::ONE,
    };

    pub fn truncate(self) -> Vec3<T> {
        todo!()
    }
}

impl<T: Scalar> Vector for Vec4<T> {
    type Scalar = T;
    type Mask = Vec4<bool>;
    const DIM: usize = 4;
    const ZERO: Self = Vec4 {
        x: T::ZERO,
        y: T::ZERO,
        z: T::ZERO,
        w: T::ZERO,
    };

    fn from_fn(f: impl FnMut(usize) -> T) -> Self {
        todo!()
    }
    fn map(self, f: impl FnMut(T) -> T) -> Self {
        todo!()
    }
    fn zip(self, other: Self, f: impl FnMut(T, T) -> T) -> Self {
        todo!()
    }
    fn fold<A>(self, init: A, f: impl FnMut(A, T) -> A) -> A {
        todo!()
    }
    fn compare(self, other: Self, f: impl FnMut(T, T) -> bool) -> Self::Mask {
        todo!()
    }
    fn select(mask: Self::Mask, a: Self, b: Self) -> Self {
        todo!()
    }
}

impl<T: Scalar> Add for Vec4<T> {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        todo!()
    }
}

impl<T: Scalar> Sub for Vec4<T> {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        todo!()
    }
}

impl<T: Scalar> Mul for Vec4<T> {
    type Output = Self;
    fn mul(self, other: Self) -> Self {
        todo!()
    }
}

impl<T: Scalar> Div for Vec4<T> {
    type Output = Self;
    fn div(self, other: Self) -> Self {
        todo!()
    }
}

impl<T: Scalar> Rem for Vec4<T> {
    type Output = Self;
    fn rem(self, other: Self) -> Self {
        todo!()
    }
}

impl<T: Scalar> AddAssign for Vec4<T> {
    fn add_assign(&mut self, other: Self) {
        todo!()
    }
}

impl<T: Scalar> SubAssign for Vec4<T> {
    fn sub_assign(&mut self, other: Self) {
        todo!()
    }
}

impl<T: Scalar> MulAssign for Vec4<T> {
    fn mul_assign(&mut self, other: Self) {
        todo!()
    }
}

impl<T: Scalar> DivAssign for Vec4<T> {
    fn div_assign(&mut self, other: Self) {
        todo!()
    }
}

impl<T: Scalar> RemAssign for Vec4<T> {
    fn rem_assign(&mut self, other: Self) {
        todo!()
    }
}

impl<T: Scalar> Mul<T> for Vec4<T> {
    type Output = Self;
    fn mul(self, other: T) -> Self {
        todo!()
    }
}

impl<T: Scalar> Div<T> for Vec4<T> {
    type Output = Self;
    fn div(self, other: T) -> Self {
        todo!()
    }
}

impl<T: Scalar> Rem<T> for Vec4<T> {
    type Output = Self;
    fn rem(self, other: T) -> Self {
        todo!()
    }
}

impl<T: Scalar> MulAssign<T> for Vec4<T> {
    fn mul_assign(&mut self, other: T) {
        todo!()
    }
}

impl<T: Scalar> DivAssign<T> for Vec4<T> {
    fn div_assign(&mut self, other: T) {
        todo!()
    }
}

impl<T: Scalar> RemAssign<T> for Vec4<T> {
    fn rem_assign(&mut self, other: T) {
        todo!()
    }
}

impl<T> Index<usize> for Vec4<T> {
    type Output = T;
    fn index(&self, index: usize) -> &Self::Output {
        todo!()
    }
}

impl<T> IndexMut<usize> for Vec4<T> {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        todo!()
    }
}

impl<T: Signed> Neg for Vec4<T> {
    type Output = Self;
    fn neg(self) -> Self {
        todo!()
    }
}
