use {
    crate::{Float, Matrix, Scalar, Signed, Vec2},
    std::ops::{
        Add, AddAssign, Div, DivAssign, Index, IndexMut, Mul, MulAssign, Neg, Rem, RemAssign, Sub,
        SubAssign,
    },
};

#[repr(C)]
#[derive(Copy, Clone, PartialEq, Default, Debug)]
pub struct Mat2x2<T> {
    pub x: Vec2<T>,
    pub y: Vec2<T>,
}

impl<T: Float> Mat2x2<T> {
    pub fn from_angle(radians: T) -> Self {
        todo!()
    }
}

impl<T: Scalar> Matrix for Mat2x2<T> {
    type Scalar = T;
    type Vector = Vec2<T>;

    const IDENTITY: Self = Mat2x2 {
        x: Vec2::X,
        y: Vec2::Y,
    };

    fn from_fn(f: impl FnMut(usize) -> Self::Vector) -> Self {
        todo!()
    }

    fn column(self, n: usize) -> Self::Vector {
        todo!()
    }

    fn transpose(self) -> Self {
        todo!()
    }

    fn determinant(self) -> Self::Scalar {
        todo!()
    }

    fn inverse(self) -> Option<Self>
    where
        Self::Scalar: Float,
    {
        todo!()
    }
}

impl<T: Scalar> Add for Mat2x2<T> {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        todo!()
    }
}

impl<T: Scalar> Sub for Mat2x2<T> {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        todo!()
    }
}

impl<T: Scalar> Mul for Mat2x2<T> {
    type Output = Self;
    fn mul(self, other: Self) -> Self {
        todo!()
    }
}

impl<T: Scalar> Mul<Vec2<T>> for Mat2x2<T> {
    type Output = Vec2<T>;
    fn mul(self, other: Vec2<T>) -> Vec2<T> {
        todo!()
    }
}

impl<T: Scalar> Mul<T> for Mat2x2<T> {
    type Output = Self;
    fn mul(self, other: T) -> Self {
        todo!()
    }
}

impl<T: Scalar> Div<T> for Mat2x2<T> {
    type Output = Self;
    fn div(self, other: T) -> Self {
        todo!()
    }
}

impl<T: Scalar> Rem<T> for Mat2x2<T> {
    type Output = Self;
    fn rem(self, other: T) -> Self {
        todo!()
    }
}

impl<T: Scalar> AddAssign for Mat2x2<T> {
    fn add_assign(&mut self, other: Self) {
        todo!()
    }
}

impl<T: Scalar> SubAssign for Mat2x2<T> {
    fn sub_assign(&mut self, other: Self) {
        todo!()
    }
}

impl<T: Scalar> MulAssign for Mat2x2<T> {
    fn mul_assign(&mut self, other: Self) {
        todo!()
    }
}

impl<T: Scalar> MulAssign<T> for Mat2x2<T> {
    fn mul_assign(&mut self, other: T) {
        todo!()
    }
}

impl<T: Scalar> DivAssign<T> for Mat2x2<T> {
    fn div_assign(&mut self, other: T) {
        todo!()
    }
}

impl<T: Scalar> RemAssign<T> for Mat2x2<T> {
    fn rem_assign(&mut self, other: T) {
        todo!()
    }
}

impl<T: Signed> Neg for Mat2x2<T> {
    type Output = Self;
    fn neg(self) -> Self {
        todo!()
    }
}

impl<T: Scalar> Index<usize> for Mat2x2<T> {
    type Output = Vec2<T>;
    fn index(&self, index: usize) -> &Self::Output {
        todo!()
    }
}

impl<T: Scalar> IndexMut<usize> for Mat2x2<T> {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        todo!()
    }
}
