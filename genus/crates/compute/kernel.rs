use {
    crate::{
        Element, ScalarElement,
        ir::{Function, Intrinsic, Op, ValueId},
        record::{Place, Recorder},
    },
    std::{cell::RefCell, marker::PhantomData},
};

pub struct Builder {
    recorder: RefCell<Recorder>,
}

impl Builder {
    pub fn new() -> Self {
        todo!()
    }

    pub fn param<T: Element>(&self) -> Sym<'_, T> {
        todo!()
    }

    pub fn literal<T: ScalarElement>(&self, value: T) -> Sym<'_, T> {
        todo!()
    }

    pub fn constant<T: Element>(&self, value: T) -> Sym<'_, T> {
        todo!()
    }

    pub fn construct<T: Element>(&self, fields: &[ValueId]) -> Sym<'_, T> {
        todo!()
    }

    pub fn intrinsic<T: Element>(&self, intrinsic: Intrinsic, inputs: &[ValueId]) -> Sym<'_, T> {
        todo!()
    }

    pub fn intrinsic_pair<A: Element, B: Element>(
        &self,
        intrinsic: Intrinsic,
        inputs: &[ValueId],
    ) -> (Sym<'_, A>, Sym<'_, B>) {
        todo!()
    }

    pub fn select<'k, T: Element>(
        &'k self,
        condition: Sym<'k, bool>,
        then: Sym<'k, T>,
        otherwise: Sym<'k, T>,
    ) -> Sym<'k, T> {
        todo!()
    }

    pub fn branch<'k, T: Element>(
        &'k self,
        condition: Sym<'k, bool>,
        then: impl FnOnce() -> Sym<'k, T>,
        otherwise: impl FnOnce() -> Sym<'k, T>,
    ) -> Sym<'k, T> {
        todo!()
    }

    pub fn repeat<'k, T: Element>(
        &'k self,
        count: Sym<'k, u32>,
        initial: Sym<'k, T>,
        body: impl FnOnce(Sym<'k, u32>, Sym<'k, T>) -> Sym<'k, T>,
    ) -> Sym<'k, T> {
        todo!()
    }

    pub fn finish<T: Element>(&self, name: &str, result: Sym<'_, T>) -> Function {
        todo!()
    }

    pub(crate) fn step<T: Element>(&self, op: Op, inputs: &[Place]) -> Sym<'_, T> {
        todo!()
    }

    pub(crate) fn step_pair<A: Element, B: Element>(
        &self,
        op: Op,
        inputs: &[Place],
    ) -> (Sym<'_, A>, Sym<'_, B>) {
        todo!()
    }
}

impl Default for Builder {
    fn default() -> Self {
        Self::new()
    }
}

pub struct Sym<'k, T> {
    builder: &'k Builder,
    place: Place,
    marker: PhantomData<T>,
}

impl<T> Clone for Sym<'_, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Sym<'_, T> {}

impl<'k, T: Element> Sym<'k, T> {
    pub fn value(self) -> ValueId {
        todo!()
    }

    pub fn builder(self) -> &'k Builder {
        todo!()
    }

    pub(crate) fn place(self) -> Place {
        todo!()
    }

    pub fn field<U: Element>(self, index: usize) -> Sym<'k, U> {
        todo!()
    }
}

pub struct SymOption<'k, T> {
    some: Sym<'k, bool>,
    value: Sym<'k, T>,
}

impl<T> Clone for SymOption<'_, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for SymOption<'_, T> {}

impl<'k, T: Element> SymOption<'k, T> {
    pub fn new(some: Sym<'k, bool>, value: Sym<'k, T>) -> Self {
        todo!()
    }

    pub fn is_some(self) -> Sym<'k, bool> {
        todo!()
    }

    pub fn is_none(self) -> Sym<'k, bool> {
        todo!()
    }

    pub fn unwrap_or(self, fallback: impl Operand<'k, T>) -> Sym<'k, T> {
        todo!()
    }

    pub fn unchecked(self) -> Sym<'k, T> {
        todo!()
    }
}

pub trait Operand<'k, T: Element> {
    fn sym(self, builder: &'k Builder) -> Sym<'k, T>;
}

impl<'k, T: Element> Operand<'k, T> for T {
    fn sym(self, builder: &'k Builder) -> Sym<'k, T> {
        todo!()
    }
}

impl<'k, T: Element> Operand<'k, T> for Sym<'k, T> {
    fn sym(self, builder: &'k Builder) -> Sym<'k, T> {
        todo!()
    }
}

pub trait Kernel {
    type In: Element;
    type Out: Element;

    const NAME: &'static str;

    fn call(&self, input: Self::In) -> Self::Out;

    fn build<'k>(&self, builder: &'k Builder, input: Sym<'k, Self::In>) -> Sym<'k, Self::Out>;
}
