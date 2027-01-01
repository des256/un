use {
    crate::{Scalar, Signed, Vec3, Vector},
    std::ops::{
        Add, AddAssign, Div, DivAssign, Index, IndexMut, Mul, MulAssign, Neg, Rem, RemAssign, Sub,
        SubAssign,
    },
};

#[repr(C)]
#[derive(Copy, Clone, PartialEq, Default, Debug)]
pub struct Vec2<T> {
    pub x: T,
    pub y: T,
}

impl<T: Scalar> Vec2<T> {
    pub const X: Self = Vec2 {
        x: T::ONE,
        y: T::ZERO,
    };
    pub const Y: Self = Vec2 {
        x: T::ZERO,
        y: T::ONE,
    };

    pub fn extend(self, z: T) -> Vec3<T> {
        todo!()
    }
}

impl<T: Scalar> Vector for Vec2<T> {
    type Scalar = T;
    type Mask = Vec2<bool>;
    const DIM: usize = 2;
    const ZERO: Self = Vec2 {
        x: T::ZERO,
        y: T::ZERO,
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

impl<T: Scalar> Add for Vec2<T> {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        todo!()
    }
}

impl<T: Scalar> Sub for Vec2<T> {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        todo!()
    }
}

impl<T: Scalar> Mul for Vec2<T> {
    type Output = Self;
    fn mul(self, other: Self) -> Self {
        todo!()
    }
}

impl<T: Scalar> Div for Vec2<T> {
    type Output = Self;
    fn div(self, other: Self) -> Self {
        todo!()
    }
}

impl<T: Scalar> Rem for Vec2<T> {
    type Output = Self;
    fn rem(self, other: Self) -> Self {
        todo!()
    }
}

impl<T: Scalar> AddAssign for Vec2<T> {
    fn add_assign(&mut self, other: Self) {
        todo!()
    }
}

impl<T: Scalar> SubAssign for Vec2<T> {
    fn sub_assign(&mut self, other: Self) {
        todo!()
    }
}

impl<T: Scalar> MulAssign for Vec2<T> {
    fn mul_assign(&mut self, other: Self) {
        todo!()
    }
}

impl<T: Scalar> DivAssign for Vec2<T> {
    fn div_assign(&mut self, other: Self) {
        todo!()
    }
}

impl<T: Scalar> RemAssign for Vec2<T> {
    fn rem_assign(&mut self, other: Self) {
        todo!()
    }
}

impl<T: Scalar> Mul<T> for Vec2<T> {
    type Output = Self;
    fn mul(self, other: T) -> Self {
        todo!()
    }
}

impl<T: Scalar> Div<T> for Vec2<T> {
    type Output = Self;
    fn div(self, other: T) -> Self {
        todo!()
    }
}

impl<T: Scalar> Rem<T> for Vec2<T> {
    type Output = Self;
    fn rem(self, other: T) -> Self {
        todo!()
    }
}

impl<T: Scalar> MulAssign<T> for Vec2<T> {
    fn mul_assign(&mut self, other: T) {
        todo!()
    }
}

impl<T: Scalar> DivAssign<T> for Vec2<T> {
    fn div_assign(&mut self, other: T) {
        todo!()
    }
}

impl<T: Scalar> RemAssign<T> for Vec2<T> {
    fn rem_assign(&mut self, other: T) {
        todo!()
    }
}

impl<T> Index<usize> for Vec2<T> {
    type Output = T;
    fn index(&self, index: usize) -> &Self::Output {
        todo!()
    }
}

impl<T> IndexMut<usize> for Vec2<T> {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        todo!()
    }
}

impl<T: Signed> Neg for Vec2<T> {
    type Output = Self;
    fn neg(self) -> Self {
        todo!()
    }
}
