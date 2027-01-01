use {
    crate::{Scalar, Signed, Vec3, Vector},
    std::ops::{
        Add, AddAssign, Div, DivAssign, Index, IndexMut, Mul, MulAssign, Neg, Rem, RemAssign, Sub,
        SubAssign,
    },
};

#[repr(C)]
#[derive(Copy, Clone, PartialEq, Default, Debug)]
pub struct Vec4<T> {
    pub x: T,
    pub y: T,
    pub z: T,
    pub w: T,
}

impl<T: Scalar> Vec4<T> {
    pub const X: Self = Vec4 {
        x: T::ONE,
        y: T::ZERO,
        z: T::ZERO,
        w: T::ZERO,
    };
    pub const Y: Self = Vec4 {
        x: T::ZERO,
        y: T::ONE,
        z: T::ZERO,
        w: T::ZERO,
    };
    pub const Z: Self = Vec4 {
        x: T::ZERO,
        y: T::ZERO,
        z: T::ONE,
        w: T::ZERO,
    };
    pub const W: Self = Vec4 {
        x: T::ZERO,
        y: T::ZERO,
        z: T::ZERO,
        w: T::ONE,
    };

    pub fn truncate(self) -> Vec3<T> {
        Vec3 {
            x: self.x,
            y: self.y,
            z: self.z,
        }
    }
}

impl<T: Scalar> Vector for Vec4<T> {
    type Scalar = T;
    type Mask = Vec4<bool>;
    const DIM: usize = 4;
    const ZERO: Self = Vec4 {
        x: T::ZERO,
        y: T::ZERO,
        z: T::ZERO,
        w: T::ZERO,
    };

    fn from_fn(mut f: impl FnMut(usize) -> T) -> Self {
        Vec4 {
            x: f(0),
            y: f(1),
            z: f(2),
            w: f(3),
        }
    }
    fn map(self, mut f: impl FnMut(T) -> T) -> Self {
        Vec4 {
            x: f(self.x),
            y: f(self.y),
            z: f(self.z),
            w: f(self.w),
        }
    }
    fn zip(self, other: Self, mut f: impl FnMut(T, T) -> T) -> Self {
        Vec4 {
            x: f(self.x, other.x),
            y: f(self.y, other.y),
            z: f(self.z, other.z),
            w: f(self.w, other.w),
        }
    }
    fn fold<A>(self, init: A, mut f: impl FnMut(A, T) -> A) -> A {
        let acc = f(init, self.x);
        let acc = f(acc, self.y);
        let acc = f(acc, self.z);
        f(acc, self.w)
    }
    fn compare(self, other: Self, mut f: impl FnMut(T, T) -> bool) -> Self::Mask {
        Vec4 {
            x: f(self.x, other.x),
            y: f(self.y, other.y),
            z: f(self.z, other.z),
            w: f(self.w, other.w),
        }
    }
    fn select(mask: Self::Mask, a: Self, b: Self) -> Self {
        Vec4 {
            x: if mask.x { a.x } else { b.x },
            y: if mask.y { a.y } else { b.y },
            z: if mask.z { a.z } else { b.z },
            w: if mask.w { a.w } else { b.w },
        }
    }
}

impl<T: Scalar> Add for Vec4<T> {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Vec4 {
            x: self.x + other.x,
            y: self.y + other.y,
            z: self.z + other.z,
            w: self.w + other.w,
        }
    }
}

impl<T: Scalar> Sub for Vec4<T> {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Vec4 {
            x: self.x - other.x,
            y: self.y - other.y,
            z: self.z - other.z,
            w: self.w - other.w,
        }
    }
}

impl<T: Scalar> Mul for Vec4<T> {
    type Output = Self;
    fn mul(self, other: Self) -> Self {
        Vec4 {
            x: self.x * other.x,
            y: self.y * other.y,
            z: self.z * other.z,
            w: self.w * other.w,
        }
    }
}

impl<T: Scalar> Div for Vec4<T> {
    type Output = Self;
    fn div(self, other: Self) -> Self {
        Vec4 {
            x: self.x / other.x,
            y: self.y / other.y,
            z: self.z / other.z,
            w: self.w / other.w,
        }
    }
}

impl<T: Scalar> Rem for Vec4<T> {
    type Output = Self;
    fn rem(self, other: Self) -> Self {
        Vec4 {
            x: self.x % other.x,
            y: self.y % other.y,
            z: self.z % other.z,
            w: self.w % other.w,
        }
    }
}

impl<T: Scalar> AddAssign for Vec4<T> {
    fn add_assign(&mut self, other: Self) {
        self.x += other.x;
        self.y += other.y;
        self.z += other.z;
        self.w += other.w;
    }
}

impl<T: Scalar> SubAssign for Vec4<T> {
    fn sub_assign(&mut self, other: Self) {
        self.x -= other.x;
        self.y -= other.y;
        self.z -= other.z;
        self.w -= other.w;
    }
}

impl<T: Scalar> MulAssign for Vec4<T> {
    fn mul_assign(&mut self, other: Self) {
        self.x *= other.x;
        self.y *= other.y;
        self.z *= other.z;
        self.w *= other.w;
    }
}

impl<T: Scalar> DivAssign for Vec4<T> {
    fn div_assign(&mut self, other: Self) {
        self.x /= other.x;
        self.y /= other.y;
        self.z /= other.z;
        self.w /= other.w;
    }
}

impl<T: Scalar> RemAssign for Vec4<T> {
    fn rem_assign(&mut self, other: Self) {
        self.x %= other.x;
        self.y %= other.y;
        self.z %= other.z;
        self.w %= other.w;
    }
}

impl<T: Scalar> Mul<T> for Vec4<T> {
    type Output = Self;
    fn mul(self, other: T) -> Self {
        Vec4 {
            x: self.x * other,
            y: self.y * other,
            z: self.z * other,
            w: self.w * other,
        }
    }
}

impl<T: Scalar> Div<T> for Vec4<T> {
    type Output = Self;
    fn div(self, other: T) -> Self {
        Vec4 {
            x: self.x / other,
            y: self.y / other,
            z: self.z / other,
            w: self.w / other,
        }
    }
}

impl<T: Scalar> Rem<T> for Vec4<T> {
    type Output = Self;
    fn rem(self, other: T) -> Self {
        Vec4 {
            x: self.x % other,
            y: self.y % other,
            z: self.z % other,
            w: self.w % other,
        }
    }
}

impl<T: Scalar> MulAssign<T> for Vec4<T> {
    fn mul_assign(&mut self, other: T) {
        self.x *= other;
        self.y *= other;
        self.z *= other;
        self.w *= other;
    }
}

impl<T: Scalar> DivAssign<T> for Vec4<T> {
    fn div_assign(&mut self, other: T) {
        self.x /= other;
        self.y /= other;
        self.z /= other;
        self.w /= other;
    }
}

impl<T: Scalar> RemAssign<T> for Vec4<T> {
    fn rem_assign(&mut self, other: T) {
        self.x %= other;
        self.y %= other;
        self.z %= other;
        self.w %= other;
    }
}

impl<T> Index<usize> for Vec4<T> {
    type Output = T;
    fn index(&self, index: usize) -> &Self::Output {
        match index {
            0 => &self.x,
            1 => &self.y,
            2 => &self.z,
            3 => &self.w,
            _ => panic!("index {index} out of bounds for Vec4"),
        }
    }
}

impl<T> IndexMut<usize> for Vec4<T> {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        match index {
            0 => &mut self.x,
            1 => &mut self.y,
            2 => &mut self.z,
            3 => &mut self.w,
            _ => panic!("index {index} out of bounds for Vec4"),
        }
    }
}

impl<T: Signed> Neg for Vec4<T> {
    type Output = Self;
    fn neg(self) -> Self {
        Vec4 {
            x: -self.x,
            y: -self.y,
            z: -self.z,
            w: -self.w,
        }
    }
}
