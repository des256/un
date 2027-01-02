use compute::{
    Graph, Shape,
    cpu::Reference,
    kernel::{Builder, Kernel, Sym},
};
use num::{Mat2x2, Mat3x3, Mat4x4, Matrix, Vec2, Vec3, Vec4};

fn run<In, Out, K>(inputs: &[In], kernel: &K) -> Vec<Out>
where
    In: compute::Element,
    Out: compute::Element,
    K: Kernel<In = In, Out = Out>,
{
    let g = Graph::new();
    let buf = g.input::<In>(Shape::fixed(&[inputs.len()]));
    let out = buf.map(kernel);
    let mut exec = Reference::new(&g);
    exec.feed(&buf, inputs).unwrap();
    exec.read(&out).unwrap()
}

// ─── Intrinsic::Row.1 ────────────────────────────────────────────────────────
// Intrinsic::Row takes a matrix and a u32 literal and stands for Matrix::row().

// [compute::ir::Intrinsic::Row.1]
#[test]
fn row_mat2x2_row0_computes_correctly() {
    struct K;
    impl Kernel for K {
        type In = Mat2x2<f32>;
        type Out = Vec2<f32>;
        const NAME: &'static str = "row2x2r0";
        fn call(&self, m: Mat2x2<f32>) -> Vec2<f32> {
            m.row(0)
        }
        fn build<'k>(&self, _: &'k Builder, m: Sym<'k, Mat2x2<f32>>) -> Sym<'k, Vec2<f32>> {
            m.row(0)
        }
    }
    // col-major: x=[1,2], y=[3,4]  →  row 0 = [x.x, y.x] = [1, 3]
    let input = Mat2x2 {
        x: Vec2 { x: 1.0f32, y: 2.0 },
        y: Vec2 { x: 3.0, y: 4.0 },
    };
    assert_eq!(run(&[input], &K), vec![input.row(0)]);
}

// [compute::ir::Intrinsic::Row.1]
#[test]
fn row_mat2x2_row1_computes_correctly() {
    struct K;
    impl Kernel for K {
        type In = Mat2x2<f32>;
        type Out = Vec2<f32>;
        const NAME: &'static str = "row2x2r1";
        fn call(&self, m: Mat2x2<f32>) -> Vec2<f32> {
            m.row(1)
        }
        fn build<'k>(&self, _: &'k Builder, m: Sym<'k, Mat2x2<f32>>) -> Sym<'k, Vec2<f32>> {
            m.row(1)
        }
    }
    let input = Mat2x2 {
        x: Vec2 { x: 1.0f32, y: 2.0 },
        y: Vec2 { x: 3.0, y: 4.0 },
    };
    // row 1 = [x.y, y.y] = [2, 4]
    assert_eq!(run(&[input], &K), vec![input.row(1)]);
}

// [compute::ir::Intrinsic::Row.1]
#[test]
fn row_mat3x3_row0_computes_correctly() {
    struct K;
    impl Kernel for K {
        type In = Mat3x3<f32>;
        type Out = Vec3<f32>;
        const NAME: &'static str = "row3x3r0";
        fn call(&self, m: Mat3x3<f32>) -> Vec3<f32> {
            m.row(0)
        }
        fn build<'k>(&self, _: &'k Builder, m: Sym<'k, Mat3x3<f32>>) -> Sym<'k, Vec3<f32>> {
            m.row(0)
        }
    }
    let input = Mat3x3 {
        x: Vec3 {
            x: 1.0f32,
            y: 2.0,
            z: 3.0,
        },
        y: Vec3 {
            x: 4.0,
            y: 5.0,
            z: 6.0,
        },
        z: Vec3 {
            x: 7.0,
            y: 8.0,
            z: 9.0,
        },
    };
    assert_eq!(run(&[input], &K), vec![input.row(0)]);
}

// [compute::ir::Intrinsic::Row.1]
#[test]
fn row_mat3x3_row1_computes_correctly() {
    struct K;
    impl Kernel for K {
        type In = Mat3x3<f32>;
        type Out = Vec3<f32>;
        const NAME: &'static str = "row3x3r1";
        fn call(&self, m: Mat3x3<f32>) -> Vec3<f32> {
            m.row(1)
        }
        fn build<'k>(&self, _: &'k Builder, m: Sym<'k, Mat3x3<f32>>) -> Sym<'k, Vec3<f32>> {
            m.row(1)
        }
    }
    let input = Mat3x3 {
        x: Vec3 {
            x: 1.0f32,
            y: 2.0,
            z: 3.0,
        },
        y: Vec3 {
            x: 4.0,
            y: 5.0,
            z: 6.0,
        },
        z: Vec3 {
            x: 7.0,
            y: 8.0,
            z: 9.0,
        },
    };
    assert_eq!(run(&[input], &K), vec![input.row(1)]);
}

// [compute::ir::Intrinsic::Row.1]
#[test]
fn row_mat3x3_row2_computes_correctly() {
    struct K;
    impl Kernel for K {
        type In = Mat3x3<f32>;
        type Out = Vec3<f32>;
        const NAME: &'static str = "row3x3r2";
        fn call(&self, m: Mat3x3<f32>) -> Vec3<f32> {
            m.row(2)
        }
        fn build<'k>(&self, _: &'k Builder, m: Sym<'k, Mat3x3<f32>>) -> Sym<'k, Vec3<f32>> {
            m.row(2)
        }
    }
    let input = Mat3x3 {
        x: Vec3 {
            x: 1.0f32,
            y: 2.0,
            z: 3.0,
        },
        y: Vec3 {
            x: 4.0,
            y: 5.0,
            z: 6.0,
        },
        z: Vec3 {
            x: 7.0,
            y: 8.0,
            z: 9.0,
        },
    };
    assert_eq!(run(&[input], &K), vec![input.row(2)]);
}

// [compute::ir::Intrinsic::Row.1]
#[test]
fn row_mat4x4_row0_computes_correctly() {
    struct K;
    impl Kernel for K {
        type In = Mat4x4<f32>;
        type Out = Vec4<f32>;
        const NAME: &'static str = "row4x4r0";
        fn call(&self, m: Mat4x4<f32>) -> Vec4<f32> {
            m.row(0)
        }
        fn build<'k>(&self, _: &'k Builder, m: Sym<'k, Mat4x4<f32>>) -> Sym<'k, Vec4<f32>> {
            m.row(0)
        }
    }
    let input = Mat4x4 {
        x: Vec4 {
            x: 1.0f32,
            y: 5.0,
            z: 9.0,
            w: 13.0,
        },
        y: Vec4 {
            x: 2.0,
            y: 6.0,
            z: 10.0,
            w: 14.0,
        },
        z: Vec4 {
            x: 3.0,
            y: 7.0,
            z: 11.0,
            w: 15.0,
        },
        w: Vec4 {
            x: 4.0,
            y: 8.0,
            z: 12.0,
            w: 16.0,
        },
    };
    // row 0 = [x.x, y.x, z.x, w.x] = [1, 2, 3, 4]
    assert_eq!(run(&[input], &K), vec![input.row(0)]);
}

// [compute::ir::Intrinsic::Row.1]
#[test]
fn row_mat4x4_row3_computes_correctly() {
    struct K;
    impl Kernel for K {
        type In = Mat4x4<f32>;
        type Out = Vec4<f32>;
        const NAME: &'static str = "row4x4r3";
        fn call(&self, m: Mat4x4<f32>) -> Vec4<f32> {
            m.row(3)
        }
        fn build<'k>(&self, _: &'k Builder, m: Sym<'k, Mat4x4<f32>>) -> Sym<'k, Vec4<f32>> {
            m.row(3)
        }
    }
    let input = Mat4x4 {
        x: Vec4 {
            x: 1.0f32,
            y: 5.0,
            z: 9.0,
            w: 13.0,
        },
        y: Vec4 {
            x: 2.0,
            y: 6.0,
            z: 10.0,
            w: 14.0,
        },
        z: Vec4 {
            x: 3.0,
            y: 7.0,
            z: 11.0,
            w: 15.0,
        },
        w: Vec4 {
            x: 4.0,
            y: 8.0,
            z: 12.0,
            w: 16.0,
        },
    };
    // row 3 = [x.w, y.w, z.w, w.w] = [13, 14, 15, 16]
    assert_eq!(run(&[input], &K), vec![input.row(3)]);
}

// [compute::ir::Intrinsic::Row.1]
#[test]
fn row_mat2x2_row0_and_row1_are_distinct_for_asymmetric_matrix() {
    struct Kr0;
    impl Kernel for Kr0 {
        type In = Mat2x2<f32>;
        type Out = Vec2<f32>;
        const NAME: &'static str = "row2x2r0d";
        fn call(&self, m: Mat2x2<f32>) -> Vec2<f32> {
            m.row(0)
        }
        fn build<'k>(&self, _: &'k Builder, m: Sym<'k, Mat2x2<f32>>) -> Sym<'k, Vec2<f32>> {
            m.row(0)
        }
    }
    struct Kr1;
    impl Kernel for Kr1 {
        type In = Mat2x2<f32>;
        type Out = Vec2<f32>;
        const NAME: &'static str = "row2x2r1d";
        fn call(&self, m: Mat2x2<f32>) -> Vec2<f32> {
            m.row(1)
        }
        fn build<'k>(&self, _: &'k Builder, m: Sym<'k, Mat2x2<f32>>) -> Sym<'k, Vec2<f32>> {
            m.row(1)
        }
    }
    // col-major: x=[1,3], y=[2,4]  →  row0=[1,2], row1=[3,4]
    let input = Mat2x2 {
        x: Vec2 { x: 1.0f32, y: 3.0 },
        y: Vec2 { x: 2.0, y: 4.0 },
    };
    let r0 = run(&[input], &Kr0);
    let r1 = run(&[input], &Kr1);
    assert_eq!(r0, vec![Vec2 { x: 1.0f32, y: 2.0 }]);
    assert_eq!(r1, vec![Vec2 { x: 3.0f32, y: 4.0 }]);
    assert_ne!(r0[0], r1[0]);
}

// [compute::ir::Intrinsic::Row.1]
#[test]
fn row_mat3x3_all_rows_match_host() {
    // Verify all three rows against the host Matrix::row() implementation.
    struct Kr(usize);
    impl Kernel for Kr {
        type In = Mat3x3<f32>;
        type Out = Vec3<f32>;
        const NAME: &'static str = "row3x3all";
        fn call(&self, m: Mat3x3<f32>) -> Vec3<f32> {
            m.row(self.0)
        }
        fn build<'k>(&self, _: &'k Builder, m: Sym<'k, Mat3x3<f32>>) -> Sym<'k, Vec3<f32>> {
            m.row(self.0)
        }
    }
    let input = Mat3x3 {
        x: Vec3 {
            x: 2.0f32,
            y: -1.0,
            z: 5.0,
        },
        y: Vec3 {
            x: 3.0,
            y: 0.0,
            z: -2.0,
        },
        z: Vec3 {
            x: -4.0,
            y: 7.0,
            z: 1.0,
        },
    };
    for n in 0..3 {
        let expected = vec![input.row(n)];
        assert_eq!(run(&[input], &Kr(n)), expected, "row({n}) mismatch");
    }
}

// ─── Op::Intrinsic.3 ─────────────────────────────────────────────────────────
// For inverse() (returns Option), the first output is a bool that is true when
// the method returns Some and false when it returns None.

// [compute::ir::Op::Intrinsic.3]
#[test]
fn intrinsic3_inverse_mat2x2_singular_bool_is_false() {
    struct K;
    impl Kernel for K {
        type In = Mat2x2<f32>;
        type Out = bool;
        const NAME: &'static str = "inv2_bool_f";
        fn call(&self, m: Mat2x2<f32>) -> bool {
            m.inverse().is_some()
        }
        fn build<'k>(&self, _: &'k Builder, m: Sym<'k, Mat2x2<f32>>) -> Sym<'k, bool> {
            m.inverse().is_some()
        }
    }
    // det = 1*4 - 2*2 = 0 → None → bool = false
    let singular = Mat2x2 {
        x: Vec2 { x: 1.0f32, y: 2.0 },
        y: Vec2 { x: 2.0, y: 4.0 },
    };
    assert_eq!(run(&[singular], &K), vec![false]);
}

// [compute::ir::Op::Intrinsic.3]
#[test]
fn intrinsic3_inverse_mat2x2_invertible_bool_is_true() {
    struct K;
    impl Kernel for K {
        type In = Mat2x2<f32>;
        type Out = bool;
        const NAME: &'static str = "inv2_bool_t";
        fn call(&self, m: Mat2x2<f32>) -> bool {
            m.inverse().is_some()
        }
        fn build<'k>(&self, _: &'k Builder, m: Sym<'k, Mat2x2<f32>>) -> Sym<'k, bool> {
            m.inverse().is_some()
        }
    }
    // det = 1*4 - 3*2 = -2 ≠ 0 → Some → bool = true
    let invertible = Mat2x2 {
        x: Vec2 { x: 1.0f32, y: 2.0 },
        y: Vec2 { x: 3.0, y: 4.0 },
    };
    assert_eq!(run(&[invertible], &K), vec![true]);
}

// [compute::ir::Op::Intrinsic.3]
#[test]
fn intrinsic3_inverse_mat3x3_singular_bool_is_false() {
    struct K;
    impl Kernel for K {
        type In = Mat3x3<f32>;
        type Out = bool;
        const NAME: &'static str = "inv3_bool_f";
        fn call(&self, m: Mat3x3<f32>) -> bool {
            m.inverse().is_some()
        }
        fn build<'k>(&self, _: &'k Builder, m: Sym<'k, Mat3x3<f32>>) -> Sym<'k, bool> {
            m.inverse().is_some()
        }
    }
    // Rows [1,2,3],[4,5,6],[7,8,9]: row2 = row0 + row1 shifted, det = 0
    let singular = Mat3x3 {
        x: Vec3 {
            x: 1.0f32,
            y: 4.0,
            z: 7.0,
        },
        y: Vec3 {
            x: 2.0,
            y: 5.0,
            z: 8.0,
        },
        z: Vec3 {
            x: 3.0,
            y: 6.0,
            z: 9.0,
        },
    };
    assert_eq!(run(&[singular], &K), vec![false]);
}

// [compute::ir::Op::Intrinsic.3]
#[test]
fn intrinsic3_inverse_mat3x3_invertible_bool_is_true() {
    struct K;
    impl Kernel for K {
        type In = Mat3x3<f32>;
        type Out = bool;
        const NAME: &'static str = "inv3_bool_t";
        fn call(&self, m: Mat3x3<f32>) -> bool {
            m.inverse().is_some()
        }
        fn build<'k>(&self, _: &'k Builder, m: Sym<'k, Mat3x3<f32>>) -> Sym<'k, bool> {
            m.inverse().is_some()
        }
    }
    assert_eq!(run(&[Mat3x3::IDENTITY], &K), vec![true]);
}

// [compute::ir::Op::Intrinsic.3]
#[test]
fn intrinsic3_inverse_mat4x4_singular_bool_is_false() {
    struct K;
    impl Kernel for K {
        type In = Mat4x4<f32>;
        type Out = bool;
        const NAME: &'static str = "inv4_bool_f";
        fn call(&self, m: Mat4x4<f32>) -> bool {
            m.inverse().is_some()
        }
        fn build<'k>(&self, _: &'k Builder, m: Sym<'k, Mat4x4<f32>>) -> Sym<'k, bool> {
            m.inverse().is_some()
        }
    }
    // w column is zeros → det = 0
    let singular = Mat4x4 {
        x: Vec4 {
            x: 1.0f32,
            y: 0.0,
            z: 0.0,
            w: 0.0,
        },
        y: Vec4 {
            x: 0.0,
            y: 1.0,
            z: 0.0,
            w: 0.0,
        },
        z: Vec4 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
            w: 0.0,
        },
        w: Vec4 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 0.0,
        },
    };
    assert_eq!(run(&[singular], &K), vec![false]);
}

// [compute::ir::Op::Intrinsic.3]
#[test]
fn intrinsic3_inverse_mat4x4_invertible_bool_is_true() {
    struct K;
    impl Kernel for K {
        type In = Mat4x4<f32>;
        type Out = bool;
        const NAME: &'static str = "inv4_bool_t";
        fn call(&self, m: Mat4x4<f32>) -> bool {
            m.inverse().is_some()
        }
        fn build<'k>(&self, _: &'k Builder, m: Sym<'k, Mat4x4<f32>>) -> Sym<'k, bool> {
            m.inverse().is_some()
        }
    }
    assert_eq!(run(&[Mat4x4::IDENTITY], &K), vec![true]);
}

// ─── Op::Intrinsic.4 ─────────────────────────────────────────────────────────
// When the bool is true the value is what the method returns in Some.

// [compute::ir::Op::Intrinsic.4]
#[test]
fn intrinsic4_inverse_mat2x2_value_matches_when_invertible() {
    struct K;
    impl Kernel for K {
        type In = Mat2x2<f32>;
        type Out = Mat2x2<f32>;
        const NAME: &'static str = "inv2_val";
        fn call(&self, m: Mat2x2<f32>) -> Mat2x2<f32> {
            m.inverse().unwrap()
        }
        fn build<'k>(&self, _: &'k Builder, m: Sym<'k, Mat2x2<f32>>) -> Sym<'k, Mat2x2<f32>> {
            m.inverse().unchecked()
        }
    }
    let invertible = Mat2x2 {
        x: Vec2 { x: 1.0f32, y: 2.0 },
        y: Vec2 { x: 3.0, y: 4.0 },
    };
    assert_eq!(run(&[invertible], &K), vec![invertible.inverse().unwrap()]);
}

// [compute::ir::Op::Intrinsic.4]
#[test]
fn intrinsic4_inverse_mat3x3_value_matches_when_invertible() {
    struct K;
    impl Kernel for K {
        type In = Mat3x3<f32>;
        type Out = Mat3x3<f32>;
        const NAME: &'static str = "inv3_val";
        fn call(&self, m: Mat3x3<f32>) -> Mat3x3<f32> {
            m.inverse().unwrap()
        }
        fn build<'k>(&self, _: &'k Builder, m: Sym<'k, Mat3x3<f32>>) -> Sym<'k, Mat3x3<f32>> {
            m.inverse().unchecked()
        }
    }
    // inverse of identity is identity
    let input = Mat3x3::IDENTITY;
    assert_eq!(run(&[input], &K), vec![input]);
}

// [compute::ir::Op::Intrinsic.4]
#[test]
fn intrinsic4_inverse_mat4x4_value_matches_when_invertible() {
    struct K;
    impl Kernel for K {
        type In = Mat4x4<f32>;
        type Out = Mat4x4<f32>;
        const NAME: &'static str = "inv4_val";
        fn call(&self, m: Mat4x4<f32>) -> Mat4x4<f32> {
            m.inverse().unwrap()
        }
        fn build<'k>(&self, _: &'k Builder, m: Sym<'k, Mat4x4<f32>>) -> Sym<'k, Mat4x4<f32>> {
            m.inverse().unchecked()
        }
    }
    let input = Mat4x4::IDENTITY;
    assert_eq!(run(&[input], &K), vec![input]);
}

// ─── Op::Intrinsic.5 ─────────────────────────────────────────────────────────
// When the bool is false, the value of Intrinsic::Inverse on a matrix is the
// transpose of the matrix of cofactors with each component divided by the
// determinant (adjugate / det), even when det = 0.

// [compute::ir::Op::Intrinsic.5]
#[test]
fn intrinsic5_inverse_mat2x2_singular_value_is_adjugate_over_det() {
    struct K;
    impl Kernel for K {
        type In = Mat2x2<f32>;
        type Out = Mat2x2<f32>;
        const NAME: &'static str = "inv2_adj";
        fn call(&self, m: Mat2x2<f32>) -> Mat2x2<f32> {
            // adjugate / det directly, no singularity guard
            let inv_det = m.determinant().recip();
            Mat2x2 {
                x: Vec2 {
                    x: m.y.y * inv_det,
                    y: -m.x.y * inv_det,
                },
                y: Vec2 {
                    x: -m.y.x * inv_det,
                    y: m.x.x * inv_det,
                },
            }
        }
        fn build<'k>(&self, _: &'k Builder, m: Sym<'k, Mat2x2<f32>>) -> Sym<'k, Mat2x2<f32>> {
            m.inverse().unchecked()
        }
    }
    // det = 1*4 - 2*2 = 0; adj = [[4,-2],[-2,1]]; adj/det = all inf/-inf
    let singular = Mat2x2 {
        x: Vec2 { x: 1.0f32, y: 2.0 },
        y: Vec2 { x: 2.0, y: 4.0 },
    };
    let result = run(&[singular], &K);
    let expected = K.call(singular);
    assert_eq!(result[0], expected);
    // The adjugate has no zero entries, so dividing by det=0 gives all inf/-inf
    assert!(result[0].x.x.is_infinite());
    assert!(result[0].x.y.is_infinite());
    assert!(result[0].y.x.is_infinite());
    assert!(result[0].y.y.is_infinite());
}

// [compute::ir::Op::Intrinsic.5]
#[test]
fn intrinsic5_inverse_mat2x2_singular_value_sign_matches_adjugate() {
    // Verify the sign pattern: adj/det = [+inf, -inf, -inf, +inf]
    // col 0 = [y.y/det, -x.y/det] = [4/0, -2/0] = [+inf, -inf]
    // col 1 = [-y.x/det, x.x/det] = [-2/0, 1/0] = [-inf, +inf]
    struct K;
    impl Kernel for K {
        type In = Mat2x2<f32>;
        type Out = Mat2x2<f32>;
        const NAME: &'static str = "inv2_adj2";
        fn call(&self, m: Mat2x2<f32>) -> Mat2x2<f32> {
            let inv_det = m.determinant().recip();
            Mat2x2 {
                x: Vec2 {
                    x: m.y.y * inv_det,
                    y: -m.x.y * inv_det,
                },
                y: Vec2 {
                    x: -m.y.x * inv_det,
                    y: m.x.x * inv_det,
                },
            }
        }
        fn build<'k>(&self, _: &'k Builder, m: Sym<'k, Mat2x2<f32>>) -> Sym<'k, Mat2x2<f32>> {
            m.inverse().unchecked()
        }
    }
    let singular = Mat2x2 {
        x: Vec2 { x: 1.0f32, y: 2.0 },
        y: Vec2 { x: 2.0, y: 4.0 },
    };
    let result = run(&[singular], &K);
    assert!(result[0].x.x > 0.0, "x.x should be +inf");
    assert!(result[0].x.y < 0.0, "x.y should be -inf");
    assert!(result[0].y.x < 0.0, "y.x should be -inf");
    assert!(result[0].y.y > 0.0, "y.y should be +inf");
}

// [compute::ir::Op::Intrinsic.5]
#[test]
fn intrinsic5_inverse_mat3x3_singular_value_is_adjugate_over_det() {
    struct K;
    impl Kernel for K {
        type In = Mat3x3<f32>;
        type Out = Mat3x3<f32>;
        const NAME: &'static str = "inv3_adj";
        fn call(&self, m: Mat3x3<f32>) -> Mat3x3<f32> {
            // adjugate / det directly, no singularity guard
            let inv_det = m.determinant().recip();
            let (a, b, c) = (m.x, m.y, m.z);
            Mat3x3 {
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
            }
        }
        fn build<'k>(&self, _: &'k Builder, m: Sym<'k, Mat3x3<f32>>) -> Sym<'k, Mat3x3<f32>> {
            m.inverse().unchecked()
        }
    }
    // Rows [1,2,3],[4,5,6],[7,8,9]: det=0.
    // Adjugate entries: -3,6,-3,6,-12,6,-3,6,-3 (all non-zero) → all inf/-inf.
    let singular = Mat3x3 {
        x: Vec3 {
            x: 1.0f32,
            y: 4.0,
            z: 7.0,
        },
        y: Vec3 {
            x: 2.0,
            y: 5.0,
            z: 8.0,
        },
        z: Vec3 {
            x: 3.0,
            y: 6.0,
            z: 9.0,
        },
    };
    let result = run(&[singular], &K);
    let expected = K.call(singular);
    assert_eq!(result[0], expected);
    assert!(result[0].x.x.is_infinite());
    assert!(result[0].y.y.is_infinite());
    assert!(result[0].z.z.is_infinite());
}

// [compute::ir::Op::Intrinsic.5]
#[test]
fn intrinsic5_inverse_mat2x2_singular_unwrap_or_gives_fallback() {
    // When bool=false, unwrap_or(fallback) selects the fallback.
    struct K(Mat2x2<f32>);
    impl Kernel for K {
        type In = Mat2x2<f32>;
        type Out = Mat2x2<f32>;
        const NAME: &'static str = "inv2_unwor";
        fn call(&self, m: Mat2x2<f32>) -> Mat2x2<f32> {
            m.inverse().unwrap_or(self.0)
        }
        fn build<'k>(&self, _: &'k Builder, m: Sym<'k, Mat2x2<f32>>) -> Sym<'k, Mat2x2<f32>> {
            m.inverse().unwrap_or(self.0)
        }
    }
    let sentinel = Mat2x2 {
        x: Vec2 {
            x: 99.0f32,
            y: 99.0,
        },
        y: Vec2 { x: 99.0, y: 99.0 },
    };
    let k = K(sentinel);
    let singular = Mat2x2 {
        x: Vec2 { x: 1.0f32, y: 2.0 },
        y: Vec2 { x: 2.0, y: 4.0 },
    };
    assert_eq!(run(&[singular], &k), vec![sentinel]);
}

// [compute::ir::Op::Intrinsic.5]
#[test]
fn intrinsic5_inverse_mat3x3_singular_unwrap_or_gives_fallback() {
    struct K(Mat3x3<f32>);
    impl Kernel for K {
        type In = Mat3x3<f32>;
        type Out = Mat3x3<f32>;
        const NAME: &'static str = "inv3_unwor";
        fn call(&self, m: Mat3x3<f32>) -> Mat3x3<f32> {
            m.inverse().unwrap_or(self.0)
        }
        fn build<'k>(&self, _: &'k Builder, m: Sym<'k, Mat3x3<f32>>) -> Sym<'k, Mat3x3<f32>> {
            m.inverse().unwrap_or(self.0)
        }
    }
    let sentinel = Mat3x3 {
        x: Vec3 {
            x: 99.0f32,
            y: 0.0,
            z: 0.0,
        },
        y: Vec3 {
            x: 0.0,
            y: 99.0,
            z: 0.0,
        },
        z: Vec3 {
            x: 0.0,
            y: 0.0,
            z: 99.0,
        },
    };
    let k = K(sentinel);
    let singular = Mat3x3 {
        x: Vec3 {
            x: 1.0f32,
            y: 4.0,
            z: 7.0,
        },
        y: Vec3 {
            x: 2.0,
            y: 5.0,
            z: 8.0,
        },
        z: Vec3 {
            x: 3.0,
            y: 6.0,
            z: 9.0,
        },
    };
    assert_eq!(run(&[singular], &k), vec![sentinel]);
}

// [compute::ir::Op::Intrinsic.5]
#[test]
fn intrinsic5_inverse_mat4x4_singular_unwrap_or_gives_fallback() {
    struct K(Mat4x4<f32>);
    impl Kernel for K {
        type In = Mat4x4<f32>;
        type Out = Mat4x4<f32>;
        const NAME: &'static str = "inv4_unwor";
        fn call(&self, m: Mat4x4<f32>) -> Mat4x4<f32> {
            m.inverse().unwrap_or(self.0)
        }
        fn build<'k>(&self, _: &'k Builder, m: Sym<'k, Mat4x4<f32>>) -> Sym<'k, Mat4x4<f32>> {
            m.inverse().unwrap_or(self.0)
        }
    }
    let fallback = Mat4x4::IDENTITY;
    let k = K(fallback);
    // w column is zeros → det = 0
    let singular = Mat4x4 {
        x: Vec4 {
            x: 1.0f32,
            y: 0.0,
            z: 0.0,
            w: 0.0,
        },
        y: Vec4 {
            x: 0.0,
            y: 1.0,
            z: 0.0,
            w: 0.0,
        },
        z: Vec4 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
            w: 0.0,
        },
        w: Vec4 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 0.0,
        },
    };
    assert_eq!(run(&[singular], &k), vec![fallback]);
}

// ─── Kernel.1 ────────────────────────────────────────────────────────────────
// A kernel whose host function and build() contain the same expression computes
// the same values in the reference executor as on the host.

// [compute::kernel::Kernel.1]
#[test]
fn kernel1_mat2x2_row_same_as_host() {
    struct K;
    impl Kernel for K {
        type In = Mat2x2<f32>;
        type Out = Vec2<f32>;
        const NAME: &'static str = "k1r0m";
        fn call(&self, m: Mat2x2<f32>) -> Vec2<f32> {
            m.row(0)
        }
        fn build<'k>(&self, _: &'k Builder, m: Sym<'k, Mat2x2<f32>>) -> Sym<'k, Vec2<f32>> {
            m.row(0)
        }
    }
    let inputs = [
        Mat2x2 {
            x: Vec2 { x: 1.0f32, y: 3.0 },
            y: Vec2 { x: 2.0, y: 4.0 },
        },
        Mat2x2 {
            x: Vec2 { x: -1.0f32, y: 0.0 },
            y: Vec2 { x: 5.0, y: 2.0 },
        },
    ];
    let expected: Vec<_> = inputs.iter().map(|m| m.row(0)).collect();
    assert_eq!(run(&inputs, &K), expected);
}

// [compute::kernel::Kernel.1]
#[test]
fn kernel1_mat2x2_inverse_unchecked_same_as_host_formula() {
    // Both call() and build() use adjugate/det without the singularity guard.
    struct K;
    impl Kernel for K {
        type In = Mat2x2<f32>;
        type Out = Mat2x2<f32>;
        const NAME: &'static str = "k1inv2u";
        fn call(&self, m: Mat2x2<f32>) -> Mat2x2<f32> {
            let inv_det = m.determinant().recip();
            Mat2x2 {
                x: Vec2 {
                    x: m.y.y * inv_det,
                    y: -m.x.y * inv_det,
                },
                y: Vec2 {
                    x: -m.y.x * inv_det,
                    y: m.x.x * inv_det,
                },
            }
        }
        fn build<'k>(&self, _: &'k Builder, m: Sym<'k, Mat2x2<f32>>) -> Sym<'k, Mat2x2<f32>> {
            m.inverse().unchecked()
        }
    }
    let inputs = [
        // invertible
        Mat2x2 {
            x: Vec2 { x: 1.0f32, y: 2.0 },
            y: Vec2 { x: 3.0, y: 4.0 },
        },
        // invertible diagonal
        Mat2x2 {
            x: Vec2 { x: 2.0f32, y: 0.0 },
            y: Vec2 { x: 0.0, y: 3.0 },
        },
    ];
    let expected: Vec<_> = inputs.iter().map(|&m| K.call(m)).collect();
    assert_eq!(run(&inputs, &K), expected);
}

// [compute::kernel::Kernel.1]
#[test]
fn kernel1_mat3x3_row_same_as_host() {
    struct K;
    impl Kernel for K {
        type In = Mat3x3<f32>;
        type Out = Vec3<f32>;
        const NAME: &'static str = "k1r1m3";
        fn call(&self, m: Mat3x3<f32>) -> Vec3<f32> {
            m.row(1)
        }
        fn build<'k>(&self, _: &'k Builder, m: Sym<'k, Mat3x3<f32>>) -> Sym<'k, Vec3<f32>> {
            m.row(1)
        }
    }
    let inputs = [
        Mat3x3 {
            x: Vec3 {
                x: 1.0f32,
                y: 4.0,
                z: 7.0,
            },
            y: Vec3 {
                x: 2.0,
                y: 5.0,
                z: 8.0,
            },
            z: Vec3 {
                x: 3.0,
                y: 6.0,
                z: 9.0,
            },
        },
        Mat3x3::IDENTITY,
    ];
    let expected: Vec<_> = inputs.iter().map(|m| m.row(1)).collect();
    assert_eq!(run(&inputs, &K), expected);
}

// ─── Op::Intrinsic.1 ─────────────────────────────────────────────────────────
// Op::Intrinsic outputs match the num method with the same name.

// [compute::ir::Op::Intrinsic.1]
#[test]
fn intrinsic1_transpose_mat2x2_computes_correctly() {
    struct K;
    impl Kernel for K {
        type In = Mat2x2<f32>;
        type Out = Mat2x2<f32>;
        const NAME: &'static str = "tr2x2";
        fn call(&self, m: Mat2x2<f32>) -> Mat2x2<f32> {
            m.transpose()
        }
        fn build<'k>(&self, _: &'k Builder, m: Sym<'k, Mat2x2<f32>>) -> Sym<'k, Mat2x2<f32>> {
            m.transpose()
        }
    }
    let input = Mat2x2 {
        x: Vec2 { x: 1.0f32, y: 2.0 },
        y: Vec2 { x: 3.0, y: 4.0 },
    };
    assert_eq!(run(&[input], &K), vec![input.transpose()]);
}

// [compute::ir::Op::Intrinsic.1]
#[test]
fn intrinsic1_determinant_mat2x2_computes_correctly() {
    struct K;
    impl Kernel for K {
        type In = Mat2x2<f32>;
        type Out = f32;
        const NAME: &'static str = "det2x2";
        fn call(&self, m: Mat2x2<f32>) -> f32 {
            m.determinant()
        }
        fn build<'k>(&self, _: &'k Builder, m: Sym<'k, Mat2x2<f32>>) -> Sym<'k, f32> {
            m.determinant()
        }
    }
    let inputs = [
        Mat2x2 {
            x: Vec2 { x: 1.0f32, y: 2.0 },
            y: Vec2 { x: 3.0, y: 4.0 },
        },
        Mat2x2 {
            x: Vec2 { x: 2.0f32, y: 0.0 },
            y: Vec2 { x: 0.0, y: 3.0 },
        },
        Mat2x2::IDENTITY,
    ];
    let expected: Vec<f32> = inputs.iter().map(|m| m.determinant()).collect();
    assert_eq!(run(&inputs, &K), expected);
}

// [compute::ir::Op::Intrinsic.1]
#[test]
fn intrinsic1_determinant_mat3x3_computes_correctly() {
    struct K;
    impl Kernel for K {
        type In = Mat3x3<f32>;
        type Out = f32;
        const NAME: &'static str = "det3x3";
        fn call(&self, m: Mat3x3<f32>) -> f32 {
            m.determinant()
        }
        fn build<'k>(&self, _: &'k Builder, m: Sym<'k, Mat3x3<f32>>) -> Sym<'k, f32> {
            m.determinant()
        }
    }
    let inputs = [
        Mat3x3::IDENTITY,
        Mat3x3 {
            x: Vec3 {
                x: 1.0f32,
                y: 4.0,
                z: 7.0,
            },
            y: Vec3 {
                x: 2.0,
                y: 5.0,
                z: 8.0,
            },
            z: Vec3 {
                x: 3.0,
                y: 6.0,
                z: 9.0,
            },
        },
    ];
    let expected: Vec<f32> = inputs.iter().map(|m| m.determinant()).collect();
    assert_eq!(run(&inputs, &K), expected);
}

// [compute::ir::Op::Intrinsic.1]
#[test]
fn intrinsic1_transpose_mat3x3_computes_correctly() {
    struct K;
    impl Kernel for K {
        type In = Mat3x3<f32>;
        type Out = Mat3x3<f32>;
        const NAME: &'static str = "tr3x3";
        fn call(&self, m: Mat3x3<f32>) -> Mat3x3<f32> {
            m.transpose()
        }
        fn build<'k>(&self, _: &'k Builder, m: Sym<'k, Mat3x3<f32>>) -> Sym<'k, Mat3x3<f32>> {
            m.transpose()
        }
    }
    let input = Mat3x3 {
        x: Vec3 {
            x: 1.0f32,
            y: 2.0,
            z: 3.0,
        },
        y: Vec3 {
            x: 4.0,
            y: 5.0,
            z: 6.0,
        },
        z: Vec3 {
            x: 7.0,
            y: 8.0,
            z: 9.0,
        },
    };
    assert_eq!(run(&[input], &K), vec![input.transpose()]);
}

// ─── Reference.6 ─────────────────────────────────────────────────────────────
// A step with a BinaryOp or UnaryOp whose operands are not all scalars uses the
// num operator for its type.

// [compute::cpu::Reference.6]
#[test]
fn ref6_mat2x2_add_uses_num_add() {
    struct K(Mat2x2<f32>);
    impl Kernel for K {
        type In = Mat2x2<f32>;
        type Out = Mat2x2<f32>;
        const NAME: &'static str = "m2add";
        fn call(&self, m: Mat2x2<f32>) -> Mat2x2<f32> {
            m + self.0
        }
        fn build<'k>(&self, _: &'k Builder, m: Sym<'k, Mat2x2<f32>>) -> Sym<'k, Mat2x2<f32>> {
            m + self.0
        }
    }
    let addend = Mat2x2 {
        x: Vec2 {
            x: 10.0f32,
            y: 20.0,
        },
        y: Vec2 { x: 30.0, y: 40.0 },
    };
    let k = K(addend);
    let input = Mat2x2 {
        x: Vec2 { x: 1.0f32, y: 2.0 },
        y: Vec2 { x: 3.0, y: 4.0 },
    };
    assert_eq!(run(&[input], &k), vec![input + addend]);
}

// [compute::cpu::Reference.6]
#[test]
fn ref6_mat2x2_neg_uses_num_neg() {
    struct K;
    impl Kernel for K {
        type In = Mat2x2<f32>;
        type Out = Mat2x2<f32>;
        const NAME: &'static str = "m2neg";
        fn call(&self, m: Mat2x2<f32>) -> Mat2x2<f32> {
            -m
        }
        fn build<'k>(&self, _: &'k Builder, m: Sym<'k, Mat2x2<f32>>) -> Sym<'k, Mat2x2<f32>> {
            -m
        }
    }
    let input = Mat2x2 {
        x: Vec2 { x: 1.0f32, y: -2.0 },
        y: Vec2 { x: 3.0, y: -4.0 },
    };
    assert_eq!(run(&[input], &K), vec![-input]);
}

// [compute::cpu::Reference.6]
#[test]
fn ref6_mat3x3_mul_matrix_uses_num_mul() {
    struct K(Mat3x3<f32>);
    impl Kernel for K {
        type In = Mat3x3<f32>;
        type Out = Mat3x3<f32>;
        const NAME: &'static str = "m3mul";
        fn call(&self, m: Mat3x3<f32>) -> Mat3x3<f32> {
            m * self.0
        }
        fn build<'k>(&self, _: &'k Builder, m: Sym<'k, Mat3x3<f32>>) -> Sym<'k, Mat3x3<f32>> {
            m * self.0
        }
    }
    let k = K(Mat3x3::IDENTITY);
    let input = Mat3x3 {
        x: Vec3 {
            x: 1.0f32,
            y: 2.0,
            z: 3.0,
        },
        y: Vec3 {
            x: 4.0,
            y: 5.0,
            z: 6.0,
        },
        z: Vec3 {
            x: 7.0,
            y: 8.0,
            z: 9.0,
        },
    };
    // M * I = M
    assert_eq!(run(&[input], &k), vec![input]);
}

// ─── Field.1 ─────────────────────────────────────────────────────────────────
// Op::Field on a matrix gives the column at that index.

// [compute::ir::Op::Field.1]
#[test]
fn field1_mat2x2_column0_is_x() {
    struct K;
    impl Kernel for K {
        type In = Mat2x2<f32>;
        type Out = Vec2<f32>;
        const NAME: &'static str = "m2f0";
        fn call(&self, m: Mat2x2<f32>) -> Vec2<f32> {
            m.x
        }
        fn build<'k>(&self, _: &'k Builder, m: Sym<'k, Mat2x2<f32>>) -> Sym<'k, Vec2<f32>> {
            m.x()
        }
    }
    let input = Mat2x2 {
        x: Vec2 { x: 5.0f32, y: 6.0 },
        y: Vec2 { x: 7.0, y: 8.0 },
    };
    assert_eq!(run(&[input], &K), vec![input.x]);
}

// [compute::ir::Op::Field.1]
#[test]
fn field1_mat2x2_column1_is_y() {
    struct K;
    impl Kernel for K {
        type In = Mat2x2<f32>;
        type Out = Vec2<f32>;
        const NAME: &'static str = "m2f1";
        fn call(&self, m: Mat2x2<f32>) -> Vec2<f32> {
            m.y
        }
        fn build<'k>(&self, _: &'k Builder, m: Sym<'k, Mat2x2<f32>>) -> Sym<'k, Vec2<f32>> {
            m.y()
        }
    }
    let input = Mat2x2 {
        x: Vec2 { x: 5.0f32, y: 6.0 },
        y: Vec2 { x: 7.0, y: 8.0 },
    };
    assert_eq!(run(&[input], &K), vec![input.y]);
}

// [compute::ir::Op::Field.1]
#[test]
fn field1_mat3x3_columns_x_y_z_correct() {
    struct Kx;
    impl Kernel for Kx {
        type In = Mat3x3<f32>;
        type Out = Vec3<f32>;
        const NAME: &'static str = "m3fx";
        fn call(&self, m: Mat3x3<f32>) -> Vec3<f32> {
            m.x
        }
        fn build<'k>(&self, _: &'k Builder, m: Sym<'k, Mat3x3<f32>>) -> Sym<'k, Vec3<f32>> {
            m.x()
        }
    }
    struct Kz;
    impl Kernel for Kz {
        type In = Mat3x3<f32>;
        type Out = Vec3<f32>;
        const NAME: &'static str = "m3fz";
        fn call(&self, m: Mat3x3<f32>) -> Vec3<f32> {
            m.z
        }
        fn build<'k>(&self, _: &'k Builder, m: Sym<'k, Mat3x3<f32>>) -> Sym<'k, Vec3<f32>> {
            m.z()
        }
    }
    let input = Mat3x3 {
        x: Vec3 {
            x: 1.0f32,
            y: 2.0,
            z: 3.0,
        },
        y: Vec3 {
            x: 4.0,
            y: 5.0,
            z: 6.0,
        },
        z: Vec3 {
            x: 7.0,
            y: 8.0,
            z: 9.0,
        },
    };
    assert_eq!(run(&[input], &Kx), vec![input.x]);
    assert_eq!(run(&[input], &Kz), vec![input.z]);
    assert_ne!(run(&[input], &Kx)[0], run(&[input], &Kz)[0]);
}

// ─── Construct.1 ─────────────────────────────────────────────────────────────
// Op::Construct assembles the output from fields/columns in order.

// [compute::ir::Op::Construct.1]
#[test]
fn construct1_mat2x2_assembles_columns_in_order() {
    struct K;
    impl Kernel for K {
        type In = Mat2x2<f32>;
        type Out = Mat2x2<f32>;
        const NAME: &'static str = "m2constr";
        fn call(&self, m: Mat2x2<f32>) -> Mat2x2<f32> {
            // swap columns
            Mat2x2 { x: m.y, y: m.x }
        }
        fn build<'k>(&self, b: &'k Builder, m: Sym<'k, Mat2x2<f32>>) -> Sym<'k, Mat2x2<f32>> {
            let cx = m.x();
            let cy = m.y();
            b.construct::<Mat2x2<f32>>(&[cy.value(), cx.value()])
        }
    }
    let input = Mat2x2 {
        x: Vec2 { x: 1.0f32, y: 2.0 },
        y: Vec2 { x: 3.0, y: 4.0 },
    };
    let expected = Mat2x2 {
        x: input.y,
        y: input.x,
    };
    assert_eq!(run(&[input], &K), vec![expected]);
}
