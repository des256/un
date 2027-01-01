use {
    crate::{
        Element, Error, Graph, Handle, Shape,
        ir::{Conv, ValueId},
        kernel::Kernel,
        record::Place,
    },
    num::Scalar,
    std::marker::PhantomData,
};

pub struct Buffer<T> {
    graph: Graph,
    place: Place,
    marker: PhantomData<T>,
}

impl<T> Clone for Buffer<T> {
    fn clone(&self) -> Self {
        todo!()
    }
}

impl<T> Handle for Buffer<T> {
    fn graph(&self) -> &Graph {
        todo!()
    }
}

impl<T: Element> Buffer<T> {
    pub fn value(&self) -> ValueId {
        todo!()
    }

    pub fn shape(&self) -> Shape {
        todo!()
    }

    pub fn map<K: Kernel<In = T>>(&self, kernel: &K) -> Buffer<K::Out> {
        todo!()
    }
}

impl<T: Element + Scalar> Buffer<T> {
    pub fn conv(&self, weights: &Buffer<T>, conv: Conv) -> Result<Buffer<T>, Error> {
        todo!()
    }
}
