use crate::{
    Element, Layout, ScalarKind,
    ir::{BinaryOp, Intrinsic, UnaryOp},
};
use num::{Mat2x2, Mat3x3, Mat4x4, Matrix, Vec2, Vec3, Vec4};

fn wr<T: Element>(v: T) -> Vec<u8> {
    let mut b = vec![0u8; T::LAYOUT.size()];
    v.write(&mut b);
    b
}

pub(crate) fn unary(op: UnaryOp, input: &[u8], layout: &Layout) -> Option<Vec<u8>> {
    let (kind, dim) = match layout {
        Layout::Matrix(k, d) => (*k, *d),
        _ => return None,
    };
    let cs = kind.size();
    let sl = Layout::Scalar(kind);
    let n = dim * dim;
    let mut result = vec![0u8; cs * n];
    for i in 0..n {
        let chunk = &input[i * cs..(i + 1) * cs];
        let out = crate::eval_scalar::unary(op, chunk, &sl)?;
        result[i * cs..(i + 1) * cs].copy_from_slice(&out);
    }
    Some(result)
}

pub(crate) fn binary(op: BinaryOp, inputs: [&[u8]; 2], layouts: [&Layout; 2]) -> Option<Vec<u8>> {
    let (kind, dim) = match layouts[0] {
        Layout::Matrix(k, d) => (*k, *d),
        _ => return None,
    };

    // Matrix * Vector
    if let Layout::Vector(k2, n2) = layouts[1] {
        if *k2 != kind || *n2 != dim || op != BinaryOp::Mul {
            return None;
        }
        return Some(match (kind, dim) {
            (ScalarKind::F32, 2) => {
                wr(Mat2x2::<f32>::read(inputs[0]) * Vec2::<f32>::read(inputs[1]))
            }
            (ScalarKind::F64, 2) => {
                wr(Mat2x2::<f64>::read(inputs[0]) * Vec2::<f64>::read(inputs[1]))
            }
            (ScalarKind::F32, 3) => {
                wr(Mat3x3::<f32>::read(inputs[0]) * Vec3::<f32>::read(inputs[1]))
            }
            (ScalarKind::F64, 3) => {
                wr(Mat3x3::<f64>::read(inputs[0]) * Vec3::<f64>::read(inputs[1]))
            }
            (ScalarKind::F32, 4) => {
                wr(Mat4x4::<f32>::read(inputs[0]) * Vec4::<f32>::read(inputs[1]))
            }
            (ScalarKind::F64, 4) => {
                wr(Mat4x4::<f64>::read(inputs[0]) * Vec4::<f64>::read(inputs[1]))
            }
            _ => return None,
        });
    }

    // Matrix op Scalar (same kind)
    if let Layout::Scalar(k2) = layouts[1] {
        if *k2 != kind {
            return None;
        }
        let cs = kind.size();
        let n = dim * dim;
        let sl = Layout::Scalar(kind);
        let mut result = vec![0u8; cs * n];
        for i in 0..n {
            let a = &inputs[0][i * cs..(i + 1) * cs];
            let out = crate::eval_scalar::binary(op, [a, inputs[1]], [&sl, &sl])?;
            result[i * cs..(i + 1) * cs].copy_from_slice(&out);
        }
        return Some(result);
    }

    // Matrix op Matrix (same kind and dim)
    let (k2, d2) = match layouts[1] {
        Layout::Matrix(k, d) => (*k, *d),
        _ => return None,
    };
    if k2 != kind || d2 != dim {
        return None;
    }

    let cs = kind.size();
    let n = dim * dim;
    let sl = Layout::Scalar(kind);

    match op {
        BinaryOp::Add | BinaryOp::Sub => {
            let mut result = vec![0u8; cs * n];
            for i in 0..n {
                let a = &inputs[0][i * cs..(i + 1) * cs];
                let b = &inputs[1][i * cs..(i + 1) * cs];
                let out = crate::eval_scalar::binary(op, [a, b], [&sl, &sl])?;
                result[i * cs..(i + 1) * cs].copy_from_slice(&out);
            }
            Some(result)
        }
        BinaryOp::Mul => Some(match (kind, dim) {
            (ScalarKind::F32, 2) => {
                wr(Mat2x2::<f32>::read(inputs[0]) * Mat2x2::<f32>::read(inputs[1]))
            }
            (ScalarKind::F64, 2) => {
                wr(Mat2x2::<f64>::read(inputs[0]) * Mat2x2::<f64>::read(inputs[1]))
            }
            (ScalarKind::F32, 3) => {
                wr(Mat3x3::<f32>::read(inputs[0]) * Mat3x3::<f32>::read(inputs[1]))
            }
            (ScalarKind::F64, 3) => {
                wr(Mat3x3::<f64>::read(inputs[0]) * Mat3x3::<f64>::read(inputs[1]))
            }
            (ScalarKind::F32, 4) => {
                wr(Mat4x4::<f32>::read(inputs[0]) * Mat4x4::<f32>::read(inputs[1]))
            }
            (ScalarKind::F64, 4) => {
                wr(Mat4x4::<f64>::read(inputs[0]) * Mat4x4::<f64>::read(inputs[1]))
            }
            _ => return None,
        }),
        _ => None,
    }
}

pub(crate) fn intrinsic(
    intr: Intrinsic,
    inputs: &[&[u8]],
    input_layouts: &[Layout],
    output_layouts: &[Layout],
) -> Option<Vec<Vec<u8>>> {
    // Row: extract row n from a matrix; inputs[1] is a u32 literal
    if let Intrinsic::Row = intr {
        let (kind, dim) = match input_layouts.first() {
            Some(Layout::Matrix(k, d)) => (*k, *d),
            _ => return None,
        };
        let row_n = u32::read(inputs[1]) as usize;
        let cs = kind.size();
        let col_size = cs * dim;
        let mut result = vec![0u8; cs * dim];
        for j in 0..dim {
            let src = j * col_size + row_n * cs;
            result[j * cs..(j + 1) * cs].copy_from_slice(&inputs[0][src..src + cs]);
        }
        return Some(vec![result]);
    }

    // Transpose: swap column and row indices in byte representation
    if let Intrinsic::Transpose = intr {
        let (kind, dim) = match input_layouts.first() {
            Some(Layout::Matrix(k, d)) => (*k, *d),
            _ => return None,
        };
        let cs = kind.size();
        let col_size = cs * dim;
        let mut result = vec![0u8; col_size * dim];
        for j in 0..dim {
            for i in 0..dim {
                // result.column(j)[i] = input.column(i)[j]
                let src = i * col_size + j * cs;
                let dst = j * col_size + i * cs;
                result[dst..dst + cs].copy_from_slice(&inputs[0][src..src + cs]);
            }
        }
        return Some(vec![result]);
    }

    // Diagonal: extract the diagonal into a vector
    if let Intrinsic::Diagonal = intr {
        let (kind, dim) = match input_layouts.first() {
            Some(Layout::Matrix(k, d)) => (*k, *d),
            _ => return None,
        };
        let cs = kind.size();
        let col_size = cs * dim;
        let mut result = vec![0u8; cs * dim];
        for j in 0..dim {
            let src = j * col_size + j * cs;
            result[j * cs..(j + 1) * cs].copy_from_slice(&inputs[0][src..src + cs]);
        }
        return Some(vec![result]);
    }

    // Trace: sum diagonal elements via scalar add
    if let Intrinsic::Trace = intr {
        let (kind, dim) = match input_layouts.first() {
            Some(Layout::Matrix(k, d)) => (*k, *d),
            _ => return None,
        };
        let cs = kind.size();
        let col_size = cs * dim;
        let sl = Layout::Scalar(kind);
        let mut acc = inputs[0][0..cs].to_vec();
        for j in 1..dim {
            let start = j * col_size + j * cs;
            let diag = &inputs[0][start..start + cs];
            acc = crate::eval_scalar::binary(BinaryOp::Add, [&acc, diag], [&sl, &sl])?;
        }
        return Some(vec![acc]);
    }

    // MulElements: component-wise multiply
    if let Intrinsic::MulElements = intr {
        let (kind, dim) = match input_layouts.first() {
            Some(Layout::Matrix(k, d)) => (*k, *d),
            _ => return None,
        };
        let cs = kind.size();
        let n = dim * dim;
        let sl = Layout::Scalar(kind);
        let mut result = vec![0u8; cs * n];
        for i in 0..n {
            let a = &inputs[0][i * cs..(i + 1) * cs];
            let b = &inputs[1][i * cs..(i + 1) * cs];
            let out = crate::eval_scalar::binary(BinaryOp::Mul, [a, b], [&sl, &sl])?;
            result[i * cs..(i + 1) * cs].copy_from_slice(&out);
        }
        return Some(vec![result]);
    }

    // Constructors: dispatch by first output layout
    if matches!(intr, Intrinsic::FromDiagonal | Intrinsic::Outer) {
        let (kind, dim) = match output_layouts.first() {
            Some(Layout::Matrix(k, d)) => (*k, *d),
            _ => return None,
        };
        return Some(match (intr, kind, dim) {
            (Intrinsic::FromDiagonal, ScalarKind::F32, 2) => {
                vec![wr(Mat2x2::<f32>::from_diagonal(Vec2::<f32>::read(
                    inputs[0],
                )))]
            }
            (Intrinsic::FromDiagonal, ScalarKind::F64, 2) => {
                vec![wr(Mat2x2::<f64>::from_diagonal(Vec2::<f64>::read(
                    inputs[0],
                )))]
            }
            (Intrinsic::FromDiagonal, ScalarKind::F32, 3) => {
                vec![wr(Mat3x3::<f32>::from_diagonal(Vec3::<f32>::read(
                    inputs[0],
                )))]
            }
            (Intrinsic::FromDiagonal, ScalarKind::F64, 3) => {
                vec![wr(Mat3x3::<f64>::from_diagonal(Vec3::<f64>::read(
                    inputs[0],
                )))]
            }
            (Intrinsic::FromDiagonal, ScalarKind::F32, 4) => {
                vec![wr(Mat4x4::<f32>::from_diagonal(Vec4::<f32>::read(
                    inputs[0],
                )))]
            }
            (Intrinsic::FromDiagonal, ScalarKind::F64, 4) => {
                vec![wr(Mat4x4::<f64>::from_diagonal(Vec4::<f64>::read(
                    inputs[0],
                )))]
            }
            (Intrinsic::Outer, ScalarKind::F32, 2) => vec![wr(Mat2x2::<f32>::outer(
                Vec2::<f32>::read(inputs[0]),
                Vec2::<f32>::read(inputs[1]),
            ))],
            (Intrinsic::Outer, ScalarKind::F64, 2) => vec![wr(Mat2x2::<f64>::outer(
                Vec2::<f64>::read(inputs[0]),
                Vec2::<f64>::read(inputs[1]),
            ))],
            (Intrinsic::Outer, ScalarKind::F32, 3) => vec![wr(Mat3x3::<f32>::outer(
                Vec3::<f32>::read(inputs[0]),
                Vec3::<f32>::read(inputs[1]),
            ))],
            (Intrinsic::Outer, ScalarKind::F64, 3) => vec![wr(Mat3x3::<f64>::outer(
                Vec3::<f64>::read(inputs[0]),
                Vec3::<f64>::read(inputs[1]),
            ))],
            (Intrinsic::Outer, ScalarKind::F32, 4) => vec![wr(Mat4x4::<f32>::outer(
                Vec4::<f32>::read(inputs[0]),
                Vec4::<f32>::read(inputs[1]),
            ))],
            (Intrinsic::Outer, ScalarKind::F64, 4) => vec![wr(Mat4x4::<f64>::outer(
                Vec4::<f64>::read(inputs[0]),
                Vec4::<f64>::read(inputs[1]),
            ))],
            _ => return None,
        });
    }

    // Methods: dispatch by first input layout
    let (kind, dim) = match input_layouts.first() {
        Some(Layout::Matrix(k, d)) => (*k, *d),
        _ => return None,
    };

    macro_rules! float_mat_m0 {
        ($m:ident) => {
            Some(match (kind, dim) {
                (ScalarKind::F32, 2) => vec![wr(Mat2x2::<f32>::read(inputs[0]).$m())],
                (ScalarKind::F64, 2) => vec![wr(Mat2x2::<f64>::read(inputs[0]).$m())],
                (ScalarKind::F32, 3) => vec![wr(Mat3x3::<f32>::read(inputs[0]).$m())],
                (ScalarKind::F64, 3) => vec![wr(Mat3x3::<f64>::read(inputs[0]).$m())],
                (ScalarKind::F32, 4) => vec![wr(Mat4x4::<f32>::read(inputs[0]).$m())],
                (ScalarKind::F64, 4) => vec![wr(Mat4x4::<f64>::read(inputs[0]).$m())],
                _ => return None,
            })
        };
    }

    match intr {
        Intrinsic::Determinant => float_mat_m0!(determinant),

        Intrinsic::Inverse => Some(match (kind, dim) {
            (ScalarKind::F32, 2) => {
                let m = Mat2x2::<f32>::read(inputs[0]);
                match m.inverse() {
                    Some(v) => vec![wr(true), wr(v)],
                    None => {
                        let inv_det = m.determinant().recip();
                        vec![
                            wr(false),
                            wr(Mat2x2 {
                                x: Vec2 {
                                    x: m.y.y * inv_det,
                                    y: -m.x.y * inv_det,
                                },
                                y: Vec2 {
                                    x: -m.y.x * inv_det,
                                    y: m.x.x * inv_det,
                                },
                            }),
                        ]
                    }
                }
            }
            (ScalarKind::F64, 2) => {
                let m = Mat2x2::<f64>::read(inputs[0]);
                match m.inverse() {
                    Some(v) => vec![wr(true), wr(v)],
                    None => {
                        let inv_det = m.determinant().recip();
                        vec![
                            wr(false),
                            wr(Mat2x2 {
                                x: Vec2 {
                                    x: m.y.y * inv_det,
                                    y: -m.x.y * inv_det,
                                },
                                y: Vec2 {
                                    x: -m.y.x * inv_det,
                                    y: m.x.x * inv_det,
                                },
                            }),
                        ]
                    }
                }
            }
            (ScalarKind::F32, 3) => {
                let m = Mat3x3::<f32>::read(inputs[0]);
                match m.inverse() {
                    Some(v) => vec![wr(true), wr(v)],
                    None => {
                        let inv_det = m.determinant().recip();
                        let (a, b, c) = (m.x, m.y, m.z);
                        vec![
                            wr(false),
                            wr(Mat3x3 {
                                x: Vec3 {
                                    x: (b.y * c.z - c.y * b.z) * inv_det,
                                    y: -(a.y * c.z - c.y * a.z) * inv_det,
                                    z: (a.y * b.z - b.y * a.z) * inv_det,
                                },
                                y: Vec3 {
                                    x: -(b.x * c.z - c.x * b.z) * inv_det,
                                    y: (a.x * c.z - c.x * a.z) * inv_det,
                                    z: -(a.x * b.z - b.x * a.z) * inv_det,
                                },
                                z: Vec3 {
                                    x: (b.x * c.y - c.x * b.y) * inv_det,
                                    y: -(a.x * c.y - c.x * a.y) * inv_det,
                                    z: (a.x * b.y - b.x * a.y) * inv_det,
                                },
                            }),
                        ]
                    }
                }
            }
            (ScalarKind::F64, 3) => {
                let m = Mat3x3::<f64>::read(inputs[0]);
                match m.inverse() {
                    Some(v) => vec![wr(true), wr(v)],
                    None => {
                        let inv_det = m.determinant().recip();
                        let (a, b, c) = (m.x, m.y, m.z);
                        vec![
                            wr(false),
                            wr(Mat3x3 {
                                x: Vec3 {
                                    x: (b.y * c.z - c.y * b.z) * inv_det,
                                    y: -(a.y * c.z - c.y * a.z) * inv_det,
                                    z: (a.y * b.z - b.y * a.z) * inv_det,
                                },
                                y: Vec3 {
                                    x: -(b.x * c.z - c.x * b.z) * inv_det,
                                    y: (a.x * c.z - c.x * a.z) * inv_det,
                                    z: -(a.x * b.z - b.x * a.z) * inv_det,
                                },
                                z: Vec3 {
                                    x: (b.x * c.y - c.x * b.y) * inv_det,
                                    y: -(a.x * c.y - c.x * a.y) * inv_det,
                                    z: (a.x * b.y - b.x * a.y) * inv_det,
                                },
                            }),
                        ]
                    }
                }
            }
            (ScalarKind::F32, 4) => {
                let m = Mat4x4::<f32>::read(inputs[0]);
                match m.inverse() {
                    Some(v) => vec![wr(true), wr(v)],
                    None => vec![wr(false), wr(mat4x4_adj_over_det_f32(m))],
                }
            }
            (ScalarKind::F64, 4) => {
                let m = Mat4x4::<f64>::read(inputs[0]);
                match m.inverse() {
                    Some(v) => vec![wr(true), wr(v)],
                    None => vec![wr(false), wr(mat4x4_adj_over_det_f64(m))],
                }
            }
            _ => return None,
        }),

        _ => None,
    }
}

// Adjugate divided by determinant for 4x4, without singularity guard.
// When det=0, inv_det=inf and the result has inf/NaN components.
fn mat4x4_adj_over_det_f32(m: Mat4x4<f32>) -> Mat4x4<f32> {
    let inv_det = m.determinant().recip();
    let (a, b, c, d) = (m.x, m.y, m.z, m.w);
    let m00 = b.y * (c.z * d.w - d.z * c.w) - c.y * (b.z * d.w - d.z * b.w)
        + d.y * (b.z * c.w - c.z * b.w);
    let m01 = a.y * (c.z * d.w - d.z * c.w) - c.y * (a.z * d.w - d.z * a.w)
        + d.y * (a.z * c.w - c.z * a.w);
    let m02 = a.y * (b.z * d.w - d.z * b.w) - b.y * (a.z * d.w - d.z * a.w)
        + d.y * (a.z * b.w - b.z * a.w);
    let m03 = a.y * (b.z * c.w - c.z * b.w) - b.y * (a.z * c.w - c.z * a.w)
        + c.y * (a.z * b.w - b.z * a.w);
    let m10 = b.x * (c.z * d.w - d.z * c.w) - c.x * (b.z * d.w - d.z * b.w)
        + d.x * (b.z * c.w - c.z * b.w);
    let m11 = a.x * (c.z * d.w - d.z * c.w) - c.x * (a.z * d.w - d.z * a.w)
        + d.x * (a.z * c.w - c.z * a.w);
    let m12 = a.x * (b.z * d.w - d.z * b.w) - b.x * (a.z * d.w - d.z * a.w)
        + d.x * (a.z * b.w - b.z * a.w);
    let m13 = a.x * (b.z * c.w - c.z * b.w) - b.x * (a.z * c.w - c.z * a.w)
        + c.x * (a.z * b.w - b.z * a.w);
    let m20 = b.x * (c.y * d.w - d.y * c.w) - c.x * (b.y * d.w - d.y * b.w)
        + d.x * (b.y * c.w - c.y * b.w);
    let m21 = a.x * (c.y * d.w - d.y * c.w) - c.x * (a.y * d.w - d.y * a.w)
        + d.x * (a.y * c.w - c.y * a.w);
    let m22 = a.x * (b.y * d.w - d.y * b.w) - b.x * (a.y * d.w - d.y * a.w)
        + d.x * (a.y * b.w - b.y * a.w);
    let m23 = a.x * (b.y * c.w - c.y * b.w) - b.x * (a.y * c.w - c.y * a.w)
        + c.x * (a.y * b.w - b.y * a.w);
    let m30 = b.x * (c.y * d.z - d.y * c.z) - c.x * (b.y * d.z - d.y * b.z)
        + d.x * (b.y * c.z - c.y * b.z);
    let m31 = a.x * (c.y * d.z - d.y * c.z) - c.x * (a.y * d.z - d.y * a.z)
        + d.x * (a.y * c.z - c.y * a.z);
    let m32 = a.x * (b.y * d.z - d.y * b.z) - b.x * (a.y * d.z - d.y * a.z)
        + d.x * (a.y * b.z - b.y * a.z);
    let m33 = a.x * (b.y * c.z - c.y * b.z) - b.x * (a.y * c.z - c.y * a.z)
        + c.x * (a.y * b.z - b.y * a.z);
    Mat4x4 {
        x: Vec4 {
            x: m00 * inv_det,
            y: -m01 * inv_det,
            z: m02 * inv_det,
            w: -m03 * inv_det,
        },
        y: Vec4 {
            x: -m10 * inv_det,
            y: m11 * inv_det,
            z: -m12 * inv_det,
            w: m13 * inv_det,
        },
        z: Vec4 {
            x: m20 * inv_det,
            y: -m21 * inv_det,
            z: m22 * inv_det,
            w: -m23 * inv_det,
        },
        w: Vec4 {
            x: -m30 * inv_det,
            y: m31 * inv_det,
            z: -m32 * inv_det,
            w: m33 * inv_det,
        },
    }
}

fn mat4x4_adj_over_det_f64(m: Mat4x4<f64>) -> Mat4x4<f64> {
    let inv_det = m.determinant().recip();
    let (a, b, c, d) = (m.x, m.y, m.z, m.w);
    let m00 = b.y * (c.z * d.w - d.z * c.w) - c.y * (b.z * d.w - d.z * b.w)
        + d.y * (b.z * c.w - c.z * b.w);
    let m01 = a.y * (c.z * d.w - d.z * c.w) - c.y * (a.z * d.w - d.z * a.w)
        + d.y * (a.z * c.w - c.z * a.w);
    let m02 = a.y * (b.z * d.w - d.z * b.w) - b.y * (a.z * d.w - d.z * a.w)
        + d.y * (a.z * b.w - b.z * a.w);
    let m03 = a.y * (b.z * c.w - c.z * b.w) - b.y * (a.z * c.w - c.z * a.w)
        + c.y * (a.z * b.w - b.z * a.w);
    let m10 = b.x * (c.z * d.w - d.z * c.w) - c.x * (b.z * d.w - d.z * b.w)
        + d.x * (b.z * c.w - c.z * b.w);
    let m11 = a.x * (c.z * d.w - d.z * c.w) - c.x * (a.z * d.w - d.z * a.w)
        + d.x * (a.z * c.w - c.z * a.w);
    let m12 = a.x * (b.z * d.w - d.z * b.w) - b.x * (a.z * d.w - d.z * a.w)
        + d.x * (a.z * b.w - b.z * a.w);
    let m13 = a.x * (b.z * c.w - c.z * b.w) - b.x * (a.z * c.w - c.z * a.w)
        + c.x * (a.z * b.w - b.z * a.w);
    let m20 = b.x * (c.y * d.w - d.y * c.w) - c.x * (b.y * d.w - d.y * b.w)
        + d.x * (b.y * c.w - c.y * b.w);
    let m21 = a.x * (c.y * d.w - d.y * c.w) - c.x * (a.y * d.w - d.y * a.w)
        + d.x * (a.y * c.w - c.y * a.w);
    let m22 = a.x * (b.y * d.w - d.y * b.w) - b.x * (a.y * d.w - d.y * a.w)
        + d.x * (a.y * b.w - b.y * a.w);
    let m23 = a.x * (b.y * c.w - c.y * b.w) - b.x * (a.y * c.w - c.y * a.w)
        + c.x * (a.y * b.w - b.y * a.w);
    let m30 = b.x * (c.y * d.z - d.y * c.z) - c.x * (b.y * d.z - d.y * b.z)
        + d.x * (b.y * c.z - c.y * b.z);
    let m31 = a.x * (c.y * d.z - d.y * c.z) - c.x * (a.y * d.z - d.y * a.z)
        + d.x * (a.y * c.z - c.y * a.z);
    let m32 = a.x * (b.y * d.z - d.y * b.z) - b.x * (a.y * d.z - d.y * a.z)
        + d.x * (a.y * b.z - b.y * a.z);
    let m33 = a.x * (b.y * c.z - c.y * b.z) - b.x * (a.y * c.z - c.y * a.z)
        + c.x * (a.y * b.z - b.y * a.z);
    Mat4x4 {
        x: Vec4 {
            x: m00 * inv_det,
            y: -m01 * inv_det,
            z: m02 * inv_det,
            w: -m03 * inv_det,
        },
        y: Vec4 {
            x: -m10 * inv_det,
            y: m11 * inv_det,
            z: -m12 * inv_det,
            w: m13 * inv_det,
        },
        z: Vec4 {
            x: m20 * inv_det,
            y: -m21 * inv_det,
            z: m22 * inv_det,
            w: -m23 * inv_det,
        },
        w: Vec4 {
            x: -m30 * inv_det,
            y: m31 * inv_det,
            z: -m32 * inv_det,
            w: m33 * inv_det,
        },
    }
}
