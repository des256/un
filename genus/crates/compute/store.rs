use std::{cell::RefCell, collections::HashMap, rc::Rc};

#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub struct Digest(pub [u8; 32]);

impl Digest {
    pub fn of(bytes: &[u8]) -> Self {
        todo!()
    }
}

#[derive(Clone, Default)]
pub struct Store {
    blobs: Rc<RefCell<HashMap<Digest, Rc<[u8]>>>>,
}

impl Store {
    pub fn new() -> Self {
        todo!()
    }

    pub fn put(&self, bytes: &[u8]) -> Digest {
        todo!()
    }

    pub fn get(&self, digest: Digest) -> Option<Rc<[u8]>> {
        todo!()
    }

    pub fn contains(&self, digest: Digest) -> bool {
        todo!()
    }
}
