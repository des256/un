use crate::{
    Layout,
    ir::{BinaryOp, Intrinsic, UnaryOp},
};

pub(crate) fn unary(op: UnaryOp, input: &[u8], layout: &Layout) -> Option<Vec<u8>> {
    todo!()
}

pub(crate) fn binary(op: BinaryOp, inputs: [&[u8]; 2], layouts: [&Layout; 2]) -> Option<Vec<u8>> {
    todo!()
}

pub(crate) fn intrinsic(
    intrinsic: Intrinsic,
    inputs: &[&[u8]],
    input_layouts: &[Layout],
    output_layouts: &[Layout],
) -> Option<Vec<Vec<u8>>> {
    todo!()
}
