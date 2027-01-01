use {
    crate::{Float, Mat2x2, Matrix, Quat, Scalar, Signed, Vec3},
    std::ops::{
        Add, AddAssign, Div, DivAssign, Index, IndexMut, Mul, MulAssign, Neg, Rem, RemAssign, Sub,
        SubAssign,
    },
};

#[repr(C)]
#[derive(Copy, Clone, PartialEq, Default, Debug)]
pub struct Mat3x3<T> {
    pub x: Vec3<T>,
    pub y: Vec3<T>,
    pub z: Vec3<T>,
}

impl<T: Scalar> Mat3x3<T> {
    pub fn from_mat2x2(m: Mat2x2<T>) -> Self {
        todo!()
    }

    pub fn to_mat2x2(self) -> Mat2x2<T> {
        todo!()
    }
}

impl<T: Float> Mat3x3<T> {
    pub fn from_rotation_x(radians: T) -> Self {
        todo!()
    }

    pub fn from_rotation_y(radians: T) -> Self {
        todo!()
    }

    pub fn from_rotation_z(radians: T) -> Self {
        todo!()
    }

    pub fn from_axis_angle(axis: Vec3<T>, radians: T) -> Self {
        todo!()
    }

    pub fn from_quat(q: Quat<T>) -> Self {
        todo!()
    }

    pub fn to_quat(self) -> Quat<T> {
        todo!()
    }
}

impl<T: Scalar> Matrix for Mat3x3<T> {
    type Scalar = T;
    type Vector = Vec3<T>;

    const IDENTITY: Self = Mat3x3 {
        x: Vec3::X,
        y: Vec3::Y,
        z: Vec3::Z,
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

impl<T: Scalar> Add for Mat3x3<T> {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        todo!()
    }
}

impl<T: Scalar> Sub for Mat3x3<T> {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        todo!()
    }
}

impl<T: Scalar> Mul for Mat3x3<T> {
    type Output = Self;
    fn mul(self, other: Self) -> Self {
        todo!()
    }
}

impl<T: Scalar> Mul<Vec3<T>> for Mat3x3<T> {
    type Output = Vec3<T>;
    fn mul(self, other: Vec3<T>) -> Vec3<T> {
        todo!()
    }
}

impl<T: Scalar> Mul<T> for Mat3x3<T> {
    type Output = Self;
    fn mul(self, other: T) -> Self {
        todo!()
    }
}

impl<T: Scalar> Div<T> for Mat3x3<T> {
    type Output = Self;
    fn div(self, other: T) -> Self {
        todo!()
    }
}

impl<T: Scalar> Rem<T> for Mat3x3<T> {
    type Output = Self;
    fn rem(self, other: T) -> Self {
        todo!()
    }
}

impl<T: Scalar> AddAssign for Mat3x3<T> {
    fn add_assign(&mut self, other: Self) {
        todo!()
    }
}

impl<T: Scalar> SubAssign for Mat3x3<T> {
    fn sub_assign(&mut self, other: Self) {
        todo!()
    }
}

impl<T: Scalar> MulAssign for Mat3x3<T> {
    fn mul_assign(&mut self, other: Self) {
        todo!()
    }
}

impl<T: Scalar> MulAssign<T> for Mat3x3<T> {
    fn mul_assign(&mut self, other: T) {
        todo!()
    }
}

impl<T: Scalar> DivAssign<T> for Mat3x3<T> {
    fn div_assign(&mut self, other: T) {
        todo!()
    }
}

impl<T: Scalar> RemAssign<T> for Mat3x3<T> {
    fn rem_assign(&mut self, other: T) {
        todo!()
    }
}

impl<T: Signed> Neg for Mat3x3<T> {
    type Output = Self;
    fn neg(self) -> Self {
        todo!()
    }
}

impl<T: Scalar> Index<usize> for Mat3x3<T> {
    type Output = Vec3<T>;
    fn index(&self, index: usize) -> &Self::Output {
        todo!()
    }
}

impl<T: Scalar> IndexMut<usize> for Mat3x3<T> {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        todo!()
    }
}
