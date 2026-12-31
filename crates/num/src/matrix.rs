use {
    crate::{Float, Scalar, Vector},
    std::ops::{
        Add, AddAssign, Div, DivAssign, Index, IndexMut, Mul, MulAssign, Rem, RemAssign, Sub,
        SubAssign,
    },
};

pub trait Matrix:
    Copy
    + PartialEq
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Mul<Self::Vector, Output = Self::Vector>
    + Mul<Self::Scalar, Output = Self>
    + Div<Self::Scalar, Output = Self>
    + Rem<Self::Scalar, Output = Self>
    + AddAssign
    + SubAssign
    + MulAssign
    + MulAssign<Self::Scalar>
    + DivAssign<Self::Scalar>
    + RemAssign<Self::Scalar>
    + Index<usize, Output = Self::Vector>
    + IndexMut<usize, Output = Self::Vector>
{
    type Scalar: Scalar;
    type Vector: Vector<Scalar = Self::Scalar>;

    const IDENTITY: Self;

    fn from_fn(f: impl FnMut(usize) -> Self::Vector) -> Self;
    fn column(self, n: usize) -> Self::Vector;
    fn transpose(self) -> Self;
    fn determinant(self) -> Self::Scalar;
    fn inverse(self) -> Option<Self>
    where
        Self::Scalar: Float;

    fn row(self, n: usize) -> Self::Vector {
        assert!(n < Self::Vector::DIM);
        Self::Vector::from_fn(|i| self.column(i)[n])
    }

    fn from_diagonal(d: Self::Vector) -> Self {
        Self::from_fn(|i| Self::Vector::from_fn(|j| if i == j { d[i] } else { Self::Scalar::ZERO }))
    }

    fn diagonal(self) -> Self::Vector {
        Self::Vector::from_fn(|i| self.column(i)[i])
    }

    fn trace(self) -> Self::Scalar {
        self.diagonal().element_sum()
    }

    fn mul_elements(self, other: Self) -> Self {
        Self::from_fn(|i| self.column(i).zip(other.column(i), |a, b| a * b))
    }

    fn outer(column: Self::Vector, row: Self::Vector) -> Self {
        Self::from_fn(|i| column * row[i])
    }
}
