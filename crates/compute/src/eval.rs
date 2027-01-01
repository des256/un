//! Evaluation of functions for the reference executor.

use crate::{
    Error, Layout,
    ir::{BinaryOp, Function, Intrinsic, Step, Type, UnaryOp, ValueId},
    store::Store,
};

/// A value while a function is evaluated: bytes as `Element::write()` writes them.
#[derive(Clone, PartialEq, Debug)]
pub(crate) enum Value {
    Element(Vec<u8>),
    Tensor { data: Vec<u8>, shape: Vec<usize> },
}

pub(crate) struct Context<'a> {
    pub(crate) sizes: &'a [Option<usize>],
    pub(crate) store: &'a Store,
}

pub(crate) fn needed(function: &Function, wanted: &[ValueId]) -> Vec<bool> {
    todo!()
}

pub(crate) fn eval(
    function: &Function,
    arguments: &[Option<Value>],
    wanted: &[ValueId],
    context: &Context<'_>,
) -> Result<Vec<Value>, Error> {
    todo!()
}

pub(crate) fn eval_step(
    step: &Step,
    inputs: &[&Value],
    input_types: &[Type],
    context: &Context<'_>,
) -> Result<Vec<Value>, Error> {
    todo!()
}

pub(crate) fn unary(op: UnaryOp, input: &[u8], layout: &Layout) -> Vec<u8> {
    todo!()
}

pub(crate) fn binary(op: BinaryOp, inputs: [&[u8]; 2], layouts: [&Layout; 2]) -> Vec<u8> {
    todo!()
}

pub(crate) fn intrinsic(
    intrinsic: Intrinsic,
    inputs: &[&[u8]],
    input_layouts: &[Layout],
    output_layouts: &[Layout],
) -> Vec<Vec<u8>> {
    todo!()
}
