use {
    crate::{Float, Mat3x3, Mat4x4, Vec3, Vec4},
    std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign},
};

#[repr(C)]
#[derive(Copy, Clone, PartialEq, Default, Debug)]
pub struct Quat<T> {
    pub x: T,
    pub y: T,
    pub z: T,
    pub w: T,
}

impl<T: Float> Quat<T> {
    pub const IDENTITY: Self = Quat {
        x: T::ZERO,
        y: T::ZERO,
        z: T::ZERO,
        w: T::ONE,
    };

    pub fn from_vec4(v: Vec4<T>) -> Self {
        todo!()
    }

    pub fn to_vec4(self) -> Vec4<T> {
        todo!()
    }

    pub fn from_axis_angle(axis: Vec3<T>, radians: T) -> Self {
        todo!()
    }

    pub fn to_axis_angle(self) -> (Vec3<T>, T) {
        todo!()
    }

    pub fn from_rotation_x(radians: T) -> Self {
        todo!()
    }

    pub fn from_rotation_y(radians: T) -> Self {
        todo!()
    }

    pub fn from_rotation_z(radians: T) -> Self {
        todo!()
    }

    pub fn from_mat3x3(m: Mat3x3<T>) -> Self {
        todo!()
    }

    pub fn to_mat3x3(self) -> Mat3x3<T> {
        todo!()
    }

    pub fn to_mat4x4(self) -> Mat4x4<T> {
        todo!()
    }

    pub fn dot(self, other: Self) -> T {
        todo!()
    }

    pub fn length(self) -> T {
        todo!()
    }

    pub fn length_squared(self) -> T {
        todo!()
    }

    pub fn normalize(self) -> Self {
        todo!()
    }

    pub fn conj(self) -> Self {
        todo!()
    }

    pub fn inverse(self) -> Self {
        todo!()
    }

    pub fn lerp(self, other: Self, t: T) -> Self {
        todo!()
    }

    pub fn slerp(self, other: Self, t: T) -> Self {
        todo!()
    }

    pub fn is_nan(self) -> bool {
        todo!()
    }

    pub fn is_finite(self) -> bool {
        todo!()
    }
}

impl<T: Float> Add for Quat<T> {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        todo!()
    }
}

impl<T: Float> Sub for Quat<T> {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        todo!()
    }
}

impl<T: Float> Mul for Quat<T> {
    type Output = Self;
    fn mul(self, other: Self) -> Self {
        todo!()
    }
}

impl<T: Float> Mul<Vec3<T>> for Quat<T> {
    type Output = Vec3<T>;
    fn mul(self, other: Vec3<T>) -> Vec3<T> {
        todo!()
    }
}

impl<T: Float> Mul<T> for Quat<T> {
    type Output = Self;
    fn mul(self, other: T) -> Self {
        todo!()
    }
}

impl<T: Float> Div<T> for Quat<T> {
    type Output = Self;
    fn div(self, other: T) -> Self {
        todo!()
    }
}

impl<T: Float> AddAssign for Quat<T> {
    fn add_assign(&mut self, other: Self) {
        todo!()
    }
}

impl<T: Float> SubAssign for Quat<T> {
    fn sub_assign(&mut self, other: Self) {
        todo!()
    }
}

impl<T: Float> MulAssign for Quat<T> {
    fn mul_assign(&mut self, other: Self) {
        todo!()
    }
}

impl<T: Float> MulAssign<T> for Quat<T> {
    fn mul_assign(&mut self, other: T) {
        todo!()
    }
}

impl<T: Float> DivAssign<T> for Quat<T> {
    fn div_assign(&mut self, other: T) {
        todo!()
    }
}

impl<T: Float> Neg for Quat<T> {
    type Output = Self;
    fn neg(self) -> Self {
        todo!()
    }
}
