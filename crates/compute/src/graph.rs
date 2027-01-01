use {
    crate::{
        Buffer, Dim, Element, Error, Shape, Size, SizeId,
        ir::{Function, Licence, Region, RegionId, ValueId},
        record::Recorder,
        store::{Digest, Store},
    },
    std::{cell::RefCell, rc::Rc},
};

struct Inner {
    recorder: Recorder,
    store: Store,
}

#[derive(Clone)]
pub struct Graph {
    inner: Rc<RefCell<Inner>>,
}

impl Graph {
    pub fn new() -> Self {
        todo!()
    }

    pub fn with_store(store: Store) -> Self {
        todo!()
    }

    pub fn store(&self) -> Store {
        todo!()
    }

    pub fn same(&self, other: &Graph) -> bool {
        todo!()
    }

    pub fn size(&self, name: &str, min: usize, max: usize) -> Dim {
        todo!()
    }

    pub fn size_info(&self, id: SizeId) -> Option<Size> {
        todo!()
    }

    pub fn input<T: Element>(&self, shape: Shape) -> Buffer<T> {
        todo!()
    }

    pub fn constant<T: Element>(&self, shape: &[usize], data: &[T]) -> Result<Buffer<T>, Error> {
        todo!()
    }

    pub fn region<R>(&self, name: &str, licence: Licence, build: impl FnOnce() -> R) -> R {
        todo!()
    }

    pub fn region_info(&self, id: RegionId) -> Option<Region> {
        todo!()
    }

    pub fn branch<T: Element>(
        &self,
        condition: &Buffer<bool>,
        then: impl FnOnce() -> Buffer<T>,
        otherwise: impl FnOnce() -> Buffer<T>,
    ) -> Result<Buffer<T>, Error> {
        todo!()
    }

    pub fn repeat<T: Element>(
        &self,
        count: &Buffer<u32>,
        initial: &Buffer<T>,
        body: impl FnOnce(&Buffer<u32>, &Buffer<T>) -> Buffer<T>,
    ) -> Result<Buffer<T>, Error> {
        todo!()
    }

    pub fn finish(&self, name: &str, results: &[ValueId]) -> Function {
        todo!()
    }

    pub fn digest(&self) -> Digest {
        todo!()
    }
}

impl Default for Graph {
    fn default() -> Self {
        Self::new()
    }
}

pub trait Handle {
    fn graph(&self) -> &Graph;
}

impl<H: Handle + ?Sized> Handle for &H {
    fn graph(&self) -> &Graph {
        todo!()
    }
}
