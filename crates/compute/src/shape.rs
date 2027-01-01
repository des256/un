use std::ops::{Add, Div, Mul, Sub};

#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub struct SizeId(pub u32);

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Size {
    pub name: String,
    pub min: usize,
    pub max: usize,
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum Dim {
    Fixed(usize),
    Size(SizeId),
    Add(Box<Dim>, Box<Dim>),
    Sub(Box<Dim>, Box<Dim>),
    Mul(Box<Dim>, Box<Dim>),
    Div(Box<Dim>, Box<Dim>),
}

impl Dim {
    pub fn same(&self, other: &Dim) -> bool {
        todo!()
    }

    pub fn value(&self, sizes: impl Fn(SizeId) -> Option<usize>) -> Option<usize> {
        todo!()
    }

    pub fn bounds(&self, sizes: &[Size]) -> Option<(usize, usize)> {
        todo!()
    }
}

impl From<usize> for Dim {
    fn from(value: usize) -> Self {
        todo!()
    }
}

macro_rules! dim_operator {
    ($($op:ident $f:ident)*) => {$(
        impl $op for Dim {
            type Output = Dim;

            fn $f(self, other: Dim) -> Dim { todo!() }
        }
    )*};
}

dim_operator!(Add add Sub sub Mul mul Div div);

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Shape(pub Vec<Dim>);

impl Shape {
    pub fn fixed(sizes: &[usize]) -> Self {
        todo!()
    }

    pub fn rank(&self) -> usize {
        todo!()
    }

    pub fn count(&self) -> Dim {
        todo!()
    }

    pub fn same(&self, other: &Shape) -> bool {
        todo!()
    }

    pub fn value(&self, sizes: impl Fn(SizeId) -> Option<usize>) -> Option<Vec<usize>> {
        todo!()
    }
}
