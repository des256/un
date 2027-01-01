use {
    crate::{Buffer, Element, Error, Graph, SizeId, ir::ValueId},
    std::collections::HashMap,
};

pub struct Reference {
    graph: Graph,
    sizes: HashMap<SizeId, usize>,
    feeds: HashMap<ValueId, Vec<u8>>,
}

impl Reference {
    pub fn new(graph: &Graph) -> Self {
        todo!()
    }

    pub fn size(&mut self, size: SizeId, value: usize) -> Result<(), Error> {
        todo!()
    }

    pub fn feed<T: Element>(&mut self, input: &Buffer<T>, data: &[T]) -> Result<(), Error> {
        todo!()
    }

    pub fn shape<T: Element>(&self, buffer: &Buffer<T>) -> Result<Vec<usize>, Error> {
        todo!()
    }

    pub fn read<T: Element>(&self, buffer: &Buffer<T>) -> Result<Vec<T>, Error> {
        todo!()
    }
}
