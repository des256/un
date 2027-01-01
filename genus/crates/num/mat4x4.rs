use {
    crate::{Float, Mat3x3, Matrix, Quat, Scalar, Signed, Vec3, Vec4},
    std::ops::{
        Add, AddAssign, Div, DivAssign, Index, IndexMut, Mul, MulAssign, Neg, Rem, RemAssign, Sub,
        SubAssign,
    },
};

#[repr(C)]
#[derive(Copy, Clone, PartialEq, Default, Debug)]
pub struct Mat4x4<T> {
    pub x: Vec4<T>,
    pub y: Vec4<T>,
    pub z: Vec4<T>,
    pub w: Vec4<T>,
}

impl<T: Scalar> Mat4x4<T> {
    pub fn from_mat3x3(m: Mat3x3<T>) -> Self {
        todo!()
    }

    pub fn to_mat3x3(self) -> Mat3x3<T> {
        todo!()
    }

    pub fn from_translation(translation: Vec3<T>) -> Self {
        todo!()
    }

    pub fn from_scale(scale: Vec3<T>) -> Self {
        todo!()
    }
}

impl<T: Float> Mat4x4<T> {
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

    pub fn look_at(eye: Vec3<T>, target: Vec3<T>, up: Vec3<T>) -> Self {
        todo!()
    }

    pub fn perspective(fov_y: T, aspect: T, near: T, far: T) -> Self {
        todo!()
    }

    pub fn orthographic(left: T, right: T, bottom: T, top: T, near: T, far: T) -> Self {
        todo!()
    }
}

impl<T: Scalar> Matrix for Mat4x4<T> {
    type Scalar = T;
    type Vector = Vec4<T>;

    const IDENTITY: Self = Mat4x4 {
        x: Vec4::X,
        y: Vec4::Y,
        z: Vec4::Z,
        w: Vec4::W,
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

impl<T: Scalar> Add for Mat4x4<T> {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        todo!()
    }
}

impl<T: Scalar> Sub for Mat4x4<T> {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        todo!()
    }
}

impl<T: Scalar> Mul for Mat4x4<T> {
    type Output = Self;
    fn mul(self, other: Self) -> Self {
        todo!()
    }
}

impl<T: Scalar> Mul<Vec4<T>> for Mat4x4<T> {
    type Output = Vec4<T>;
    fn mul(self, other: Vec4<T>) -> Vec4<T> {
        todo!()
    }
}

impl<T: Scalar> Mul<T> for Mat4x4<T> {
    type Output = Self;
    fn mul(self, other: T) -> Self {
        todo!()
    }
}

impl<T: Scalar> Div<T> for Mat4x4<T> {
    type Output = Self;
    fn div(self, other: T) -> Self {
        todo!()
    }
}

impl<T: Scalar> Rem<T> for Mat4x4<T> {
    type Output = Self;
    fn rem(self, other: T) -> Self {
        todo!()
    }
}

impl<T: Scalar> AddAssign for Mat4x4<T> {
    fn add_assign(&mut self, other: Self) {
        todo!()
    }
}

impl<T: Scalar> SubAssign for Mat4x4<T> {
    fn sub_assign(&mut self, other: Self) {
        todo!()
    }
}

impl<T: Scalar> MulAssign for Mat4x4<T> {
    fn mul_assign(&mut self, other: Self) {
        todo!()
    }
}

impl<T: Scalar> MulAssign<T> for Mat4x4<T> {
    fn mul_assign(&mut self, other: T) {
        todo!()
    }
}

impl<T: Scalar> DivAssign<T> for Mat4x4<T> {
    fn div_assign(&mut self, other: T) {
        todo!()
    }
}

impl<T: Scalar> RemAssign<T> for Mat4x4<T> {
    fn rem_assign(&mut self, other: T) {
        todo!()
    }
}

impl<T: Signed> Neg for Mat4x4<T> {
    type Output = Self;
    fn neg(self) -> Self {
        todo!()
    }
}

impl<T: Scalar> Index<usize> for Mat4x4<T> {
    type Output = Vec4<T>;
    fn index(&self, index: usize) -> &Self::Output {
        todo!()
    }
}

impl<T: Scalar> IndexMut<usize> for Mat4x4<T> {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        todo!()
    }
}
