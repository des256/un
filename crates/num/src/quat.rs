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
        Quat {
            x: v.x,
            y: v.y,
            z: v.z,
            w: v.w,
        }
    }

    pub fn to_vec4(self) -> Vec4<T> {
        Vec4 {
            x: self.x,
            y: self.y,
            z: self.z,
            w: self.w,
        }
    }

    pub fn from_axis_angle(axis: Vec3<T>, radians: T) -> Self {
        let h = radians / T::TWO;
        let s = h.sin();
        Quat {
            x: axis.x * s,
            y: axis.y * s,
            z: axis.z * s,
            w: h.cos(),
        }
    }

    pub fn to_axis_angle(self) -> (Vec3<T>, T) {
        let s = (self.x * self.x + self.y * self.y + self.z * self.z).sqrt();
        if s == T::ZERO {
            (Vec3::X, T::ZERO)
        } else {
            (
                Vec3 {
                    x: self.x / s,
                    y: self.y / s,
                    z: self.z / s,
                },
                T::TWO * s.atan2(self.w),
            )
        }
    }

    pub fn from_rotation_x(radians: T) -> Self {
        Self::from_axis_angle(Vec3::X, radians)
    }

    pub fn from_rotation_y(radians: T) -> Self {
        Self::from_axis_angle(Vec3::Y, radians)
    }

    pub fn from_rotation_z(radians: T) -> Self {
        Self::from_axis_angle(Vec3::Z, radians)
    }

    pub fn from_mat3x3(m: Mat3x3<T>) -> Self {
        let t = m.x.x + m.y.y + m.z.z;
        if t > T::ZERO {
            let s = (t + T::ONE).sqrt() * T::TWO;
            Quat {
                x: (m.y.z - m.z.y) / s,
                y: (m.z.x - m.x.z) / s,
                z: (m.x.y - m.y.x) / s,
                w: s / (T::TWO * T::TWO),
            }
        } else if m.x.x > m.y.y && m.x.x > m.z.z {
            let s = (T::ONE + m.x.x - m.y.y - m.z.z).sqrt() * T::TWO;
            Quat {
                x: s / (T::TWO * T::TWO),
                y: (m.y.x + m.x.y) / s,
                z: (m.z.x + m.x.z) / s,
                w: (m.y.z - m.z.y) / s,
            }
        } else if m.y.y > m.z.z {
            let s = (T::ONE + m.y.y - m.x.x - m.z.z).sqrt() * T::TWO;
            Quat {
                x: (m.y.x + m.x.y) / s,
                y: s / (T::TWO * T::TWO),
                z: (m.z.y + m.y.z) / s,
                w: (m.z.x - m.x.z) / s,
            }
        } else {
            let s = (T::ONE + m.z.z - m.x.x - m.y.y).sqrt() * T::TWO;
            Quat {
                x: (m.z.x + m.x.z) / s,
                y: (m.z.y + m.y.z) / s,
                z: s / (T::TWO * T::TWO),
                w: (m.x.y - m.y.x) / s,
            }
        }
    }

    pub fn to_mat3x3(self) -> Mat3x3<T> {
        let (x, y, z, w) = (self.x, self.y, self.z, self.w);
        Mat3x3 {
            x: Vec3 {
                x: T::ONE - T::TWO * (y * y + z * z),
                y: T::TWO * (x * y + w * z),
                z: T::TWO * (x * z - w * y),
            },
            y: Vec3 {
                x: T::TWO * (x * y - w * z),
                y: T::ONE - T::TWO * (x * x + z * z),
                z: T::TWO * (y * z + w * x),
            },
            z: Vec3 {
                x: T::TWO * (x * z + w * y),
                y: T::TWO * (y * z - w * x),
                z: T::ONE - T::TWO * (x * x + y * y),
            },
        }
    }

    pub fn to_mat4x4(self) -> Mat4x4<T> {
        Mat4x4::from_mat3x3(self.to_mat3x3())
    }

    pub fn dot(self, other: Self) -> T {
        self.x * other.x + self.y * other.y + self.z * other.z + self.w * other.w
    }

    pub fn length_squared(self) -> T {
        self.dot(self)
    }

    pub fn length(self) -> T {
        self.length_squared().sqrt()
    }

    pub fn normalize(self) -> Self {
        self / self.length()
    }

    pub fn conj(self) -> Self {
        Quat {
            x: -self.x,
            y: -self.y,
            z: -self.z,
            w: self.w,
        }
    }

    pub fn inverse(self) -> Self {
        self.conj() / self.length_squared()
    }

    pub fn lerp(self, other: Self, t: T) -> Self {
        self * (T::ONE - t) + other * t
    }

    pub fn slerp(self, other: Self, t: T) -> Self {
        let mut d = self.dot(other);
        let b;
        if d < T::ZERO {
            d = -d;
            b = -other;
        } else {
            b = other;
        }
        let a = d.clamp(-T::ONE, T::ONE).acos();
        let s = a.sin();
        if s == T::ZERO {
            self
        } else {
            self * (((T::ONE - t) * a).sin() / s) + b * ((t * a).sin() / s)
        }
    }

    pub fn is_nan(self) -> bool {
        self.x.is_nan() || self.y.is_nan() || self.z.is_nan() || self.w.is_nan()
    }

    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite() && self.w.is_finite()
    }
}

impl<T: Float> Add for Quat<T> {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Quat {
            x: self.x + other.x,
            y: self.y + other.y,
            z: self.z + other.z,
            w: self.w + other.w,
        }
    }
}

impl<T: Float> Sub for Quat<T> {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Quat {
            x: self.x - other.x,
            y: self.y - other.y,
            z: self.z - other.z,
            w: self.w - other.w,
        }
    }
}

impl<T: Float> Mul for Quat<T> {
    type Output = Self;
    fn mul(self, other: Self) -> Self {
        Quat {
            x: self.w * other.x + self.x * other.w + self.y * other.z - self.z * other.y,
            y: self.w * other.y - self.x * other.z + self.y * other.w + self.z * other.x,
            z: self.w * other.z + self.x * other.y - self.y * other.x + self.z * other.w,
            w: self.w * other.w - self.x * other.x - self.y * other.y - self.z * other.z,
        }
    }
}

impl<T: Float> Mul<Vec3<T>> for Quat<T> {
    type Output = Vec3<T>;
    fn mul(self, other: Vec3<T>) -> Vec3<T> {
        let u = Vec3 {
            x: self.x,
            y: self.y,
            z: self.z,
        };
        let tt = u.cross(other) * T::TWO;
        other + tt * self.w + u.cross(tt)
    }
}

impl<T: Float> Mul<T> for Quat<T> {
    type Output = Self;
    fn mul(self, other: T) -> Self {
        Quat {
            x: self.x * other,
            y: self.y * other,
            z: self.z * other,
            w: self.w * other,
        }
    }
}

impl<T: Float> Div<T> for Quat<T> {
    type Output = Self;
    fn div(self, other: T) -> Self {
        Quat {
            x: self.x / other,
            y: self.y / other,
            z: self.z / other,
            w: self.w / other,
        }
    }
}

impl<T: Float> AddAssign for Quat<T> {
    fn add_assign(&mut self, other: Self) {
        *self = *self + other;
    }
}

impl<T: Float> SubAssign for Quat<T> {
    fn sub_assign(&mut self, other: Self) {
        *self = *self - other;
    }
}

impl<T: Float> MulAssign for Quat<T> {
    fn mul_assign(&mut self, other: Self) {
        *self = *self * other;
    }
}

impl<T: Float> MulAssign<T> for Quat<T> {
    fn mul_assign(&mut self, other: T) {
        *self = *self * other;
    }
}

impl<T: Float> DivAssign<T> for Quat<T> {
    fn div_assign(&mut self, other: T) {
        *self = *self / other;
    }
}

impl<T: Float> Neg for Quat<T> {
    type Output = Self;
    fn neg(self) -> Self {
        Quat {
            x: -self.x,
            y: -self.y,
            z: -self.z,
            w: -self.w,
        }
    }
}
