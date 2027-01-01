//! Recording of steps, shared by `kernel::Builder` and `Graph`.

use crate::{
    Size,
    ir::{Function, Op, Region, RegionId, Step, Type, ValueId},
};

/// A value together with the scope it was recorded in.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub(crate) struct Place {
    pub(crate) scope: u32,
    pub(crate) value: ValueId,
}

/// One function that is being recorded.
pub(crate) struct Scope {
    pub(crate) serial: u32,
    pub(crate) params: Vec<Type>,
    pub(crate) steps: Vec<Step>,
    pub(crate) captures: Vec<(Place, ValueId)>,
}

pub(crate) struct Recorder {
    stack: Vec<Scope>,
    opened: u32,
    regions: Vec<Region>,
    sizes: Vec<Size>,
    current: RegionId,
}

impl Recorder {
    pub(crate) fn new() -> Self {
        todo!()
    }

    pub(crate) fn param(&mut self, ty: Type) -> Place {
        todo!()
    }

    pub(crate) fn step(
        &mut self,
        op: Op,
        inputs: &[Place],
        outputs: Vec<Type>,
        functions: Vec<Function>,
    ) -> Vec<Place> {
        todo!()
    }

    pub(crate) fn resolve(&mut self, place: Place) -> ValueId {
        todo!()
    }

    pub(crate) fn value_type(&self, place: Place) -> Type {
        todo!()
    }

    pub(crate) fn open(&mut self) {
        todo!()
    }

    pub(crate) fn close(&mut self, name: &str, results: &[Place]) -> (Function, Vec<Place>) {
        todo!()
    }

    pub(crate) fn finish(&self, name: &str, results: &[Place]) -> Function {
        todo!()
    }

    pub(crate) fn add_region(&mut self, region: Region) -> RegionId {
        todo!()
    }

    pub(crate) fn set_region(&mut self, region: RegionId) -> RegionId {
        todo!()
    }

    pub(crate) fn add_size(&mut self, size: Size) -> crate::SizeId {
        todo!()
    }

    pub(crate) fn regions(&self) -> &[Region] {
        todo!()
    }

    pub(crate) fn sizes(&self) -> &[Size] {
        todo!()
    }
}
