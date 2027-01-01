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
        Vec4 {
            x: self.x,
            y: self.y,
            z: self.z,
            w,
        }
    }

    pub fn truncate(self) -> Vec2<T> {
        Vec2 {
            x: self.x,
            y: self.y,
        }
    }
}

impl<T: Signed> Vec3<T> {
    pub fn cross(self, other: Self) -> Self {
        Vec3 {
            x: self.y * other.z - self.z * other.y,
            y: self.z * other.x - self.x * other.z,
            z: self.x * other.y - self.y * other.x,
        }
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

    fn from_fn(mut f: impl FnMut(usize) -> T) -> Self {
        Vec3 {
            x: f(0),
            y: f(1),
            z: f(2),
        }
    }
    fn map(self, mut f: impl FnMut(T) -> T) -> Self {
        Vec3 {
            x: f(self.x),
            y: f(self.y),
            z: f(self.z),
        }
    }
    fn zip(self, other: Self, mut f: impl FnMut(T, T) -> T) -> Self {
        Vec3 {
            x: f(self.x, other.x),
            y: f(self.y, other.y),
            z: f(self.z, other.z),
        }
    }
    fn fold<A>(self, init: A, mut f: impl FnMut(A, T) -> A) -> A {
        let acc = f(init, self.x);
        let acc = f(acc, self.y);
        f(acc, self.z)
    }
    fn compare(self, other: Self, mut f: impl FnMut(T, T) -> bool) -> Self::Mask {
        Vec3 {
            x: f(self.x, other.x),
            y: f(self.y, other.y),
            z: f(self.z, other.z),
        }
    }
    fn select(mask: Self::Mask, a: Self, b: Self) -> Self {
        Vec3 {
            x: if mask.x { a.x } else { b.x },
            y: if mask.y { a.y } else { b.y },
            z: if mask.z { a.z } else { b.z },
        }
    }
}

impl<T: Scalar> Add for Vec3<T> {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Vec3 {
            x: self.x + other.x,
            y: self.y + other.y,
            z: self.z + other.z,
        }
    }
}

impl<T: Scalar> Sub for Vec3<T> {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Vec3 {
            x: self.x - other.x,
            y: self.y - other.y,
            z: self.z - other.z,
        }
    }
}

impl<T: Scalar> Mul for Vec3<T> {
    type Output = Self;
    fn mul(self, other: Self) -> Self {
        Vec3 {
            x: self.x * other.x,
            y: self.y * other.y,
            z: self.z * other.z,
        }
    }
}

impl<T: Scalar> Div for Vec3<T> {
    type Output = Self;
    fn div(self, other: Self) -> Self {
        Vec3 {
            x: self.x / other.x,
            y: self.y / other.y,
            z: self.z / other.z,
        }
    }
}

impl<T: Scalar> Rem for Vec3<T> {
    type Output = Self;
    fn rem(self, other: Self) -> Self {
        Vec3 {
            x: self.x % other.x,
            y: self.y % other.y,
            z: self.z % other.z,
        }
    }
}

impl<T: Scalar> AddAssign for Vec3<T> {
    fn add_assign(&mut self, other: Self) {
        self.x += other.x;
        self.y += other.y;
        self.z += other.z;
    }
}

impl<T: Scalar> SubAssign for Vec3<T> {
    fn sub_assign(&mut self, other: Self) {
        self.x -= other.x;
        self.y -= other.y;
        self.z -= other.z;
    }
}

impl<T: Scalar> MulAssign for Vec3<T> {
    fn mul_assign(&mut self, other: Self) {
        self.x *= other.x;
        self.y *= other.y;
        self.z *= other.z;
    }
}

impl<T: Scalar> DivAssign for Vec3<T> {
    fn div_assign(&mut self, other: Self) {
        self.x /= other.x;
        self.y /= other.y;
        self.z /= other.z;
    }
}

impl<T: Scalar> RemAssign for Vec3<T> {
    fn rem_assign(&mut self, other: Self) {
        self.x %= other.x;
        self.y %= other.y;
        self.z %= other.z;
    }
}

impl<T: Scalar> Mul<T> for Vec3<T> {
    type Output = Self;
    fn mul(self, other: T) -> Self {
        Vec3 {
            x: self.x * other,
            y: self.y * other,
            z: self.z * other,
        }
    }
}

impl<T: Scalar> Div<T> for Vec3<T> {
    type Output = Self;
    fn div(self, other: T) -> Self {
        Vec3 {
            x: self.x / other,
            y: self.y / other,
            z: self.z / other,
        }
    }
}

impl<T: Scalar> Rem<T> for Vec3<T> {
    type Output = Self;
    fn rem(self, other: T) -> Self {
        Vec3 {
            x: self.x % other,
            y: self.y % other,
            z: self.z % other,
        }
    }
}

impl<T: Scalar> MulAssign<T> for Vec3<T> {
    fn mul_assign(&mut self, other: T) {
        self.x *= other;
        self.y *= other;
        self.z *= other;
    }
}

impl<T: Scalar> DivAssign<T> for Vec3<T> {
    fn div_assign(&mut self, other: T) {
        self.x /= other;
        self.y /= other;
        self.z /= other;
    }
}

impl<T: Scalar> RemAssign<T> for Vec3<T> {
    fn rem_assign(&mut self, other: T) {
        self.x %= other;
        self.y %= other;
        self.z %= other;
    }
}

impl<T> Index<usize> for Vec3<T> {
    type Output = T;
    fn index(&self, index: usize) -> &Self::Output {
        match index {
            0 => &self.x,
            1 => &self.y,
            2 => &self.z,
            _ => panic!("index {index} out of bounds for Vec3"),
        }
    }
}

impl<T> IndexMut<usize> for Vec3<T> {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        match index {
            0 => &mut self.x,
            1 => &mut self.y,
            2 => &mut self.z,
            _ => panic!("index {index} out of bounds for Vec3"),
        }
    }
}

impl<T: Signed> Neg for Vec3<T> {
    type Output = Self;
    fn neg(self) -> Self {
        Vec3 {
            x: -self.x,
            y: -self.y,
            z: -self.z,
        }
    }
}
