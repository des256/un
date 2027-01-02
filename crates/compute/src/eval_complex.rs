use crate::{
    Element, Layout, ScalarKind,
    ir::{BinaryOp, Intrinsic, UnaryOp},
};
use num::Complex;

fn wr<T: Element>(v: T) -> Vec<u8> {
    let mut b = vec![0u8; T::LAYOUT.size()];
    v.write(&mut b);
    b
}

pub(crate) fn unary(op: UnaryOp, input: &[u8], layout: &Layout) -> Option<Vec<u8>> {
    let kind = match layout {
        Layout::Complex(k) => *k,
        _ => return None,
    };
    Some(match (op, kind) {
        (UnaryOp::Neg, ScalarKind::F32) => wr(-Complex::<f32>::read(input)),
        (UnaryOp::Neg, ScalarKind::F64) => wr(-Complex::<f64>::read(input)),
        _ => return None,
    })
}

pub(crate) fn binary(op: BinaryOp, inputs: [&[u8]; 2], layouts: [&Layout; 2]) -> Option<Vec<u8>> {
    let kind = match layouts[0] {
        Layout::Complex(k) => *k,
        _ => return None,
    };

    // Complex op Scalar
    if let Layout::Scalar(k2) = layouts[1] {
        if *k2 != kind {
            return None;
        }
        return Some(match (op, kind) {
            (BinaryOp::Mul, ScalarKind::F32) => {
                wr(Complex::<f32>::read(inputs[0]) * f32::read(inputs[1]))
            }
            (BinaryOp::Mul, ScalarKind::F64) => {
                wr(Complex::<f64>::read(inputs[0]) * f64::read(inputs[1]))
            }
            (BinaryOp::Div, ScalarKind::F32) => {
                wr(Complex::<f32>::read(inputs[0]) / f32::read(inputs[1]))
            }
            (BinaryOp::Div, ScalarKind::F64) => {
                wr(Complex::<f64>::read(inputs[0]) / f64::read(inputs[1]))
            }
            _ => return None,
        });
    }

    // Complex op Complex
    let k2 = match layouts[1] {
        Layout::Complex(k) => *k,
        _ => return None,
    };
    if k2 != kind {
        return None;
    }

    Some(match (op, kind) {
        (BinaryOp::Add, ScalarKind::F32) => {
            wr(Complex::<f32>::read(inputs[0]) + Complex::<f32>::read(inputs[1]))
        }
        (BinaryOp::Add, ScalarKind::F64) => {
            wr(Complex::<f64>::read(inputs[0]) + Complex::<f64>::read(inputs[1]))
        }
        (BinaryOp::Sub, ScalarKind::F32) => {
            wr(Complex::<f32>::read(inputs[0]) - Complex::<f32>::read(inputs[1]))
        }
        (BinaryOp::Sub, ScalarKind::F64) => {
            wr(Complex::<f64>::read(inputs[0]) - Complex::<f64>::read(inputs[1]))
        }
        (BinaryOp::Mul, ScalarKind::F32) => {
            wr(Complex::<f32>::read(inputs[0]) * Complex::<f32>::read(inputs[1]))
        }
        (BinaryOp::Mul, ScalarKind::F64) => {
            wr(Complex::<f64>::read(inputs[0]) * Complex::<f64>::read(inputs[1]))
        }
        (BinaryOp::Div, ScalarKind::F32) => {
            wr(Complex::<f32>::read(inputs[0]) / Complex::<f32>::read(inputs[1]))
        }
        (BinaryOp::Div, ScalarKind::F64) => {
            wr(Complex::<f64>::read(inputs[0]) / Complex::<f64>::read(inputs[1]))
        }
        _ => return None,
    })
}

pub(crate) fn intrinsic(
    intr: Intrinsic,
    inputs: &[&[u8]],
    input_layouts: &[Layout],
    output_layouts: &[Layout],
) -> Option<Vec<Vec<u8>>> {
    // Constructors: dispatch by first output layout (Complex)
    if matches!(intr, Intrinsic::FromPolar) {
        let kind = match output_layouts.first() {
            Some(Layout::Complex(k)) => *k,
            _ => return None,
        };
        return Some(match kind {
            ScalarKind::F32 => vec![wr(Complex::<f32>::from_polar(
                f32::read(inputs[0]),
                f32::read(inputs[1]),
            ))],
            ScalarKind::F64 => vec![wr(Complex::<f64>::from_polar(
                f64::read(inputs[0]),
                f64::read(inputs[1]),
            ))],
            _ => return None,
        });
    }

    // Methods: dispatch by first input layout (Complex)
    let kind = match input_layouts.first() {
        Some(Layout::Complex(k)) => *k,
        _ => return None,
    };

    macro_rules! cx_m0 {
        ($m:ident) => {
            Some(match kind {
                ScalarKind::F32 => vec![wr(Complex::<f32>::read(inputs[0]).$m())],
                ScalarKind::F64 => vec![wr(Complex::<f64>::read(inputs[0]).$m())],
                _ => return None,
            })
        };
    }

    match intr {
        Intrinsic::Abs => cx_m0!(abs),
        Intrinsic::AbsSquared => cx_m0!(abs_squared),
        Intrinsic::Arg => cx_m0!(arg),
        Intrinsic::Conj => cx_m0!(conj),
        Intrinsic::Recip => cx_m0!(recip),
        Intrinsic::Exp => cx_m0!(exp),
        Intrinsic::Ln => cx_m0!(ln),
        Intrinsic::Sqrt => cx_m0!(sqrt),
        Intrinsic::IsNan => cx_m0!(is_nan),
        Intrinsic::IsFinite => cx_m0!(is_finite),
        Intrinsic::Powf => Some(match kind {
            ScalarKind::F32 => vec![wr(
                Complex::<f32>::read(inputs[0]).powf(f32::read(inputs[1]))
            )],
            ScalarKind::F64 => vec![wr(
                Complex::<f64>::read(inputs[0]).powf(f64::read(inputs[1]))
            )],
            _ => return None,
        }),
        Intrinsic::ToPolar => Some(match kind {
            ScalarKind::F32 => {
                let (abs, arg) = Complex::<f32>::read(inputs[0]).to_polar();
                vec![wr(abs), wr(arg)]
            }
            ScalarKind::F64 => {
                let (abs, arg) = Complex::<f64>::read(inputs[0]).to_polar();
                vec![wr(abs), wr(arg)]
            }
            _ => return None,
        }),
        _ => None,
    }
}
