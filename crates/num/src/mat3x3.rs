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
        Mat3x3 {
            x: m.x.extend(T::ZERO),
            y: m.y.extend(T::ZERO),
            z: Vec3 {
                x: T::ZERO,
                y: T::ZERO,
                z: T::ONE,
            },
        }
    }

    pub fn to_mat2x2(self) -> Mat2x2<T> {
        Mat2x2 {
            x: self.x.truncate(),
            y: self.y.truncate(),
        }
    }
}

impl<T: Float> Mat3x3<T> {
    pub fn from_rotation_x(radians: T) -> Self {
        let (s, c) = radians.sin_cos();
        Mat3x3 {
            x: Vec3 {
                x: T::ONE,
                y: T::ZERO,
                z: T::ZERO,
            },
            y: Vec3 {
                x: T::ZERO,
                y: c,
                z: s,
            },
            z: Vec3 {
                x: T::ZERO,
                y: -s,
                z: c,
            },
        }
    }

    pub fn from_rotation_y(radians: T) -> Self {
        let (s, c) = radians.sin_cos();
        Mat3x3 {
            x: Vec3 {
                x: c,
                y: T::ZERO,
                z: -s,
            },
            y: Vec3 {
                x: T::ZERO,
                y: T::ONE,
                z: T::ZERO,
            },
            z: Vec3 {
                x: s,
                y: T::ZERO,
                z: c,
            },
        }
    }

    pub fn from_rotation_z(radians: T) -> Self {
        let (s, c) = radians.sin_cos();
        Mat3x3 {
            x: Vec3 {
                x: c,
                y: s,
                z: T::ZERO,
            },
            y: Vec3 {
                x: -s,
                y: c,
                z: T::ZERO,
            },
            z: Vec3 {
                x: T::ZERO,
                y: T::ZERO,
                z: T::ONE,
            },
        }
    }

    pub fn from_axis_angle(axis: Vec3<T>, radians: T) -> Self {
        let (s, c) = radians.sin_cos();
        let t = T::ONE - c;
        let (x, y, z) = (axis.x, axis.y, axis.z);
        Mat3x3 {
            x: Vec3 {
                x: t * x * x + c,
                y: t * x * y + s * z,
                z: t * x * z - s * y,
            },
            y: Vec3 {
                x: t * x * y - s * z,
                y: t * y * y + c,
                z: t * y * z + s * x,
            },
            z: Vec3 {
                x: t * x * z + s * y,
                y: t * y * z - s * x,
                z: t * z * z + c,
            },
        }
    }

    pub fn from_quat(q: Quat<T>) -> Self {
        q.to_mat3x3()
    }

    pub fn to_quat(self) -> Quat<T> {
        Quat::from_mat3x3(self)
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

    fn from_fn(mut f: impl FnMut(usize) -> Self::Vector) -> Self {
        Mat3x3 {
            x: f(0),
            y: f(1),
            z: f(2),
        }
    }

    fn column(self, n: usize) -> Self::Vector {
        match n {
            0 => self.x,
            1 => self.y,
            2 => self.z,
            _ => panic!("column {n} out of bounds for Mat3x3"),
        }
    }

    fn transpose(self) -> Self {
        Mat3x3 {
            x: Vec3 {
                x: self.x.x,
                y: self.y.x,
                z: self.z.x,
            },
            y: Vec3 {
                x: self.x.y,
                y: self.y.y,
                z: self.z.y,
            },
            z: Vec3 {
                x: self.x.z,
                y: self.y.z,
                z: self.z.z,
            },
        }
    }

    fn determinant(self) -> Self::Scalar {
        let (a, b, c) = (self.x, self.y, self.z);
        a.x * (b.y * c.z - c.y * b.z) - b.x * (a.y * c.z - c.y * a.z)
            + c.x * (a.y * b.z - b.y * a.z)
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
        let (a, b, c) = (self.x, self.y, self.z);
        Some(Mat3x3 {
            x: Vec3 {
                x: (b.y * c.z - c.y * b.z) * inv_det,
                y: -(a.y * c.z - c.y * a.z) * inv_det,
                z: (a.y * b.z - b.y * a.z) * inv_det,
            },
            y: Vec3 {
                x: -(b.x * c.z - c.x * b.z) * inv_det,
                y: (a.x * c.z - c.x * a.z) * inv_det,
                z: -(a.x * b.z - b.x * a.z) * inv_det,
            },
            z: Vec3 {
                x: (b.x * c.y - c.x * b.y) * inv_det,
                y: -(a.x * c.y - c.x * a.y) * inv_det,
                z: (a.x * b.y - b.x * a.y) * inv_det,
            },
        })
    }
}

impl<T: Scalar> Add for Mat3x3<T> {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Mat3x3 {
            x: self.x + other.x,
            y: self.y + other.y,
            z: self.z + other.z,
        }
    }
}

impl<T: Scalar> Sub for Mat3x3<T> {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Mat3x3 {
            x: self.x - other.x,
            y: self.y - other.y,
            z: self.z - other.z,
        }
    }
}

impl<T: Scalar> Mul for Mat3x3<T> {
    type Output = Self;
    fn mul(self, other: Self) -> Self {
        Mat3x3 {
            x: self * other.x,
            y: self * other.y,
            z: self * other.z,
        }
    }
}

impl<T: Scalar> Mul<Vec3<T>> for Mat3x3<T> {
    type Output = Vec3<T>;
    fn mul(self, other: Vec3<T>) -> Vec3<T> {
        self.x * other.x + self.y * other.y + self.z * other.z
    }
}

impl<T: Scalar> Mul<T> for Mat3x3<T> {
    type Output = Self;
    fn mul(self, other: T) -> Self {
        Mat3x3 {
            x: self.x * other,
            y: self.y * other,
            z: self.z * other,
        }
    }
}

impl<T: Scalar> Div<T> for Mat3x3<T> {
    type Output = Self;
    fn div(self, other: T) -> Self {
        Mat3x3 {
            x: self.x / other,
            y: self.y / other,
            z: self.z / other,
        }
    }
}

impl<T: Scalar> Rem<T> for Mat3x3<T> {
    type Output = Self;
    fn rem(self, other: T) -> Self {
        Mat3x3 {
            x: self.x % other,
            y: self.y % other,
            z: self.z % other,
        }
    }
}

impl<T: Scalar> AddAssign for Mat3x3<T> {
    fn add_assign(&mut self, other: Self) {
        self.x += other.x;
        self.y += other.y;
        self.z += other.z;
    }
}

impl<T: Scalar> SubAssign for Mat3x3<T> {
    fn sub_assign(&mut self, other: Self) {
        self.x -= other.x;
        self.y -= other.y;
        self.z -= other.z;
    }
}

impl<T: Scalar> MulAssign for Mat3x3<T> {
    fn mul_assign(&mut self, other: Self) {
        *self = *self * other;
    }
}

impl<T: Scalar> MulAssign<T> for Mat3x3<T> {
    fn mul_assign(&mut self, other: T) {
        self.x *= other;
        self.y *= other;
        self.z *= other;
    }
}

impl<T: Scalar> DivAssign<T> for Mat3x3<T> {
    fn div_assign(&mut self, other: T) {
        self.x /= other;
        self.y /= other;
        self.z /= other;
    }
}

impl<T: Scalar> RemAssign<T> for Mat3x3<T> {
    fn rem_assign(&mut self, other: T) {
        self.x %= other;
        self.y %= other;
        self.z %= other;
    }
}

impl<T: Signed> Neg for Mat3x3<T> {
    type Output = Self;
    fn neg(self) -> Self {
        Mat3x3 {
            x: -self.x,
            y: -self.y,
            z: -self.z,
        }
    }
}

impl<T: Scalar> Index<usize> for Mat3x3<T> {
    type Output = Vec3<T>;
    fn index(&self, index: usize) -> &Self::Output {
        match index {
            0 => &self.x,
            1 => &self.y,
            2 => &self.z,
            _ => panic!("index {index} out of bounds for Mat3x3"),
        }
    }
}

impl<T: Scalar> IndexMut<usize> for Mat3x3<T> {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        match index {
            0 => &mut self.x,
            1 => &mut self.y,
            2 => &mut self.z,
            _ => panic!("index {index} out of bounds for Mat3x3"),
        }
    }
}
