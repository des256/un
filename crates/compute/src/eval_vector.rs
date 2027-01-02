use crate::{
    Element, Layout, ScalarKind,
    ir::{BinaryOp, Intrinsic, UnaryOp},
};
use num::{Float, Vec2, Vec3, Vec4, Vector};

fn wr<T: Element>(v: T) -> Vec<u8> {
    let mut b = vec![0u8; T::LAYOUT.size()];
    v.write(&mut b);
    b
}

pub(crate) fn unary(op: UnaryOp, input: &[u8], layout: &Layout) -> Option<Vec<u8>> {
    let (kind, n) = match layout {
        Layout::Vector(k, n) => (*k, *n),
        _ => return None,
    };
    let scalar_layout = Layout::Scalar(kind);
    let cs = kind.size();
    let mut result = vec![0u8; cs * n];
    for i in 0..n {
        let chunk = &input[i * cs..(i + 1) * cs];
        let out = crate::eval_scalar::unary(op, chunk, &scalar_layout)?;
        result[i * cs..(i + 1) * cs].copy_from_slice(&out);
    }
    Some(result)
}

pub(crate) fn binary(op: BinaryOp, inputs: [&[u8]; 2], layouts: [&Layout; 2]) -> Option<Vec<u8>> {
    let (kind, n) = match layouts[0] {
        Layout::Vector(k, n) => (*k, *n),
        _ => return None,
    };
    let scalar_rhs = match layouts[1] {
        Layout::Vector(k2, n2) if *k2 == kind && *n2 == n => false,
        Layout::Scalar(k2) if *k2 == kind => true,
        _ => return None,
    };
    let scalar_layout = Layout::Scalar(kind);
    let cs = kind.size();
    let mut result = vec![0u8; cs * n];
    for i in 0..n {
        let lhs_i = &inputs[0][i * cs..(i + 1) * cs];
        let rhs_i = if scalar_rhs {
            inputs[1]
        } else {
            &inputs[1][i * cs..(i + 1) * cs]
        };
        let out = crate::eval_scalar::binary(op, [lhs_i, rhs_i], [&scalar_layout, &scalar_layout])?;
        result[i * cs..(i + 1) * cs].copy_from_slice(&out);
    }
    Some(result)
}

pub(crate) fn intrinsic(
    intr: Intrinsic,
    inputs: &[&[u8]],
    input_layouts: &[Layout],
    output_layouts: &[Layout],
) -> Option<Vec<Vec<u8>>> {
    // Splat is a constructor: dispatch by first output layout.
    if matches!(intr, Intrinsic::Splat) {
        let (kind, n) = match output_layouts.first() {
            Some(Layout::Vector(k, n)) => (*k, *n),
            _ => return None,
        };
        let cs = kind.size();
        let mut result = vec![0u8; cs * n];
        for i in 0..n {
            result[i * cs..(i + 1) * cs].copy_from_slice(inputs[0]);
        }
        return Some(vec![result]);
    }

    // All other vector intrinsics are methods: dispatch by first input layout.
    let (kind, n) = match input_layouts.first() {
        Some(Layout::Vector(k, n)) => (*k, *n),
        _ => return None,
    };

    // Component-wise scalar intrinsics via scalar module.
    macro_rules! cw0 {
        ($i:expr) => {{
            let scalar_layout = Layout::Scalar(kind);
            let out_kind = match output_layouts.first() {
                Some(Layout::Vector(k, _)) => *k,
                _ => kind,
            };
            let out_scalar_layout = Layout::Scalar(out_kind);
            let cs = kind.size();
            let out_cs = out_kind.size();
            let mut result = vec![0u8; out_cs * n];
            for i in 0..n {
                let chunk = &inputs[0][i * cs..(i + 1) * cs];
                let out = crate::eval_scalar::intrinsic(
                    $i,
                    &[chunk],
                    &[scalar_layout],
                    &[out_scalar_layout],
                )?;
                result[i * out_cs..(i + 1) * out_cs].copy_from_slice(&out[0]);
            }
            return Some(vec![result]);
        }};
    }
    macro_rules! cw1 {
        ($i:expr) => {{
            let scalar_layout = Layout::Scalar(kind);
            let cs = kind.size();
            let rhs_is_scalar = matches!(input_layouts.get(1), Some(Layout::Scalar(_)));
            let mut result = vec![0u8; cs * n];
            for i in 0..n {
                let c0 = &inputs[0][i * cs..(i + 1) * cs];
                let c1 = if rhs_is_scalar {
                    inputs[1]
                } else {
                    &inputs[1][i * cs..(i + 1) * cs]
                };
                let out = crate::eval_scalar::intrinsic(
                    $i,
                    &[c0, c1],
                    &[scalar_layout, scalar_layout],
                    &[scalar_layout],
                )?;
                result[i * cs..(i + 1) * cs].copy_from_slice(&out[0]);
            }
            return Some(vec![result]);
        }};
    }
    macro_rules! cw2 {
        ($i:expr) => {{
            let scalar_layout = Layout::Scalar(kind);
            let cs = kind.size();
            let mut result = vec![0u8; cs * n];
            for i in 0..n {
                let c0 = &inputs[0][i * cs..(i + 1) * cs];
                let c1 = &inputs[1][i * cs..(i + 1) * cs];
                let c2 = &inputs[2][i * cs..(i + 1) * cs];
                let out = crate::eval_scalar::intrinsic(
                    $i,
                    &[c0, c1, c2],
                    &[scalar_layout, scalar_layout, scalar_layout],
                    &[scalar_layout],
                )?;
                result[i * cs..(i + 1) * cs].copy_from_slice(&out[0]);
            }
            return Some(vec![result]);
        }};
    }

    match intr {
        Intrinsic::Abs => cw0!(Intrinsic::Abs),
        Intrinsic::Sign => cw0!(Intrinsic::Sign),
        Intrinsic::IsNegative => cw0!(Intrinsic::IsNegative),
        Intrinsic::Floor => cw0!(Intrinsic::Floor),
        Intrinsic::Ceil => cw0!(Intrinsic::Ceil),
        Intrinsic::Round => cw0!(Intrinsic::Round),
        Intrinsic::RoundEven => cw0!(Intrinsic::RoundEven),
        Intrinsic::Trunc => cw0!(Intrinsic::Trunc),
        Intrinsic::Fract => cw0!(Intrinsic::Fract),
        Intrinsic::FractGl => cw0!(Intrinsic::FractGl),
        Intrinsic::Sqrt => cw0!(Intrinsic::Sqrt),
        Intrinsic::InverseSqrt => cw0!(Intrinsic::InverseSqrt),
        Intrinsic::Recip => cw0!(Intrinsic::Recip),
        Intrinsic::Exp => cw0!(Intrinsic::Exp),
        Intrinsic::Exp2 => cw0!(Intrinsic::Exp2),
        Intrinsic::ExpM1 => cw0!(Intrinsic::ExpM1),
        Intrinsic::Ln => cw0!(Intrinsic::Ln),
        Intrinsic::Log2 => cw0!(Intrinsic::Log2),
        Intrinsic::Log10 => cw0!(Intrinsic::Log10),
        Intrinsic::Ln1p => cw0!(Intrinsic::Ln1p),
        Intrinsic::Sin => cw0!(Intrinsic::Sin),
        Intrinsic::Cos => cw0!(Intrinsic::Cos),
        Intrinsic::Tan => cw0!(Intrinsic::Tan),
        Intrinsic::Asin => cw0!(Intrinsic::Asin),
        Intrinsic::Acos => cw0!(Intrinsic::Acos),
        Intrinsic::Atan => cw0!(Intrinsic::Atan),
        Intrinsic::Sinh => cw0!(Intrinsic::Sinh),
        Intrinsic::Cosh => cw0!(Intrinsic::Cosh),
        Intrinsic::Tanh => cw0!(Intrinsic::Tanh),
        Intrinsic::Asinh => cw0!(Intrinsic::Asinh),
        Intrinsic::Acosh => cw0!(Intrinsic::Acosh),
        Intrinsic::Atanh => cw0!(Intrinsic::Atanh),
        Intrinsic::ToRadians => cw0!(Intrinsic::ToRadians),
        Intrinsic::ToDegrees => cw0!(Intrinsic::ToDegrees),
        Intrinsic::Saturate => cw0!(Intrinsic::Saturate),
        Intrinsic::Modulo => cw1!(Intrinsic::Modulo),
        Intrinsic::Atan2 => cw1!(Intrinsic::Atan2),
        Intrinsic::Powf => cw1!(Intrinsic::Powf),
        Intrinsic::Step => cw1!(Intrinsic::Step),
        Intrinsic::Min => cw1!(Intrinsic::Min),
        Intrinsic::Max => cw1!(Intrinsic::Max),
        Intrinsic::ClampGl => cw2!(Intrinsic::ClampGl),
        Intrinsic::Clamp => cw2!(Intrinsic::Clamp),
        Intrinsic::Smoothstep => cw2!(Intrinsic::Smoothstep),
        _ => {}
    }

    // Vector-specific intrinsics that require concrete type dispatch for float vectors.
    macro_rules! float_m0 {
        ($m:ident) => {
            Some(match (kind, n) {
                (ScalarKind::F32, 2) => vec![wr(Vec2::<f32>::read(inputs[0]).$m())],
                (ScalarKind::F32, 3) => vec![wr(Vec3::<f32>::read(inputs[0]).$m())],
                (ScalarKind::F32, 4) => vec![wr(Vec4::<f32>::read(inputs[0]).$m())],
                (ScalarKind::F64, 2) => vec![wr(Vec2::<f64>::read(inputs[0]).$m())],
                (ScalarKind::F64, 3) => vec![wr(Vec3::<f64>::read(inputs[0]).$m())],
                (ScalarKind::F64, 4) => vec![wr(Vec4::<f64>::read(inputs[0]).$m())],
                _ => return None,
            })
        };
    }
    macro_rules! float_m1 {
        ($m:ident) => {
            Some(match (kind, n) {
                (ScalarKind::F32, 2) => vec![wr(
                    Vec2::<f32>::read(inputs[0]).$m(Vec2::<f32>::read(inputs[1]))
                )],
                (ScalarKind::F32, 3) => vec![wr(
                    Vec3::<f32>::read(inputs[0]).$m(Vec3::<f32>::read(inputs[1]))
                )],
                (ScalarKind::F32, 4) => vec![wr(
                    Vec4::<f32>::read(inputs[0]).$m(Vec4::<f32>::read(inputs[1]))
                )],
                (ScalarKind::F64, 2) => vec![wr(
                    Vec2::<f64>::read(inputs[0]).$m(Vec2::<f64>::read(inputs[1]))
                )],
                (ScalarKind::F64, 3) => vec![wr(
                    Vec3::<f64>::read(inputs[0]).$m(Vec3::<f64>::read(inputs[1]))
                )],
                (ScalarKind::F64, 4) => vec![wr(
                    Vec4::<f64>::read(inputs[0]).$m(Vec4::<f64>::read(inputs[1]))
                )],
                _ => return None,
            })
        };
    }
    // method(self, other: Self, t: Self::Scalar) — two vec args then a scalar
    macro_rules! float_m1vs {
        ($m:ident) => {
            Some(match (kind, n) {
                (ScalarKind::F32, 2) => vec![wr(Vec2::<f32>::read(inputs[0])
                    .$m(Vec2::<f32>::read(inputs[1]), f32::read(inputs[2])))],
                (ScalarKind::F32, 3) => vec![wr(Vec3::<f32>::read(inputs[0])
                    .$m(Vec3::<f32>::read(inputs[1]), f32::read(inputs[2])))],
                (ScalarKind::F32, 4) => vec![wr(Vec4::<f32>::read(inputs[0])
                    .$m(Vec4::<f32>::read(inputs[1]), f32::read(inputs[2])))],
                (ScalarKind::F64, 2) => vec![wr(Vec2::<f64>::read(inputs[0])
                    .$m(Vec2::<f64>::read(inputs[1]), f64::read(inputs[2])))],
                (ScalarKind::F64, 3) => vec![wr(Vec3::<f64>::read(inputs[0])
                    .$m(Vec3::<f64>::read(inputs[1]), f64::read(inputs[2])))],
                (ScalarKind::F64, 4) => vec![wr(Vec4::<f64>::read(inputs[0])
                    .$m(Vec4::<f64>::read(inputs[1]), f64::read(inputs[2])))],
                _ => return None,
            })
        };
    }
    macro_rules! float_m2 {
        ($m:ident) => {
            Some(match (kind, n) {
                (ScalarKind::F32, 2) => vec![wr(Vec2::<f32>::read(inputs[0])
                    .$m(Vec2::<f32>::read(inputs[1]), Vec2::<f32>::read(inputs[2])))],
                (ScalarKind::F32, 3) => vec![wr(Vec3::<f32>::read(inputs[0])
                    .$m(Vec3::<f32>::read(inputs[1]), Vec3::<f32>::read(inputs[2])))],
                (ScalarKind::F32, 4) => vec![wr(Vec4::<f32>::read(inputs[0])
                    .$m(Vec4::<f32>::read(inputs[1]), Vec4::<f32>::read(inputs[2])))],
                (ScalarKind::F64, 2) => vec![wr(Vec2::<f64>::read(inputs[0])
                    .$m(Vec2::<f64>::read(inputs[1]), Vec2::<f64>::read(inputs[2])))],
                (ScalarKind::F64, 3) => vec![wr(Vec3::<f64>::read(inputs[0])
                    .$m(Vec3::<f64>::read(inputs[1]), Vec3::<f64>::read(inputs[2])))],
                (ScalarKind::F64, 4) => vec![wr(Vec4::<f64>::read(inputs[0])
                    .$m(Vec4::<f64>::read(inputs[1]), Vec4::<f64>::read(inputs[2])))],
                _ => return None,
            })
        };
    }

    match intr {
        Intrinsic::Dot => float_m1!(dot),
        Intrinsic::LengthSquared => float_m0!(length_squared),
        Intrinsic::Length => float_m0!(length),
        Intrinsic::Normalize => float_m0!(normalize),
        Intrinsic::Distance => float_m1!(distance),
        Intrinsic::DistanceSquared => float_m1!(distance_squared),
        Intrinsic::Reflect => float_m1!(reflect),
        Intrinsic::ProjectOnto => float_m1!(project_onto),
        Intrinsic::RejectFrom => float_m1!(reject_from),
        Intrinsic::AngleBetween => float_m1!(angle_between),
        Intrinsic::Mix => float_m1vs!(mix),
        Intrinsic::FaceForward => float_m2!(face_forward),
        Intrinsic::MinElement => float_m0!(min_element),
        Intrinsic::MaxElement => float_m0!(max_element),
        Intrinsic::ElementSum => float_m0!(element_sum),
        Intrinsic::ElementProduct => float_m0!(element_product),
        Intrinsic::MulAdd => Some(match (kind, n) {
            (ScalarKind::F32, 2) => vec![wr(Vec2::<f32>::read(inputs[0])
                .mul_add(Vec2::<f32>::read(inputs[1]), Vec2::<f32>::read(inputs[2])))],
            (ScalarKind::F32, 3) => vec![wr(Vec3::<f32>::read(inputs[0])
                .mul_add(Vec3::<f32>::read(inputs[1]), Vec3::<f32>::read(inputs[2])))],
            (ScalarKind::F32, 4) => vec![wr(Vec4::<f32>::read(inputs[0])
                .mul_add(Vec4::<f32>::read(inputs[1]), Vec4::<f32>::read(inputs[2])))],
            (ScalarKind::F64, 2) => vec![wr(Vec2::<f64>::read(inputs[0])
                .mul_add(Vec2::<f64>::read(inputs[1]), Vec2::<f64>::read(inputs[2])))],
            (ScalarKind::F64, 3) => vec![wr(Vec3::<f64>::read(inputs[0])
                .mul_add(Vec3::<f64>::read(inputs[1]), Vec3::<f64>::read(inputs[2])))],
            (ScalarKind::F64, 4) => vec![wr(Vec4::<f64>::read(inputs[0])
                .mul_add(Vec4::<f64>::read(inputs[1]), Vec4::<f64>::read(inputs[2])))],
            _ => return None,
        }),
        Intrinsic::Refract => Some(match (kind, n) {
            (ScalarKind::F32, 2) => vec![wr(Vec2::<f32>::read(inputs[0])
                .refract(Vec2::<f32>::read(inputs[1]), f32::read(inputs[2])))],
            (ScalarKind::F32, 3) => vec![wr(Vec3::<f32>::read(inputs[0])
                .refract(Vec3::<f32>::read(inputs[1]), f32::read(inputs[2])))],
            (ScalarKind::F32, 4) => vec![wr(Vec4::<f32>::read(inputs[0])
                .refract(Vec4::<f32>::read(inputs[1]), f32::read(inputs[2])))],
            (ScalarKind::F64, 2) => vec![wr(Vec2::<f64>::read(inputs[0])
                .refract(Vec2::<f64>::read(inputs[1]), f64::read(inputs[2])))],
            (ScalarKind::F64, 3) => vec![wr(Vec3::<f64>::read(inputs[0])
                .refract(Vec3::<f64>::read(inputs[1]), f64::read(inputs[2])))],
            (ScalarKind::F64, 4) => vec![wr(Vec4::<f64>::read(inputs[0])
                .refract(Vec4::<f64>::read(inputs[1]), f64::read(inputs[2])))],
            _ => return None,
        }),
        Intrinsic::TryNormalize => match (kind, n) {
            (ScalarKind::F32, 2) => {
                let v = Vec2::<f32>::read(inputs[0]);
                let vn = v.normalize();
                match v.try_normalize() {
                    Some(n) => Some(vec![wr(true), wr(n)]),
                    None => Some(vec![wr(false), wr(vn)]),
                }
            }
            (ScalarKind::F32, 3) => {
                let v = Vec3::<f32>::read(inputs[0]);
                let vn = v.normalize();
                match v.try_normalize() {
                    Some(n) => Some(vec![wr(true), wr(n)]),
                    None => Some(vec![wr(false), wr(vn)]),
                }
            }
            (ScalarKind::F32, 4) => {
                let v = Vec4::<f32>::read(inputs[0]);
                let vn = v.normalize();
                match v.try_normalize() {
                    Some(n) => Some(vec![wr(true), wr(n)]),
                    None => Some(vec![wr(false), wr(vn)]),
                }
            }
            (ScalarKind::F64, 2) => {
                let v = Vec2::<f64>::read(inputs[0]);
                let vn = v.normalize();
                match v.try_normalize() {
                    Some(n) => Some(vec![wr(true), wr(n)]),
                    None => Some(vec![wr(false), wr(vn)]),
                }
            }
            (ScalarKind::F64, 3) => {
                let v = Vec3::<f64>::read(inputs[0]);
                let vn = v.normalize();
                match v.try_normalize() {
                    Some(n) => Some(vec![wr(true), wr(n)]),
                    None => Some(vec![wr(false), wr(vn)]),
                }
            }
            (ScalarKind::F64, 4) => {
                let v = Vec4::<f64>::read(inputs[0]);
                let vn = v.normalize();
                match v.try_normalize() {
                    Some(n) => Some(vec![wr(true), wr(n)]),
                    None => Some(vec![wr(false), wr(vn)]),
                }
            }
            _ => None,
        },
        _ => None,
    }
}
