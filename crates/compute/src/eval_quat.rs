use crate::{
    Element, Layout, ScalarKind,
    ir::{BinaryOp, Intrinsic, UnaryOp},
};
use num::{Mat3x3, Quat, Vec3, Vec4};

fn wr<T: Element>(v: T) -> Vec<u8> {
    let mut b = vec![0u8; T::LAYOUT.size()];
    v.write(&mut b);
    b
}

pub(crate) fn unary(op: UnaryOp, input: &[u8], layout: &Layout) -> Option<Vec<u8>> {
    let kind = match layout {
        Layout::Quaternion(k) => *k,
        _ => return None,
    };
    Some(match (op, kind) {
        (UnaryOp::Neg, ScalarKind::F32) => wr(-Quat::<f32>::read(input)),
        (UnaryOp::Neg, ScalarKind::F64) => wr(-Quat::<f64>::read(input)),
        _ => return None,
    })
}

pub(crate) fn binary(op: BinaryOp, inputs: [&[u8]; 2], layouts: [&Layout; 2]) -> Option<Vec<u8>> {
    let kind = match layouts[0] {
        Layout::Quaternion(k) => *k,
        _ => return None,
    };

    // Quat * Vec3 => Vec3
    if let Layout::Vector(k2, n2) = layouts[1] {
        if *k2 != kind || *n2 != 3 || op != BinaryOp::Mul {
            return None;
        }
        return Some(match kind {
            ScalarKind::F32 => wr(Quat::<f32>::read(inputs[0]) * Vec3::<f32>::read(inputs[1])),
            ScalarKind::F64 => wr(Quat::<f64>::read(inputs[0]) * Vec3::<f64>::read(inputs[1])),
            _ => return None,
        });
    }

    // Quat op Scalar
    if let Layout::Scalar(k2) = layouts[1] {
        if *k2 != kind {
            return None;
        }
        return Some(match (op, kind) {
            (BinaryOp::Mul, ScalarKind::F32) => {
                wr(Quat::<f32>::read(inputs[0]) * f32::read(inputs[1]))
            }
            (BinaryOp::Mul, ScalarKind::F64) => {
                wr(Quat::<f64>::read(inputs[0]) * f64::read(inputs[1]))
            }
            (BinaryOp::Div, ScalarKind::F32) => {
                wr(Quat::<f32>::read(inputs[0]) / f32::read(inputs[1]))
            }
            (BinaryOp::Div, ScalarKind::F64) => {
                wr(Quat::<f64>::read(inputs[0]) / f64::read(inputs[1]))
            }
            _ => return None,
        });
    }

    // Quat op Quat
    let k2 = match layouts[1] {
        Layout::Quaternion(k) => *k,
        _ => return None,
    };
    if k2 != kind {
        return None;
    }

    Some(match (op, kind) {
        (BinaryOp::Add, ScalarKind::F32) => {
            wr(Quat::<f32>::read(inputs[0]) + Quat::<f32>::read(inputs[1]))
        }
        (BinaryOp::Add, ScalarKind::F64) => {
            wr(Quat::<f64>::read(inputs[0]) + Quat::<f64>::read(inputs[1]))
        }
        (BinaryOp::Sub, ScalarKind::F32) => {
            wr(Quat::<f32>::read(inputs[0]) - Quat::<f32>::read(inputs[1]))
        }
        (BinaryOp::Sub, ScalarKind::F64) => {
            wr(Quat::<f64>::read(inputs[0]) - Quat::<f64>::read(inputs[1]))
        }
        (BinaryOp::Mul, ScalarKind::F32) => {
            wr(Quat::<f32>::read(inputs[0]) * Quat::<f32>::read(inputs[1]))
        }
        (BinaryOp::Mul, ScalarKind::F64) => {
            wr(Quat::<f64>::read(inputs[0]) * Quat::<f64>::read(inputs[1]))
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
    // Constructors: dispatch by first output layout (Quaternion)
    let is_constructor = matches!(
        intr,
        Intrinsic::FromVec4
            | Intrinsic::FromAxisAngle
            | Intrinsic::FromRotationX
            | Intrinsic::FromRotationY
            | Intrinsic::FromRotationZ
            | Intrinsic::FromMat3x3
    );
    if is_constructor {
        let kind = match output_layouts.first() {
            Some(Layout::Quaternion(k)) => *k,
            _ => return None,
        };
        return Some(match (intr, kind) {
            (Intrinsic::FromVec4, ScalarKind::F32) => {
                vec![wr(Quat::<f32>::from_vec4(Vec4::<f32>::read(inputs[0])))]
            }
            (Intrinsic::FromVec4, ScalarKind::F64) => {
                vec![wr(Quat::<f64>::from_vec4(Vec4::<f64>::read(inputs[0])))]
            }
            (Intrinsic::FromAxisAngle, ScalarKind::F32) => vec![wr(Quat::<f32>::from_axis_angle(
                Vec3::<f32>::read(inputs[0]),
                f32::read(inputs[1]),
            ))],
            (Intrinsic::FromAxisAngle, ScalarKind::F64) => vec![wr(Quat::<f64>::from_axis_angle(
                Vec3::<f64>::read(inputs[0]),
                f64::read(inputs[1]),
            ))],
            (Intrinsic::FromRotationX, ScalarKind::F32) => {
                vec![wr(Quat::<f32>::from_rotation_x(f32::read(inputs[0])))]
            }
            (Intrinsic::FromRotationX, ScalarKind::F64) => {
                vec![wr(Quat::<f64>::from_rotation_x(f64::read(inputs[0])))]
            }
            (Intrinsic::FromRotationY, ScalarKind::F32) => {
                vec![wr(Quat::<f32>::from_rotation_y(f32::read(inputs[0])))]
            }
            (Intrinsic::FromRotationY, ScalarKind::F64) => {
                vec![wr(Quat::<f64>::from_rotation_y(f64::read(inputs[0])))]
            }
            (Intrinsic::FromRotationZ, ScalarKind::F32) => {
                vec![wr(Quat::<f32>::from_rotation_z(f32::read(inputs[0])))]
            }
            (Intrinsic::FromRotationZ, ScalarKind::F64) => {
                vec![wr(Quat::<f64>::from_rotation_z(f64::read(inputs[0])))]
            }
            (Intrinsic::FromMat3x3, ScalarKind::F32) => {
                vec![wr(Quat::<f32>::from_mat3x3(Mat3x3::<f32>::read(inputs[0])))]
            }
            (Intrinsic::FromMat3x3, ScalarKind::F64) => {
                vec![wr(Quat::<f64>::from_mat3x3(Mat3x3::<f64>::read(inputs[0])))]
            }
            _ => return None,
        });
    }

    // Methods: dispatch by first input layout (Quaternion)
    let kind = match input_layouts.first() {
        Some(Layout::Quaternion(k)) => *k,
        _ => return None,
    };

    macro_rules! quat_m0 {
        ($m:ident) => {
            Some(match kind {
                ScalarKind::F32 => vec![wr(Quat::<f32>::read(inputs[0]).$m())],
                ScalarKind::F64 => vec![wr(Quat::<f64>::read(inputs[0]).$m())],
                _ => return None,
            })
        };
    }
    macro_rules! quat_m1 {
        ($m:ident) => {
            Some(match kind {
                ScalarKind::F32 => vec![wr(
                    Quat::<f32>::read(inputs[0]).$m(Quat::<f32>::read(inputs[1]))
                )],
                ScalarKind::F64 => vec![wr(
                    Quat::<f64>::read(inputs[0]).$m(Quat::<f64>::read(inputs[1]))
                )],
                _ => return None,
            })
        };
    }

    match intr {
        Intrinsic::Dot => quat_m1!(dot),
        Intrinsic::LengthSquared => quat_m0!(length_squared),
        Intrinsic::Length => quat_m0!(length),
        Intrinsic::Normalize => quat_m0!(normalize),
        Intrinsic::Conj => quat_m0!(conj),
        Intrinsic::Inverse => quat_m0!(inverse),
        Intrinsic::IsNan => quat_m0!(is_nan),
        Intrinsic::IsFinite => quat_m0!(is_finite),
        Intrinsic::ToVec4 => quat_m0!(to_vec4),
        Intrinsic::ToMat3x3 => quat_m0!(to_mat3x3),
        Intrinsic::ToMat4x4 => quat_m0!(to_mat4x4),
        Intrinsic::Lerp => Some(match kind {
            ScalarKind::F32 => vec![wr(Quat::<f32>::read(inputs[0])
                .lerp(Quat::<f32>::read(inputs[1]), f32::read(inputs[2])))],
            ScalarKind::F64 => vec![wr(Quat::<f64>::read(inputs[0])
                .lerp(Quat::<f64>::read(inputs[1]), f64::read(inputs[2])))],
            _ => return None,
        }),
        Intrinsic::Slerp => Some(match kind {
            ScalarKind::F32 => vec![wr(Quat::<f32>::read(inputs[0])
                .slerp(Quat::<f32>::read(inputs[1]), f32::read(inputs[2])))],
            ScalarKind::F64 => vec![wr(Quat::<f64>::read(inputs[0])
                .slerp(Quat::<f64>::read(inputs[1]), f64::read(inputs[2])))],
            _ => return None,
        }),
        Intrinsic::ToAxisAngle => Some(match kind {
            ScalarKind::F32 => {
                let (axis, angle) = Quat::<f32>::read(inputs[0]).to_axis_angle();
                vec![wr(axis), wr(angle)]
            }
            ScalarKind::F64 => {
                let (axis, angle) = Quat::<f64>::read(inputs[0]).to_axis_angle();
                vec![wr(axis), wr(angle)]
            }
            _ => return None,
        }),
        _ => None,
    }
}
