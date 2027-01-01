use {
    crate::{Scalar, Signed, Vec3, Vector},
    std::ops::{
        Add, AddAssign, Div, DivAssign, Index, IndexMut, Mul, MulAssign, Neg, Rem, RemAssign, Sub,
        SubAssign,
    },
};

#[repr(C)]
#[derive(Copy, Clone, PartialEq, Default, Debug)]
pub struct Vec2<T> {
    pub x: T,
    pub y: T,
}

impl<T: Scalar> Vec2<T> {
    pub const X: Self = Vec2 {
        x: T::ONE,
        y: T::ZERO,
    };
    pub const Y: Self = Vec2 {
        x: T::ZERO,
        y: T::ONE,
    };

    pub fn extend(self, z: T) -> Vec3<T> {
        Vec3 {
            x: self.x,
            y: self.y,
            z,
        }
    }
}

impl<T: Scalar> Vector for Vec2<T> {
    type Scalar = T;
    type Mask = Vec2<bool>;
    const DIM: usize = 2;
    const ZERO: Self = Vec2 {
        x: T::ZERO,
        y: T::ZERO,
    };

    fn from_fn(mut f: impl FnMut(usize) -> T) -> Self {
        Vec2 { x: f(0), y: f(1) }
    }
    fn map(self, mut f: impl FnMut(T) -> T) -> Self {
        Vec2 {
            x: f(self.x),
            y: f(self.y),
        }
    }
    fn zip(self, other: Self, mut f: impl FnMut(T, T) -> T) -> Self {
        Vec2 {
            x: f(self.x, other.x),
            y: f(self.y, other.y),
        }
    }
    fn fold<A>(self, init: A, mut f: impl FnMut(A, T) -> A) -> A {
        let acc = f(init, self.x);
        f(acc, self.y)
    }
    fn compare(self, other: Self, mut f: impl FnMut(T, T) -> bool) -> Self::Mask {
        Vec2 {
            x: f(self.x, other.x),
            y: f(self.y, other.y),
        }
    }
    fn select(mask: Self::Mask, a: Self, b: Self) -> Self {
        Vec2 {
            x: if mask.x { a.x } else { b.x },
            y: if mask.y { a.y } else { b.y },
        }
    }
}

impl<T: Scalar> Add for Vec2<T> {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Vec2 {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

impl<T: Scalar> Sub for Vec2<T> {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Vec2 {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }
}

impl<T: Scalar> Mul for Vec2<T> {
    type Output = Self;
    fn mul(self, other: Self) -> Self {
        Vec2 {
            x: self.x * other.x,
            y: self.y * other.y,
        }
    }
}

impl<T: Scalar> Div for Vec2<T> {
    type Output = Self;
    fn div(self, other: Self) -> Self {
        Vec2 {
            x: self.x / other.x,
            y: self.y / other.y,
        }
    }
}

impl<T: Scalar> Rem for Vec2<T> {
    type Output = Self;
    fn rem(self, other: Self) -> Self {
        Vec2 {
            x: self.x % other.x,
            y: self.y % other.y,
        }
    }
}

impl<T: Scalar> AddAssign for Vec2<T> {
    fn add_assign(&mut self, other: Self) {
        self.x += other.x;
        self.y += other.y;
    }
}

impl<T: Scalar> SubAssign for Vec2<T> {
    fn sub_assign(&mut self, other: Self) {
        self.x -= other.x;
        self.y -= other.y;
    }
}

impl<T: Scalar> MulAssign for Vec2<T> {
    fn mul_assign(&mut self, other: Self) {
        self.x *= other.x;
        self.y *= other.y;
    }
}

impl<T: Scalar> DivAssign for Vec2<T> {
    fn div_assign(&mut self, other: Self) {
        self.x /= other.x;
        self.y /= other.y;
    }
}

impl<T: Scalar> RemAssign for Vec2<T> {
    fn rem_assign(&mut self, other: Self) {
        self.x %= other.x;
        self.y %= other.y;
    }
}

impl<T: Scalar> Mul<T> for Vec2<T> {
    type Output = Self;
    fn mul(self, other: T) -> Self {
        Vec2 {
            x: self.x * other,
            y: self.y * other,
        }
    }
}

impl<T: Scalar> Div<T> for Vec2<T> {
    type Output = Self;
    fn div(self, other: T) -> Self {
        Vec2 {
            x: self.x / other,
            y: self.y / other,
        }
    }
}

impl<T: Scalar> Rem<T> for Vec2<T> {
    type Output = Self;
    fn rem(self, other: T) -> Self {
        Vec2 {
            x: self.x % other,
            y: self.y % other,
        }
    }
}

impl<T: Scalar> MulAssign<T> for Vec2<T> {
    fn mul_assign(&mut self, other: T) {
        self.x *= other;
        self.y *= other;
    }
}

impl<T: Scalar> DivAssign<T> for Vec2<T> {
    fn div_assign(&mut self, other: T) {
        self.x /= other;
        self.y /= other;
    }
}

impl<T: Scalar> RemAssign<T> for Vec2<T> {
    fn rem_assign(&mut self, other: T) {
        self.x %= other;
        self.y %= other;
    }
}

impl<T> Index<usize> for Vec2<T> {
    type Output = T;
    fn index(&self, index: usize) -> &Self::Output {
        match index {
            0 => &self.x,
            1 => &self.y,
            _ => panic!("index {index} out of bounds for Vec2"),
        }
    }
}

impl<T> IndexMut<usize> for Vec2<T> {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        match index {
            0 => &mut self.x,
            1 => &mut self.y,
            _ => panic!("index {index} out of bounds for Vec2"),
        }
    }
}

impl<T: Signed> Neg for Vec2<T> {
    type Output = Self;
    fn neg(self) -> Self {
        Vec2 {
            x: -self.x,
            y: -self.y,
        }
    }
}
