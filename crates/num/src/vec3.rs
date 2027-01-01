use {
    crate::{Scalar, Signed, Vec2, Vec4, Vector},
    std::ops::{
        Add, AddAssign, Div, DivAssign, Index, IndexMut, Mul, MulAssign, Neg, Rem, RemAssign, Sub,
        SubAssign,
    },
};

#[repr(C)]
#[derive(Copy, Clone, PartialEq, Default, Debug)]
pub struct Vec3<T> {
    pub x: T,
    pub y: T,
    pub z: T,
}

impl<T: Scalar> Vec3<T> {
    pub const X: Self = Vec3 {
        x: T::ONE,
        y: T::ZERO,
        z: T::ZERO,
    };
    pub const Y: Self = Vec3 {
        x: T::ZERO,
        y: T::ONE,
        z: T::ZERO,
    };
    pub const Z: Self = Vec3 {
        x: T::ZERO,
        y: T::ZERO,
        z: T::ONE,
    };

    pub fn extend(self, w: T) -> Vec4<T> {
        todo!()
    }

    pub fn truncate(self) -> Vec2<T> {
        todo!()
    }
}

impl<T: Signed> Vec3<T> {
    pub fn cross(self, other: Self) -> Self {
        todo!()
    }
}

impl<T: Scalar> Vector for Vec3<T> {
    type Scalar = T;
    type Mask = Vec3<bool>;
    const DIM: usize = 3;
    const ZERO: Self = Vec3 {
        x: T::ZERO,
        y: T::ZERO,
        z: T::ZERO,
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

impl<T: Scalar> Add for Vec3<T> {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        todo!()
    }
}

impl<T: Scalar> Sub for Vec3<T> {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        todo!()
    }
}

impl<T: Scalar> Mul for Vec3<T> {
    type Output = Self;
    fn mul(self, other: Self) -> Self {
        todo!()
    }
}

impl<T: Scalar> Div for Vec3<T> {
    type Output = Self;
    fn div(self, other: Self) -> Self {
        todo!()
    }
}

impl<T: Scalar> Rem for Vec3<T> {
    type Output = Self;
    fn rem(self, other: Self) -> Self {
        todo!()
    }
}

impl<T: Scalar> AddAssign for Vec3<T> {
    fn add_assign(&mut self, other: Self) {
        todo!()
    }
}

impl<T: Scalar> SubAssign for Vec3<T> {
    fn sub_assign(&mut self, other: Self) {
        todo!()
    }
}

impl<T: Scalar> MulAssign for Vec3<T> {
    fn mul_assign(&mut self, other: Self) {
        todo!()
    }
}

impl<T: Scalar> DivAssign for Vec3<T> {
    fn div_assign(&mut self, other: Self) {
        todo!()
    }
}

impl<T: Scalar> RemAssign for Vec3<T> {
    fn rem_assign(&mut self, other: Self) {
        todo!()
    }
}

impl<T: Scalar> Mul<T> for Vec3<T> {
    type Output = Self;
    fn mul(self, other: T) -> Self {
        todo!()
    }
}

impl<T: Scalar> Div<T> for Vec3<T> {
    type Output = Self;
    fn div(self, other: T) -> Self {
        todo!()
    }
}

impl<T: Scalar> Rem<T> for Vec3<T> {
    type Output = Self;
    fn rem(self, other: T) -> Self {
        todo!()
    }
}

impl<T: Scalar> MulAssign<T> for Vec3<T> {
    fn mul_assign(&mut self, other: T) {
        todo!()
    }
}

impl<T: Scalar> DivAssign<T> for Vec3<T> {
    fn div_assign(&mut self, other: T) {
        todo!()
    }
}

impl<T: Scalar> RemAssign<T> for Vec3<T> {
    fn rem_assign(&mut self, other: T) {
        todo!()
    }
}

impl<T> Index<usize> for Vec3<T> {
    type Output = T;
    fn index(&self, index: usize) -> &Self::Output {
        todo!()
    }
}

impl<T> IndexMut<usize> for Vec3<T> {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        todo!()
    }
}

impl<T: Signed> Neg for Vec3<T> {
    type Output = Self;
    fn neg(self) -> Self {
        todo!()
    }
}
