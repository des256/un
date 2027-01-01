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
        Mat4x4 {
            x: m.x.extend(T::ZERO),
            y: m.y.extend(T::ZERO),
            z: m.z.extend(T::ZERO),
            w: Vec4 {
                x: T::ZERO,
                y: T::ZERO,
                z: T::ZERO,
                w: T::ONE,
            },
        }
    }

    pub fn to_mat3x3(self) -> Mat3x3<T> {
        Mat3x3 {
            x: self.x.truncate(),
            y: self.y.truncate(),
            z: self.z.truncate(),
        }
    }

    pub fn from_translation(translation: Vec3<T>) -> Self {
        let id = Self::IDENTITY;
        Mat4x4 {
            x: id.x,
            y: id.y,
            z: id.z,
            w: translation.extend(T::ONE),
        }
    }

    pub fn from_scale(scale: Vec3<T>) -> Self {
        Self::from_diagonal(scale.extend(T::ONE))
    }
}

impl<T: Float> Mat4x4<T> {
    pub fn from_rotation_x(radians: T) -> Self {
        Mat4x4::from_mat3x3(Mat3x3::from_rotation_x(radians))
    }

    pub fn from_rotation_y(radians: T) -> Self {
        Mat4x4::from_mat3x3(Mat3x3::from_rotation_y(radians))
    }

    pub fn from_rotation_z(radians: T) -> Self {
        Mat4x4::from_mat3x3(Mat3x3::from_rotation_z(radians))
    }

    pub fn from_axis_angle(axis: Vec3<T>, radians: T) -> Self {
        Mat4x4::from_mat3x3(Mat3x3::from_axis_angle(axis, radians))
    }

    pub fn from_quat(q: Quat<T>) -> Self {
        q.to_mat4x4()
    }

    pub fn look_at(eye: Vec3<T>, target: Vec3<T>, up: Vec3<T>) -> Self {
        use crate::Vector;
        let f = (target - eye).normalize();
        let r = f.cross(up).normalize();
        let u = r.cross(f);
        Mat4x4 {
            x: Vec4 {
                x: r.x,
                y: u.x,
                z: -f.x,
                w: T::ZERO,
            },
            y: Vec4 {
                x: r.y,
                y: u.y,
                z: -f.y,
                w: T::ZERO,
            },
            z: Vec4 {
                x: r.z,
                y: u.z,
                z: -f.z,
                w: T::ZERO,
            },
            w: Vec4 {
                x: -r.dot(eye),
                y: -u.dot(eye),
                z: f.dot(eye),
                w: T::ONE,
            },
        }
    }

    pub fn perspective(fov_y: T, aspect: T, near: T, far: T) -> Self {
        let h = (fov_y / T::TWO).tan().recip();
        let d = far / (near - far);
        Mat4x4 {
            x: Vec4 {
                x: h / aspect,
                y: T::ZERO,
                z: T::ZERO,
                w: T::ZERO,
            },
            y: Vec4 {
                x: T::ZERO,
                y: h,
                z: T::ZERO,
                w: T::ZERO,
            },
            z: Vec4 {
                x: T::ZERO,
                y: T::ZERO,
                z: d,
                w: -T::ONE,
            },
            w: Vec4 {
                x: T::ZERO,
                y: T::ZERO,
                z: d * near,
                w: T::ZERO,
            },
        }
    }

    pub fn orthographic(left: T, right: T, bottom: T, top: T, near: T, far: T) -> Self {
        let w = (right - left).recip();
        let h = (top - bottom).recip();
        let d = (near - far).recip();
        Mat4x4 {
            x: Vec4 {
                x: T::TWO * w,
                y: T::ZERO,
                z: T::ZERO,
                w: T::ZERO,
            },
            y: Vec4 {
                x: T::ZERO,
                y: T::TWO * h,
                z: T::ZERO,
                w: T::ZERO,
            },
            z: Vec4 {
                x: T::ZERO,
                y: T::ZERO,
                z: d,
                w: T::ZERO,
            },
            w: Vec4 {
                x: -(right + left) * w,
                y: -(top + bottom) * h,
                z: d * near,
                w: T::ONE,
            },
        }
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

    fn from_fn(mut f: impl FnMut(usize) -> Self::Vector) -> Self {
        Mat4x4 {
            x: f(0),
            y: f(1),
            z: f(2),
            w: f(3),
        }
    }

    fn column(self, n: usize) -> Self::Vector {
        match n {
            0 => self.x,
            1 => self.y,
            2 => self.z,
            3 => self.w,
            _ => panic!("column {n} out of bounds for Mat4x4"),
        }
    }

    fn transpose(self) -> Self {
        Mat4x4 {
            x: Vec4 {
                x: self.x.x,
                y: self.y.x,
                z: self.z.x,
                w: self.w.x,
            },
            y: Vec4 {
                x: self.x.y,
                y: self.y.y,
                z: self.z.y,
                w: self.w.y,
            },
            z: Vec4 {
                x: self.x.z,
                y: self.y.z,
                z: self.z.z,
                w: self.w.z,
            },
            w: Vec4 {
                x: self.x.w,
                y: self.y.w,
                z: self.z.w,
                w: self.w.w,
            },
        }
    }

    fn determinant(self) -> Self::Scalar {
        let (a, b, c, d) = (self.x, self.y, self.z, self.w);

        let m00 = b.y * (c.z * d.w - d.z * c.w) - c.y * (b.z * d.w - d.z * b.w)
            + d.y * (b.z * c.w - c.z * b.w);
        let m01 = a.y * (c.z * d.w - d.z * c.w) - c.y * (a.z * d.w - d.z * a.w)
            + d.y * (a.z * c.w - c.z * a.w);
        let m02 = a.y * (b.z * d.w - d.z * b.w) - b.y * (a.z * d.w - d.z * a.w)
            + d.y * (a.z * b.w - b.z * a.w);
        let m03 = a.y * (b.z * c.w - c.z * b.w) - b.y * (a.z * c.w - c.z * a.w)
            + c.y * (a.z * b.w - b.z * a.w);

        a.x * m00 - b.x * m01 + c.x * m02 - d.x * m03
    }

    fn inverse(self) -> Option<Self>
    where
        Self::Scalar: Float,
    {
        let det = self.determinant();
        if det == T::ZERO || !det.is_finite() {
            return None;
        }
        let inv_det = det.recip();
        let (a, b, c, d) = (self.x, self.y, self.z, self.w);

        // inv.column(j)[i] = (-1)^(i+j) * M_{j,i} / det
        // where M_{j,i} = det(submatrix deleting row j, col i from self)

        // col 0 of inverse (j=0): minors M_{0,i} for i=0..3
        let m00 = b.y * (c.z * d.w - d.z * c.w) - c.y * (b.z * d.w - d.z * b.w)
            + d.y * (b.z * c.w - c.z * b.w);
        let m01 = a.y * (c.z * d.w - d.z * c.w) - c.y * (a.z * d.w - d.z * a.w)
            + d.y * (a.z * c.w - c.z * a.w);
        let m02 = a.y * (b.z * d.w - d.z * b.w) - b.y * (a.z * d.w - d.z * a.w)
            + d.y * (a.z * b.w - b.z * a.w);
        let m03 = a.y * (b.z * c.w - c.z * b.w) - b.y * (a.z * c.w - c.z * a.w)
            + c.y * (a.z * b.w - b.z * a.w);

        // col 1 of inverse (j=1): minors M_{1,i} for i=0..3
        let m10 = b.x * (c.z * d.w - d.z * c.w) - c.x * (b.z * d.w - d.z * b.w)
            + d.x * (b.z * c.w - c.z * b.w);
        let m11 = a.x * (c.z * d.w - d.z * c.w) - c.x * (a.z * d.w - d.z * a.w)
            + d.x * (a.z * c.w - c.z * a.w);
        let m12 = a.x * (b.z * d.w - d.z * b.w) - b.x * (a.z * d.w - d.z * a.w)
            + d.x * (a.z * b.w - b.z * a.w);
        let m13 = a.x * (b.z * c.w - c.z * b.w) - b.x * (a.z * c.w - c.z * a.w)
            + c.x * (a.z * b.w - b.z * a.w);

        // col 2 of inverse (j=2): minors M_{2,i} for i=0..3
        let m20 = b.x * (c.y * d.w - d.y * c.w) - c.x * (b.y * d.w - d.y * b.w)
            + d.x * (b.y * c.w - c.y * b.w);
        let m21 = a.x * (c.y * d.w - d.y * c.w) - c.x * (a.y * d.w - d.y * a.w)
            + d.x * (a.y * c.w - c.y * a.w);
        let m22 = a.x * (b.y * d.w - d.y * b.w) - b.x * (a.y * d.w - d.y * a.w)
            + d.x * (a.y * b.w - b.y * a.w);
        let m23 = a.x * (b.y * c.w - c.y * b.w) - b.x * (a.y * c.w - c.y * a.w)
            + c.x * (a.y * b.w - b.y * a.w);

        // col 3 of inverse (j=3): minors M_{3,i} for i=0..3
        let m30 = b.x * (c.y * d.z - d.y * c.z) - c.x * (b.y * d.z - d.y * b.z)
            + d.x * (b.y * c.z - c.y * b.z);
        let m31 = a.x * (c.y * d.z - d.y * c.z) - c.x * (a.y * d.z - d.y * a.z)
            + d.x * (a.y * c.z - c.y * a.z);
        let m32 = a.x * (b.y * d.z - d.y * b.z) - b.x * (a.y * d.z - d.y * a.z)
            + d.x * (a.y * b.z - b.y * a.z);
        let m33 = a.x * (b.y * c.z - c.y * b.z) - b.x * (a.y * c.z - c.y * a.z)
            + c.x * (a.y * b.z - b.y * a.z);

        Some(Mat4x4 {
            x: Vec4 {
                x: m00 * inv_det,
                y: -m01 * inv_det,
                z: m02 * inv_det,
                w: -m03 * inv_det,
            },
            y: Vec4 {
                x: -m10 * inv_det,
                y: m11 * inv_det,
                z: -m12 * inv_det,
                w: m13 * inv_det,
            },
            z: Vec4 {
                x: m20 * inv_det,
                y: -m21 * inv_det,
                z: m22 * inv_det,
                w: -m23 * inv_det,
            },
            w: Vec4 {
                x: -m30 * inv_det,
                y: m31 * inv_det,
                z: -m32 * inv_det,
                w: m33 * inv_det,
            },
        })
    }
}

impl<T: Scalar> Add for Mat4x4<T> {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Mat4x4 {
            x: self.x + other.x,
            y: self.y + other.y,
            z: self.z + other.z,
            w: self.w + other.w,
        }
    }
}

impl<T: Scalar> Sub for Mat4x4<T> {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Mat4x4 {
            x: self.x - other.x,
            y: self.y - other.y,
            z: self.z - other.z,
            w: self.w - other.w,
        }
    }
}

impl<T: Scalar> Mul for Mat4x4<T> {
    type Output = Self;
    fn mul(self, other: Self) -> Self {
        Mat4x4 {
            x: self * other.x,
            y: self * other.y,
            z: self * other.z,
            w: self * other.w,
        }
    }
}

impl<T: Scalar> Mul<Vec4<T>> for Mat4x4<T> {
    type Output = Vec4<T>;
    fn mul(self, other: Vec4<T>) -> Vec4<T> {
        self.x * other.x + self.y * other.y + self.z * other.z + self.w * other.w
    }
}

impl<T: Scalar> Mul<T> for Mat4x4<T> {
    type Output = Self;
    fn mul(self, other: T) -> Self {
        Mat4x4 {
            x: self.x * other,
            y: self.y * other,
            z: self.z * other,
            w: self.w * other,
        }
    }
}

impl<T: Scalar> Div<T> for Mat4x4<T> {
    type Output = Self;
    fn div(self, other: T) -> Self {
        Mat4x4 {
            x: self.x / other,
            y: self.y / other,
            z: self.z / other,
            w: self.w / other,
        }
    }
}

impl<T: Scalar> Rem<T> for Mat4x4<T> {
    type Output = Self;
    fn rem(self, other: T) -> Self {
        Mat4x4 {
            x: self.x % other,
            y: self.y % other,
            z: self.z % other,
            w: self.w % other,
        }
    }
}

impl<T: Scalar> AddAssign for Mat4x4<T> {
    fn add_assign(&mut self, other: Self) {
        self.x += other.x;
        self.y += other.y;
        self.z += other.z;
        self.w += other.w;
    }
}

impl<T: Scalar> SubAssign for Mat4x4<T> {
    fn sub_assign(&mut self, other: Self) {
        self.x -= other.x;
        self.y -= other.y;
        self.z -= other.z;
        self.w -= other.w;
    }
}

impl<T: Scalar> MulAssign for Mat4x4<T> {
    fn mul_assign(&mut self, other: Self) {
        *self = *self * other;
    }
}

impl<T: Scalar> MulAssign<T> for Mat4x4<T> {
    fn mul_assign(&mut self, other: T) {
        self.x *= other;
        self.y *= other;
        self.z *= other;
        self.w *= other;
    }
}

impl<T: Scalar> DivAssign<T> for Mat4x4<T> {
    fn div_assign(&mut self, other: T) {
        self.x /= other;
        self.y /= other;
        self.z /= other;
        self.w /= other;
    }
}

impl<T: Scalar> RemAssign<T> for Mat4x4<T> {
    fn rem_assign(&mut self, other: T) {
        self.x %= other;
        self.y %= other;
        self.z %= other;
        self.w %= other;
    }
}

impl<T: Signed> Neg for Mat4x4<T> {
    type Output = Self;
    fn neg(self) -> Self {
        Mat4x4 {
            x: -self.x,
            y: -self.y,
            z: -self.z,
            w: -self.w,
        }
    }
}

impl<T: Scalar> Index<usize> for Mat4x4<T> {
    type Output = Vec4<T>;
    fn index(&self, index: usize) -> &Self::Output {
        match index {
            0 => &self.x,
            1 => &self.y,
            2 => &self.z,
            3 => &self.w,
            _ => panic!("index {index} out of bounds for Mat4x4"),
        }
    }
}

impl<T: Scalar> IndexMut<usize> for Mat4x4<T> {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        match index {
            0 => &mut self.x,
            1 => &mut self.y,
            2 => &mut self.z,
            3 => &mut self.w,
            _ => panic!("index {index} out of bounds for Mat4x4"),
        }
    }
}
