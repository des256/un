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
        let (s, c) = radians.sin_cos();
        Mat2x2 {
            x: Vec2 { x: c, y: s },
            y: Vec2 { x: -s, y: c },
        }
    }
}

impl<T: Scalar> Matrix for Mat2x2<T> {
    type Scalar = T;
    type Vector = Vec2<T>;

    const IDENTITY: Self = Mat2x2 {
        x: Vec2::X,
        y: Vec2::Y,
    };

    fn from_fn(mut f: impl FnMut(usize) -> Self::Vector) -> Self {
        Mat2x2 { x: f(0), y: f(1) }
    }

    fn column(self, n: usize) -> Self::Vector {
        match n {
            0 => self.x,
            1 => self.y,
            _ => panic!("column {n} out of bounds for Mat2x2"),
        }
    }

    fn transpose(self) -> Self {
        Mat2x2 {
            x: Vec2 {
                x: self.x.x,
                y: self.y.x,
            },
            y: Vec2 {
                x: self.x.y,
                y: self.y.y,
            },
        }
    }

    fn determinant(self) -> Self::Scalar {
        self.x.x * self.y.y - self.y.x * self.x.y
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
        Some(Mat2x2 {
            x: Vec2 {
                x: self.y.y * inv_det,
                y: -self.x.y * inv_det,
            },
            y: Vec2 {
                x: -self.y.x * inv_det,
                y: self.x.x * inv_det,
            },
        })
    }
}

impl<T: Scalar> Add for Mat2x2<T> {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Mat2x2 {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

impl<T: Scalar> Sub for Mat2x2<T> {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Mat2x2 {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }
}

impl<T: Scalar> Mul for Mat2x2<T> {
    type Output = Self;
    fn mul(self, other: Self) -> Self {
        Mat2x2 {
            x: self * other.x,
            y: self * other.y,
        }
    }
}

impl<T: Scalar> Mul<Vec2<T>> for Mat2x2<T> {
    type Output = Vec2<T>;
    fn mul(self, other: Vec2<T>) -> Vec2<T> {
        self.x * other.x + self.y * other.y
    }
}

impl<T: Scalar> Mul<T> for Mat2x2<T> {
    type Output = Self;
    fn mul(self, other: T) -> Self {
        Mat2x2 {
            x: self.x * other,
            y: self.y * other,
        }
    }
}

impl<T: Scalar> Div<T> for Mat2x2<T> {
    type Output = Self;
    fn div(self, other: T) -> Self {
        Mat2x2 {
            x: self.x / other,
            y: self.y / other,
        }
    }
}

impl<T: Scalar> Rem<T> for Mat2x2<T> {
    type Output = Self;
    fn rem(self, other: T) -> Self {
        Mat2x2 {
            x: self.x % other,
            y: self.y % other,
        }
    }
}

impl<T: Scalar> AddAssign for Mat2x2<T> {
    fn add_assign(&mut self, other: Self) {
        self.x += other.x;
        self.y += other.y;
    }
}

impl<T: Scalar> SubAssign for Mat2x2<T> {
    fn sub_assign(&mut self, other: Self) {
        self.x -= other.x;
        self.y -= other.y;
    }
}

impl<T: Scalar> MulAssign for Mat2x2<T> {
    fn mul_assign(&mut self, other: Self) {
        *self = *self * other;
    }
}

impl<T: Scalar> MulAssign<T> for Mat2x2<T> {
    fn mul_assign(&mut self, other: T) {
        self.x *= other;
        self.y *= other;
    }
}

impl<T: Scalar> DivAssign<T> for Mat2x2<T> {
    fn div_assign(&mut self, other: T) {
        self.x /= other;
        self.y /= other;
    }
}

impl<T: Scalar> RemAssign<T> for Mat2x2<T> {
    fn rem_assign(&mut self, other: T) {
        self.x %= other;
        self.y %= other;
    }
}

impl<T: Signed> Neg for Mat2x2<T> {
    type Output = Self;
    fn neg(self) -> Self {
        Mat2x2 {
            x: -self.x,
            y: -self.y,
        }
    }
}

impl<T: Scalar> Index<usize> for Mat2x2<T> {
    type Output = Vec2<T>;
    fn index(&self, index: usize) -> &Self::Output {
        match index {
            0 => &self.x,
            1 => &self.y,
            _ => panic!("index {index} out of bounds for Mat2x2"),
        }
    }
}

impl<T: Scalar> IndexMut<usize> for Mat2x2<T> {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        match index {
            0 => &mut self.x,
            1 => &mut self.y,
            _ => panic!("index {index} out of bounds for Mat2x2"),
        }
    }
}
