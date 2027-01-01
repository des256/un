use compute::{
    Graph, Shape,
    cpu::Reference,
    kernel::{Builder, Kernel, Sym},
};
use num::{Complex, Mat3x3, Mat4x4, Quat, Vec3, Vec4};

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

// =============================================================================
// Op::Field.1 — Quat<f32>
// =============================================================================

// [compute::ir::Op::Field.1]
#[test]
fn field_quat_x_returns_x() {
    struct K;
    impl Kernel for K {
        type In = Quat<f32>;
        type Out = f32;
        const NAME: &'static str = "qfx";
        fn call(&self, q: Quat<f32>) -> f32 {
            q.x
        }
        fn build<'k>(&self, _: &'k Builder, q: Sym<'k, Quat<f32>>) -> Sym<'k, f32> {
            q.x()
        }
    }
    let inputs = [
        Quat {
            x: 1.0f32,
            y: 2.0,
            z: 3.0,
            w: 4.0,
        },
        Quat {
            x: -5.0,
            y: 6.0,
            z: 0.0,
            w: 1.0,
        },
    ];
    assert_eq!(run(&inputs, &K), vec![1.0f32, -5.0]);
}

// [compute::ir::Op::Field.1]
#[test]
fn field_quat_y_returns_y() {
    struct K;
    impl Kernel for K {
        type In = Quat<f32>;
        type Out = f32;
        const NAME: &'static str = "qfy";
        fn call(&self, q: Quat<f32>) -> f32 {
            q.y
        }
        fn build<'k>(&self, _: &'k Builder, q: Sym<'k, Quat<f32>>) -> Sym<'k, f32> {
            q.y()
        }
    }
    let inputs = [Quat {
        x: 1.0f32,
        y: 2.0,
        z: 3.0,
        w: 4.0,
    }];
    assert_eq!(run(&inputs, &K), vec![2.0f32]);
}

// [compute::ir::Op::Field.1]
#[test]
fn field_quat_z_returns_z() {
    struct K;
    impl Kernel for K {
        type In = Quat<f32>;
        type Out = f32;
        const NAME: &'static str = "qfz";
        fn call(&self, q: Quat<f32>) -> f32 {
            q.z
        }
        fn build<'k>(&self, _: &'k Builder, q: Sym<'k, Quat<f32>>) -> Sym<'k, f32> {
            q.z()
        }
    }
    let inputs = [Quat {
        x: 1.0f32,
        y: 2.0,
        z: 3.0,
        w: 4.0,
    }];
    assert_eq!(run(&inputs, &K), vec![3.0f32]);
}

// [compute::ir::Op::Field.1]
#[test]
fn field_quat_w_returns_w() {
    struct K;
    impl Kernel for K {
        type In = Quat<f32>;
        type Out = f32;
        const NAME: &'static str = "qfw";
        fn call(&self, q: Quat<f32>) -> f32 {
            q.w
        }
        fn build<'k>(&self, _: &'k Builder, q: Sym<'k, Quat<f32>>) -> Sym<'k, f32> {
            q.w()
        }
    }
    let inputs = [Quat {
        x: 1.0f32,
        y: 2.0,
        z: 3.0,
        w: 4.0,
    }];
    assert_eq!(run(&inputs, &K), vec![4.0f32]);
}

// [compute::ir::Op::Field.1]
#[test]
fn field_quat_xyzw_are_distinct_components() {
    struct Kx;
    impl Kernel for Kx {
        type In = Quat<f32>;
        type Out = f32;
        const NAME: &'static str = "qfxd";
        fn call(&self, q: Quat<f32>) -> f32 {
            q.x
        }
        fn build<'k>(&self, _: &'k Builder, q: Sym<'k, Quat<f32>>) -> Sym<'k, f32> {
            q.x()
        }
    }
    struct Ky;
    impl Kernel for Ky {
        type In = Quat<f32>;
        type Out = f32;
        const NAME: &'static str = "qfyd";
        fn call(&self, q: Quat<f32>) -> f32 {
            q.y
        }
        fn build<'k>(&self, _: &'k Builder, q: Sym<'k, Quat<f32>>) -> Sym<'k, f32> {
            q.y()
        }
    }
    struct Kz;
    impl Kernel for Kz {
        type In = Quat<f32>;
        type Out = f32;
        const NAME: &'static str = "qfzd";
        fn call(&self, q: Quat<f32>) -> f32 {
            q.z
        }
        fn build<'k>(&self, _: &'k Builder, q: Sym<'k, Quat<f32>>) -> Sym<'k, f32> {
            q.z()
        }
    }
    struct Kw;
    impl Kernel for Kw {
        type In = Quat<f32>;
        type Out = f32;
        const NAME: &'static str = "qfwd";
        fn call(&self, q: Quat<f32>) -> f32 {
            q.w
        }
        fn build<'k>(&self, _: &'k Builder, q: Sym<'k, Quat<f32>>) -> Sym<'k, f32> {
            q.w()
        }
    }
    let input = [Quat {
        x: 1.0f32,
        y: 2.0,
        z: 3.0,
        w: 4.0,
    }];
    assert_eq!(run(&input, &Kx), vec![1.0f32]);
    assert_eq!(run(&input, &Ky), vec![2.0f32]);
    assert_eq!(run(&input, &Kz), vec![3.0f32]);
    assert_eq!(run(&input, &Kw), vec![4.0f32]);
}

// =============================================================================
// Op::Field.1 — Complex<f32>
// =============================================================================

// [compute::ir::Op::Field.1]
#[test]
fn field_complex_re_returns_re() {
    struct K;
    impl Kernel for K {
        type In = Complex<f32>;
        type Out = f32;
        const NAME: &'static str = "cfre";
        fn call(&self, c: Complex<f32>) -> f32 {
            c.re
        }
        fn build<'k>(&self, _: &'k Builder, c: Sym<'k, Complex<f32>>) -> Sym<'k, f32> {
            c.re()
        }
    }
    let inputs = [
        Complex {
            re: 3.0f32,
            im: 4.0,
        },
        Complex { re: -1.0, im: 0.5 },
    ];
    assert_eq!(run(&inputs, &K), vec![3.0f32, -1.0]);
}

// [compute::ir::Op::Field.1]
#[test]
fn field_complex_im_returns_im() {
    struct K;
    impl Kernel for K {
        type In = Complex<f32>;
        type Out = f32;
        const NAME: &'static str = "cfim";
        fn call(&self, c: Complex<f32>) -> f32 {
            c.im
        }
        fn build<'k>(&self, _: &'k Builder, c: Sym<'k, Complex<f32>>) -> Sym<'k, f32> {
            c.im()
        }
    }
    let inputs = [Complex {
        re: 3.0f32,
        im: 4.0,
    }];
    assert_eq!(run(&inputs, &K), vec![4.0f32]);
}

// [compute::ir::Op::Field.1]
#[test]
fn field_complex_re_and_im_are_distinct() {
    struct Kr;
    impl Kernel for Kr {
        type In = Complex<f32>;
        type Out = f32;
        const NAME: &'static str = "cfredist";
        fn call(&self, c: Complex<f32>) -> f32 {
            c.re
        }
        fn build<'k>(&self, _: &'k Builder, c: Sym<'k, Complex<f32>>) -> Sym<'k, f32> {
            c.re()
        }
    }
    struct Ki;
    impl Kernel for Ki {
        type In = Complex<f32>;
        type Out = f32;
        const NAME: &'static str = "cfimdist";
        fn call(&self, c: Complex<f32>) -> f32 {
            c.im
        }
        fn build<'k>(&self, _: &'k Builder, c: Sym<'k, Complex<f32>>) -> Sym<'k, f32> {
            c.im()
        }
    }
    let input = [Complex {
        re: 7.0f32,
        im: 13.0,
    }];
    let re = run(&input, &Kr);
    let im = run(&input, &Ki);
    assert_eq!(re, vec![7.0f32]);
    assert_eq!(im, vec![13.0f32]);
    assert_ne!(re[0], im[0]);
}

// =============================================================================
// Op::Construct.1 — Quat<f32>
// =============================================================================

// [compute::ir::Op::Construct.1]
#[test]
fn construct_quat_assembles_from_xyzw_in_order() {
    // Swap x and w to verify fields are placed in the position given by construct order
    struct K;
    impl Kernel for K {
        type In = Quat<f32>;
        type Out = Quat<f32>;
        const NAME: &'static str = "qcswap";
        fn call(&self, q: Quat<f32>) -> Quat<f32> {
            Quat {
                x: q.w,
                y: q.y,
                z: q.z,
                w: q.x,
            }
        }
        fn build<'k>(&self, b: &'k Builder, q: Sym<'k, Quat<f32>>) -> Sym<'k, Quat<f32>> {
            let x = q.x();
            let y = q.y();
            let z = q.z();
            let w = q.w();
            b.construct::<Quat<f32>>(&[w.value(), y.value(), z.value(), x.value()])
        }
    }
    assert_eq!(
        run(
            &[Quat {
                x: 1.0f32,
                y: 2.0,
                z: 3.0,
                w: 4.0
            }],
            &K
        ),
        vec![Quat {
            x: 4.0f32,
            y: 2.0,
            z: 3.0,
            w: 1.0
        }]
    );
}

// [compute::ir::Op::Construct.1]
#[test]
fn construct_quat_identity_roundtrip() {
    // Deconstruct then reconstruct in the same order gives back the original
    struct K;
    impl Kernel for K {
        type In = Quat<f32>;
        type Out = Quat<f32>;
        const NAME: &'static str = "qcid";
        fn call(&self, q: Quat<f32>) -> Quat<f32> {
            q
        }
        fn build<'k>(&self, b: &'k Builder, q: Sym<'k, Quat<f32>>) -> Sym<'k, Quat<f32>> {
            let x = q.x();
            let y = q.y();
            let z = q.z();
            let w = q.w();
            b.construct::<Quat<f32>>(&[x.value(), y.value(), z.value(), w.value()])
        }
    }
    let inputs = [
        Quat {
            x: 1.0f32,
            y: 2.0,
            z: 3.0,
            w: 4.0,
        },
        Quat {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 1.0,
        },
    ];
    assert_eq!(run(&inputs, &K), inputs.to_vec());
}

// =============================================================================
// Op::Construct.1 — Complex<f32>
// =============================================================================

// [compute::ir::Op::Construct.1]
#[test]
fn construct_complex_assembles_from_re_im_in_order() {
    // Swap re and im to verify field positions
    struct K;
    impl Kernel for K {
        type In = Complex<f32>;
        type Out = Complex<f32>;
        const NAME: &'static str = "ccswap";
        fn call(&self, c: Complex<f32>) -> Complex<f32> {
            Complex { re: c.im, im: c.re }
        }
        fn build<'k>(&self, b: &'k Builder, c: Sym<'k, Complex<f32>>) -> Sym<'k, Complex<f32>> {
            let re = c.re();
            let im = c.im();
            b.construct::<Complex<f32>>(&[im.value(), re.value()])
        }
    }
    assert_eq!(
        run(
            &[Complex {
                re: 3.0f32,
                im: 4.0
            }],
            &K
        ),
        vec![Complex {
            re: 4.0f32,
            im: 3.0
        }]
    );
}

// [compute::ir::Op::Construct.1]
#[test]
fn construct_complex_identity_roundtrip() {
    struct K;
    impl Kernel for K {
        type In = Complex<f32>;
        type Out = Complex<f32>;
        const NAME: &'static str = "ccid";
        fn call(&self, c: Complex<f32>) -> Complex<f32> {
            c
        }
        fn build<'k>(&self, b: &'k Builder, c: Sym<'k, Complex<f32>>) -> Sym<'k, Complex<f32>> {
            let re = c.re();
            let im = c.im();
            b.construct::<Complex<f32>>(&[re.value(), im.value()])
        }
    }
    let inputs = [
        Complex {
            re: 1.5f32,
            im: -2.5,
        },
        Complex { re: 0.0, im: 1.0 },
    ];
    assert_eq!(run(&inputs, &K), inputs.to_vec());
}

// =============================================================================
// Op::Intrinsic.1 + Kernel.1 — Quat<f32> methods
// =============================================================================

// [compute::ir::Op::Intrinsic.1]
#[test]
fn intrinsic_quat_dot_computes_dot_product() {
    struct K(Quat<f32>);
    impl Kernel for K {
        type In = Quat<f32>;
        type Out = f32;
        const NAME: &'static str = "qdot";
        fn call(&self, q: Quat<f32>) -> f32 {
            q.dot(self.0)
        }
        fn build<'k>(&self, _: &'k Builder, q: Sym<'k, Quat<f32>>) -> Sym<'k, f32> {
            q.dot(self.0)
        }
    }
    let k = K(Quat {
        x: 1.0f32,
        y: 0.0,
        z: 0.0,
        w: 0.0,
    });
    let inputs = [
        Quat {
            x: 2.0f32,
            y: 3.0,
            z: 4.0,
            w: 5.0,
        },
        Quat {
            x: -1.0,
            y: 2.0,
            z: 0.0,
            w: 1.0,
        },
    ];
    let expected: Vec<f32> = inputs.iter().map(|&q| k.call(q)).collect();
    assert_eq!(run(&inputs, &k), expected);
}

// [compute::ir::Op::Intrinsic.1]
#[test]
fn intrinsic_quat_length_computes_length() {
    struct K;
    impl Kernel for K {
        type In = Quat<f32>;
        type Out = f32;
        const NAME: &'static str = "qlen";
        fn call(&self, q: Quat<f32>) -> f32 {
            q.length()
        }
        fn build<'k>(&self, _: &'k Builder, q: Sym<'k, Quat<f32>>) -> Sym<'k, f32> {
            q.length()
        }
    }
    let inputs = [
        Quat {
            x: 0.0f32,
            y: 0.0,
            z: 0.0,
            w: 1.0,
        },
        Quat {
            x: 1.0,
            y: 2.0,
            z: 3.0,
            w: 4.0,
        },
    ];
    let expected: Vec<f32> = inputs.iter().map(|&q| K.call(q)).collect();
    assert_eq!(run(&inputs, &K), expected);
}

// [compute::ir::Op::Intrinsic.1]
#[test]
fn intrinsic_quat_length_squared_computes_length_squared() {
    struct K;
    impl Kernel for K {
        type In = Quat<f32>;
        type Out = f32;
        const NAME: &'static str = "qlsq";
        fn call(&self, q: Quat<f32>) -> f32 {
            q.length_squared()
        }
        fn build<'k>(&self, _: &'k Builder, q: Sym<'k, Quat<f32>>) -> Sym<'k, f32> {
            q.length_squared()
        }
    }
    let inputs = [
        Quat {
            x: 1.0f32,
            y: 2.0,
            z: 3.0,
            w: 4.0,
        },
        Quat {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 1.0,
        },
    ];
    let expected: Vec<f32> = inputs.iter().map(|&q| K.call(q)).collect();
    assert_eq!(run(&inputs, &K), expected);
}

// [compute::ir::Op::Intrinsic.1]
#[test]
fn intrinsic_quat_normalize_computes_normalize() {
    struct K;
    impl Kernel for K {
        type In = Quat<f32>;
        type Out = Quat<f32>;
        const NAME: &'static str = "qnorm";
        fn call(&self, q: Quat<f32>) -> Quat<f32> {
            q.normalize()
        }
        fn build<'k>(&self, _: &'k Builder, q: Sym<'k, Quat<f32>>) -> Sym<'k, Quat<f32>> {
            q.normalize()
        }
    }
    let inputs = [
        Quat {
            x: 1.0f32,
            y: 2.0,
            z: 3.0,
            w: 4.0,
        },
        Quat {
            x: 0.0,
            y: 0.0,
            z: 1.0,
            w: 0.0,
        },
    ];
    let expected: Vec<Quat<f32>> = inputs.iter().map(|&q| K.call(q)).collect();
    assert_eq!(run(&inputs, &K), expected);
}

// [compute::ir::Op::Intrinsic.1]
#[test]
fn intrinsic_quat_conj_computes_conj() {
    struct K;
    impl Kernel for K {
        type In = Quat<f32>;
        type Out = Quat<f32>;
        const NAME: &'static str = "qconj";
        fn call(&self, q: Quat<f32>) -> Quat<f32> {
            q.conj()
        }
        fn build<'k>(&self, _: &'k Builder, q: Sym<'k, Quat<f32>>) -> Sym<'k, Quat<f32>> {
            q.conj()
        }
    }
    // conj negates xyz, keeps w
    assert_eq!(
        run(
            &[Quat {
                x: 1.0f32,
                y: 2.0,
                z: 3.0,
                w: 4.0
            }],
            &K
        ),
        vec![Quat {
            x: -1.0f32,
            y: -2.0,
            z: -3.0,
            w: 4.0
        }]
    );
}

// [compute::ir::Op::Intrinsic.1]
#[test]
fn intrinsic_quat_inverse_computes_inverse() {
    struct K;
    impl Kernel for K {
        type In = Quat<f32>;
        type Out = Quat<f32>;
        const NAME: &'static str = "qinv";
        fn call(&self, q: Quat<f32>) -> Quat<f32> {
            q.inverse()
        }
        fn build<'k>(&self, _: &'k Builder, q: Sym<'k, Quat<f32>>) -> Sym<'k, Quat<f32>> {
            q.inverse()
        }
    }
    let inputs = [
        Quat {
            x: 0.0f32,
            y: 0.0,
            z: 0.0,
            w: 1.0,
        }, // identity
        Quat {
            x: 1.0,
            y: 2.0,
            z: 3.0,
            w: 4.0,
        },
    ];
    let expected: Vec<Quat<f32>> = inputs.iter().map(|&q| K.call(q)).collect();
    assert_eq!(run(&inputs, &K), expected);
}

// [compute::ir::Op::Intrinsic.1]
#[test]
fn intrinsic_quat_lerp_computes_lerp() {
    struct K;
    impl Kernel for K {
        type In = Quat<f32>;
        type Out = Quat<f32>;
        const NAME: &'static str = "qlerp";
        fn call(&self, q: Quat<f32>) -> Quat<f32> {
            q.lerp(
                Quat {
                    x: 0.0f32,
                    y: 0.0,
                    z: 0.0,
                    w: 1.0,
                },
                0.5,
            )
        }
        fn build<'k>(&self, _: &'k Builder, q: Sym<'k, Quat<f32>>) -> Sym<'k, Quat<f32>> {
            q.lerp(
                Quat {
                    x: 0.0f32,
                    y: 0.0,
                    z: 0.0,
                    w: 1.0,
                },
                0.5f32,
            )
        }
    }
    let inputs = [
        Quat {
            x: 1.0f32,
            y: 0.0,
            z: 0.0,
            w: 0.0,
        },
        Quat {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 1.0,
        },
    ];
    let expected: Vec<Quat<f32>> = inputs.iter().map(|&q| K.call(q)).collect();
    assert_eq!(run(&inputs, &K), expected);
}

// [compute::ir::Op::Intrinsic.1]
#[test]
fn intrinsic_quat_slerp_computes_slerp() {
    struct K;
    impl Kernel for K {
        type In = Quat<f32>;
        type Out = Quat<f32>;
        const NAME: &'static str = "qslerp";
        fn call(&self, q: Quat<f32>) -> Quat<f32> {
            q.slerp(
                Quat {
                    x: 0.0f32,
                    y: 0.0,
                    z: 0.0,
                    w: 1.0,
                },
                0.5,
            )
        }
        fn build<'k>(&self, _: &'k Builder, q: Sym<'k, Quat<f32>>) -> Sym<'k, Quat<f32>> {
            q.slerp(
                Quat {
                    x: 0.0f32,
                    y: 0.0,
                    z: 0.0,
                    w: 1.0,
                },
                0.5f32,
            )
        }
    }
    let inputs = [
        Quat {
            x: 1.0f32,
            y: 0.0,
            z: 0.0,
            w: 0.0,
        },
        Quat {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 1.0,
        },
    ];
    let expected: Vec<Quat<f32>> = inputs.iter().map(|&q| K.call(q)).collect();
    assert_eq!(run(&inputs, &K), expected);
}

// [compute::ir::Op::Intrinsic.1]
#[test]
fn intrinsic_quat_is_nan_computes_is_nan() {
    struct K;
    impl Kernel for K {
        type In = Quat<f32>;
        type Out = bool;
        const NAME: &'static str = "qisnan";
        fn call(&self, q: Quat<f32>) -> bool {
            q.is_nan()
        }
        fn build<'k>(&self, _: &'k Builder, q: Sym<'k, Quat<f32>>) -> Sym<'k, bool> {
            q.is_nan()
        }
    }
    let inputs = [
        Quat {
            x: 1.0f32,
            y: 2.0,
            z: 3.0,
            w: 4.0,
        },
        Quat {
            x: f32::NAN,
            y: 0.0,
            z: 0.0,
            w: 1.0,
        },
    ];
    let expected: Vec<bool> = inputs.iter().map(|&q| K.call(q)).collect();
    assert_eq!(run(&inputs, &K), expected);
}

// [compute::ir::Op::Intrinsic.1]
#[test]
fn intrinsic_quat_is_finite_computes_is_finite() {
    struct K;
    impl Kernel for K {
        type In = Quat<f32>;
        type Out = bool;
        const NAME: &'static str = "qisfin";
        fn call(&self, q: Quat<f32>) -> bool {
            q.is_finite()
        }
        fn build<'k>(&self, _: &'k Builder, q: Sym<'k, Quat<f32>>) -> Sym<'k, bool> {
            q.is_finite()
        }
    }
    let inputs = [
        Quat {
            x: 1.0f32,
            y: 2.0,
            z: 3.0,
            w: 4.0,
        },
        Quat {
            x: f32::INFINITY,
            y: 0.0,
            z: 0.0,
            w: 1.0,
        },
    ];
    let expected: Vec<bool> = inputs.iter().map(|&q| K.call(q)).collect();
    assert_eq!(run(&inputs, &K), expected);
}

// [compute::ir::Op::Intrinsic.1]
#[test]
fn intrinsic_quat_to_vec4_computes_to_vec4() {
    struct K;
    impl Kernel for K {
        type In = Quat<f32>;
        type Out = Vec4<f32>;
        const NAME: &'static str = "qtov4";
        fn call(&self, q: Quat<f32>) -> Vec4<f32> {
            q.to_vec4()
        }
        fn build<'k>(&self, _: &'k Builder, q: Sym<'k, Quat<f32>>) -> Sym<'k, Vec4<f32>> {
            q.to_vec4()
        }
    }
    let input = Quat {
        x: 1.0f32,
        y: 2.0,
        z: 3.0,
        w: 4.0,
    };
    assert_eq!(
        run(&[input], &K),
        vec![Vec4 {
            x: 1.0f32,
            y: 2.0,
            z: 3.0,
            w: 4.0
        }]
    );
}

// [compute::ir::Op::Intrinsic.1]
#[test]
fn intrinsic_quat_to_mat3x3_computes_to_mat3x3() {
    struct K;
    impl Kernel for K {
        type In = Quat<f32>;
        type Out = Mat3x3<f32>;
        const NAME: &'static str = "qtom3";
        fn call(&self, q: Quat<f32>) -> Mat3x3<f32> {
            q.to_mat3x3()
        }
        fn build<'k>(&self, _: &'k Builder, q: Sym<'k, Quat<f32>>) -> Sym<'k, Mat3x3<f32>> {
            q.to_mat3x3()
        }
    }
    let inputs = [
        Quat {
            x: 0.0f32,
            y: 0.0,
            z: 0.0,
            w: 1.0,
        },
        Quat {
            x: 1.0,
            y: 2.0,
            z: 3.0,
            w: 4.0,
        },
    ];
    let expected: Vec<Mat3x3<f32>> = inputs.iter().map(|&q| K.call(q)).collect();
    assert_eq!(run(&inputs, &K), expected);
}

// [compute::ir::Op::Intrinsic.1]
#[test]
fn intrinsic_quat_to_mat4x4_computes_to_mat4x4() {
    struct K;
    impl Kernel for K {
        type In = Quat<f32>;
        type Out = Mat4x4<f32>;
        const NAME: &'static str = "qtom4";
        fn call(&self, q: Quat<f32>) -> Mat4x4<f32> {
            q.to_mat4x4()
        }
        fn build<'k>(&self, _: &'k Builder, q: Sym<'k, Quat<f32>>) -> Sym<'k, Mat4x4<f32>> {
            q.to_mat4x4()
        }
    }
    let input = Quat {
        x: 0.0f32,
        y: 0.0,
        z: 0.0,
        w: 1.0,
    };
    let expected: Vec<Mat4x4<f32>> = [input].iter().map(|&q| K.call(q)).collect();
    assert_eq!(run(&[input], &K), expected);
}

// [compute::ir::Op::Intrinsic.1]
#[test]
fn intrinsic_quat_from_vec4_computes_from_vec4() {
    struct K;
    impl Kernel for K {
        type In = Vec4<f32>;
        type Out = Quat<f32>;
        const NAME: &'static str = "qfromv4";
        fn call(&self, v: Vec4<f32>) -> Quat<f32> {
            Quat::from_vec4(v)
        }
        fn build<'k>(&self, _: &'k Builder, v: Sym<'k, Vec4<f32>>) -> Sym<'k, Quat<f32>> {
            Sym::<Quat<f32>>::from_vec4(v)
        }
    }
    let input = Vec4 {
        x: 1.0f32,
        y: 2.0,
        z: 3.0,
        w: 4.0,
    };
    assert_eq!(
        run(&[input], &K),
        vec![Quat {
            x: 1.0f32,
            y: 2.0,
            z: 3.0,
            w: 4.0
        }]
    );
}

// [compute::ir::Op::Intrinsic.1]
#[test]
fn intrinsic_quat_from_axis_angle_computes_correctly() {
    struct K(f32);
    impl Kernel for K {
        type In = Vec3<f32>;
        type Out = Quat<f32>;
        const NAME: &'static str = "qfromaa";
        fn call(&self, axis: Vec3<f32>) -> Quat<f32> {
            Quat::from_axis_angle(axis, self.0)
        }
        fn build<'k>(&self, _: &'k Builder, axis: Sym<'k, Vec3<f32>>) -> Sym<'k, Quat<f32>> {
            Sym::<Quat<f32>>::from_axis_angle(axis, self.0)
        }
    }
    let k = K(std::f32::consts::FRAC_PI_2);
    let inputs = [
        Vec3 {
            x: 0.0f32,
            y: 0.0,
            z: 1.0,
        },
        Vec3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
    ];
    let expected: Vec<Quat<f32>> = inputs.iter().map(|&v| k.call(v)).collect();
    assert_eq!(run(&inputs, &k), expected);
}

// =============================================================================
// Op::Intrinsic.2 — Quat::to_axis_angle() has two outputs
// =============================================================================

// [compute::ir::Op::Intrinsic.2]
#[test]
fn intrinsic2_quat_to_axis_angle_axis_output_correct() {
    struct K;
    impl Kernel for K {
        type In = Quat<f32>;
        type Out = Vec3<f32>;
        const NAME: &'static str = "qtaa_ax";
        fn call(&self, q: Quat<f32>) -> Vec3<f32> {
            q.to_axis_angle().0
        }
        fn build<'k>(&self, _: &'k Builder, q: Sym<'k, Quat<f32>>) -> Sym<'k, Vec3<f32>> {
            q.to_axis_angle().0
        }
    }
    let input = Quat::from_axis_angle(
        Vec3 {
            x: 0.0f32,
            y: 0.0,
            z: 1.0,
        },
        std::f32::consts::FRAC_PI_2,
    );
    let expected = input.to_axis_angle().0;
    assert_eq!(run(&[input], &K), vec![expected]);
}

// [compute::ir::Op::Intrinsic.2]
#[test]
fn intrinsic2_quat_to_axis_angle_angle_output_correct() {
    struct K;
    impl Kernel for K {
        type In = Quat<f32>;
        type Out = f32;
        const NAME: &'static str = "qtaa_ang";
        fn call(&self, q: Quat<f32>) -> f32 {
            q.to_axis_angle().1
        }
        fn build<'k>(&self, _: &'k Builder, q: Sym<'k, Quat<f32>>) -> Sym<'k, f32> {
            q.to_axis_angle().1
        }
    }
    let input = Quat::from_axis_angle(
        Vec3 {
            x: 0.0f32,
            y: 0.0,
            z: 1.0,
        },
        std::f32::consts::FRAC_PI_2,
    );
    let expected = input.to_axis_angle().1;
    assert_eq!(run(&[input], &K), vec![expected]);
}

// =============================================================================
// Op::Intrinsic.1 + Kernel.1 — Complex<f32> methods
// =============================================================================

// [compute::ir::Op::Intrinsic.1]
#[test]
fn intrinsic_complex_abs_computes_abs() {
    struct K;
    impl Kernel for K {
        type In = Complex<f32>;
        type Out = f32;
        const NAME: &'static str = "cabs";
        fn call(&self, c: Complex<f32>) -> f32 {
            c.abs()
        }
        fn build<'k>(&self, _: &'k Builder, c: Sym<'k, Complex<f32>>) -> Sym<'k, f32> {
            c.abs()
        }
    }
    let inputs = [
        Complex {
            re: 3.0f32,
            im: 4.0,
        }, // abs = 5
        Complex { re: 1.0, im: 0.0 }, // abs = 1
    ];
    let expected: Vec<f32> = inputs.iter().map(|&c| K.call(c)).collect();
    assert_eq!(run(&inputs, &K), expected);
}

// [compute::ir::Op::Intrinsic.1]
#[test]
fn intrinsic_complex_abs_squared_computes_abs_squared() {
    struct K;
    impl Kernel for K {
        type In = Complex<f32>;
        type Out = f32;
        const NAME: &'static str = "cabssq";
        fn call(&self, c: Complex<f32>) -> f32 {
            c.abs_squared()
        }
        fn build<'k>(&self, _: &'k Builder, c: Sym<'k, Complex<f32>>) -> Sym<'k, f32> {
            c.abs_squared()
        }
    }
    let inputs = [
        Complex {
            re: 3.0f32,
            im: 4.0,
        }, // abs_squared = 25
        Complex { re: 2.0, im: 0.0 }, // abs_squared = 4
    ];
    let expected: Vec<f32> = inputs.iter().map(|&c| K.call(c)).collect();
    assert_eq!(run(&inputs, &K), expected);
}

// [compute::ir::Op::Intrinsic.1]
#[test]
fn intrinsic_complex_arg_computes_arg() {
    struct K;
    impl Kernel for K {
        type In = Complex<f32>;
        type Out = f32;
        const NAME: &'static str = "carg";
        fn call(&self, c: Complex<f32>) -> f32 {
            c.arg()
        }
        fn build<'k>(&self, _: &'k Builder, c: Sym<'k, Complex<f32>>) -> Sym<'k, f32> {
            c.arg()
        }
    }
    let inputs = [
        Complex {
            re: 1.0f32,
            im: 0.0,
        }, // arg = 0
        Complex { re: 0.0, im: 1.0 }, // arg = PI/2
    ];
    let expected: Vec<f32> = inputs.iter().map(|&c| K.call(c)).collect();
    assert_eq!(run(&inputs, &K), expected);
}

// [compute::ir::Op::Intrinsic.1]
#[test]
fn intrinsic_complex_conj_computes_conj() {
    struct K;
    impl Kernel for K {
        type In = Complex<f32>;
        type Out = Complex<f32>;
        const NAME: &'static str = "cconj";
        fn call(&self, c: Complex<f32>) -> Complex<f32> {
            c.conj()
        }
        fn build<'k>(&self, _: &'k Builder, c: Sym<'k, Complex<f32>>) -> Sym<'k, Complex<f32>> {
            c.conj()
        }
    }
    // conj keeps re, negates im
    assert_eq!(
        run(
            &[Complex {
                re: 3.0f32,
                im: 4.0
            }],
            &K
        ),
        vec![Complex {
            re: 3.0f32,
            im: -4.0
        }]
    );
}

// [compute::ir::Op::Intrinsic.1]
#[test]
fn intrinsic_complex_recip_computes_recip() {
    struct K;
    impl Kernel for K {
        type In = Complex<f32>;
        type Out = Complex<f32>;
        const NAME: &'static str = "crecip";
        fn call(&self, c: Complex<f32>) -> Complex<f32> {
            c.recip()
        }
        fn build<'k>(&self, _: &'k Builder, c: Sym<'k, Complex<f32>>) -> Sym<'k, Complex<f32>> {
            c.recip()
        }
    }
    let inputs = [
        Complex {
            re: 1.0f32,
            im: 0.0,
        },
        Complex { re: 2.0, im: 0.0 },
    ];
    let expected: Vec<Complex<f32>> = inputs.iter().map(|&c| K.call(c)).collect();
    assert_eq!(run(&inputs, &K), expected);
}

// [compute::ir::Op::Intrinsic.1]
#[test]
fn intrinsic_complex_exp_computes_exp() {
    struct K;
    impl Kernel for K {
        type In = Complex<f32>;
        type Out = Complex<f32>;
        const NAME: &'static str = "cexp";
        fn call(&self, c: Complex<f32>) -> Complex<f32> {
            c.exp()
        }
        fn build<'k>(&self, _: &'k Builder, c: Sym<'k, Complex<f32>>) -> Sym<'k, Complex<f32>> {
            c.exp()
        }
    }
    let inputs = [
        Complex {
            re: 0.0f32,
            im: 0.0,
        }, // exp(0) = 1+0i
        Complex { re: 1.0, im: 0.0 },
    ];
    let expected: Vec<Complex<f32>> = inputs.iter().map(|&c| K.call(c)).collect();
    assert_eq!(run(&inputs, &K), expected);
}

// [compute::ir::Op::Intrinsic.1]
#[test]
fn intrinsic_complex_ln_computes_ln() {
    struct K;
    impl Kernel for K {
        type In = Complex<f32>;
        type Out = Complex<f32>;
        const NAME: &'static str = "cln";
        fn call(&self, c: Complex<f32>) -> Complex<f32> {
            c.ln()
        }
        fn build<'k>(&self, _: &'k Builder, c: Sym<'k, Complex<f32>>) -> Sym<'k, Complex<f32>> {
            c.ln()
        }
    }
    let inputs = [
        Complex {
            re: 1.0f32,
            im: 0.0,
        }, // ln(1+0i) = 0+0i
        Complex { re: 2.0, im: 0.0 },
    ];
    let expected: Vec<Complex<f32>> = inputs.iter().map(|&c| K.call(c)).collect();
    assert_eq!(run(&inputs, &K), expected);
}

// [compute::ir::Op::Intrinsic.1]
#[test]
fn intrinsic_complex_sqrt_computes_sqrt() {
    struct K;
    impl Kernel for K {
        type In = Complex<f32>;
        type Out = Complex<f32>;
        const NAME: &'static str = "csqrt";
        fn call(&self, c: Complex<f32>) -> Complex<f32> {
            c.sqrt()
        }
        fn build<'k>(&self, _: &'k Builder, c: Sym<'k, Complex<f32>>) -> Sym<'k, Complex<f32>> {
            c.sqrt()
        }
    }
    let inputs = [
        Complex {
            re: 1.0f32,
            im: 0.0,
        },
        Complex { re: 4.0, im: 0.0 },
    ];
    let expected: Vec<Complex<f32>> = inputs.iter().map(|&c| K.call(c)).collect();
    assert_eq!(run(&inputs, &K), expected);
}

// [compute::ir::Op::Intrinsic.1]
#[test]
fn intrinsic_complex_powf_computes_powf() {
    struct K(f32);
    impl Kernel for K {
        type In = Complex<f32>;
        type Out = Complex<f32>;
        const NAME: &'static str = "cpowf";
        fn call(&self, c: Complex<f32>) -> Complex<f32> {
            c.powf(self.0)
        }
        fn build<'k>(&self, _: &'k Builder, c: Sym<'k, Complex<f32>>) -> Sym<'k, Complex<f32>> {
            c.powf(self.0)
        }
    }
    let k = K(2.0);
    let inputs = [Complex {
        re: 2.0f32,
        im: 0.0,
    }];
    let expected: Vec<Complex<f32>> = inputs.iter().map(|&c| k.call(c)).collect();
    assert_eq!(run(&inputs, &k), expected);
}

// [compute::ir::Op::Intrinsic.1]
#[test]
fn intrinsic_complex_is_nan_computes_is_nan() {
    struct K;
    impl Kernel for K {
        type In = Complex<f32>;
        type Out = bool;
        const NAME: &'static str = "cisnan";
        fn call(&self, c: Complex<f32>) -> bool {
            c.is_nan()
        }
        fn build<'k>(&self, _: &'k Builder, c: Sym<'k, Complex<f32>>) -> Sym<'k, bool> {
            c.is_nan()
        }
    }
    let inputs = [
        Complex {
            re: 1.0f32,
            im: 2.0,
        },
        Complex {
            re: f32::NAN,
            im: 0.0,
        },
    ];
    let expected: Vec<bool> = inputs.iter().map(|&c| K.call(c)).collect();
    assert_eq!(run(&inputs, &K), expected);
}

// [compute::ir::Op::Intrinsic.1]
#[test]
fn intrinsic_complex_is_finite_computes_is_finite() {
    struct K;
    impl Kernel for K {
        type In = Complex<f32>;
        type Out = bool;
        const NAME: &'static str = "cisfin";
        fn call(&self, c: Complex<f32>) -> bool {
            c.is_finite()
        }
        fn build<'k>(&self, _: &'k Builder, c: Sym<'k, Complex<f32>>) -> Sym<'k, bool> {
            c.is_finite()
        }
    }
    let inputs = [
        Complex {
            re: 1.0f32,
            im: 2.0,
        },
        Complex {
            re: f32::INFINITY,
            im: 0.0,
        },
    ];
    let expected: Vec<bool> = inputs.iter().map(|&c| K.call(c)).collect();
    assert_eq!(run(&inputs, &K), expected);
}

// [compute::ir::Op::Intrinsic.1]
#[test]
fn intrinsic_complex_from_polar_computes_from_polar() {
    struct K(f32);
    impl Kernel for K {
        type In = f32;
        type Out = Complex<f32>;
        const NAME: &'static str = "cfpolar";
        fn call(&self, abs: f32) -> Complex<f32> {
            Complex::from_polar(abs, self.0)
        }
        fn build<'k>(&self, _: &'k Builder, abs: Sym<'k, f32>) -> Sym<'k, Complex<f32>> {
            Sym::<Complex<f32>>::from_polar(abs, self.0)
        }
    }
    let k = K(0.0f32);
    let inputs = [1.0f32, 2.0, 3.0];
    let expected: Vec<Complex<f32>> = inputs.iter().map(|&r| k.call(r)).collect();
    assert_eq!(run(&inputs, &k), expected);
}

// =============================================================================
// Op::Intrinsic.2 — Complex::to_polar() has two outputs
// =============================================================================

// [compute::ir::Op::Intrinsic.2]
#[test]
fn intrinsic2_complex_to_polar_abs_output_correct() {
    struct K;
    impl Kernel for K {
        type In = Complex<f32>;
        type Out = f32;
        const NAME: &'static str = "ctp_abs";
        fn call(&self, c: Complex<f32>) -> f32 {
            c.to_polar().0
        }
        fn build<'k>(&self, _: &'k Builder, c: Sym<'k, Complex<f32>>) -> Sym<'k, f32> {
            c.to_polar().0
        }
    }
    let inputs = [
        Complex {
            re: 3.0f32,
            im: 4.0,
        },
        Complex { re: 1.0, im: 0.0 },
    ];
    let expected: Vec<f32> = inputs.iter().map(|&c| K.call(c)).collect();
    assert_eq!(run(&inputs, &K), expected);
}

// [compute::ir::Op::Intrinsic.2]
#[test]
fn intrinsic2_complex_to_polar_arg_output_correct() {
    struct K;
    impl Kernel for K {
        type In = Complex<f32>;
        type Out = f32;
        const NAME: &'static str = "ctp_arg";
        fn call(&self, c: Complex<f32>) -> f32 {
            c.to_polar().1
        }
        fn build<'k>(&self, _: &'k Builder, c: Sym<'k, Complex<f32>>) -> Sym<'k, f32> {
            c.to_polar().1
        }
    }
    let inputs = [
        Complex {
            re: 1.0f32,
            im: 0.0,
        },
        Complex { re: 0.0, im: 1.0 },
    ];
    let expected: Vec<f32> = inputs.iter().map(|&c| K.call(c)).collect();
    assert_eq!(run(&inputs, &K), expected);
}

// =============================================================================
// Reference.6 — Binary/Unary operators for Quat<f32>
// =============================================================================

// [compute::cpu::Reference.6]
#[test]
fn ref6_quat_add_uses_num_add() {
    struct K(Quat<f32>);
    impl Kernel for K {
        type In = Quat<f32>;
        type Out = Quat<f32>;
        const NAME: &'static str = "qadd";
        fn call(&self, q: Quat<f32>) -> Quat<f32> {
            q + self.0
        }
        fn build<'k>(&self, _: &'k Builder, q: Sym<'k, Quat<f32>>) -> Sym<'k, Quat<f32>> {
            q + self.0
        }
    }
    let k = K(Quat {
        x: 1.0f32,
        y: 2.0,
        z: 3.0,
        w: 4.0,
    });
    let inputs = [
        Quat {
            x: 0.0f32,
            y: 0.0,
            z: 0.0,
            w: 1.0,
        },
        Quat {
            x: -1.0,
            y: -2.0,
            z: -3.0,
            w: -4.0,
        },
    ];
    let expected: Vec<Quat<f32>> = inputs.iter().map(|&q| k.call(q)).collect();
    assert_eq!(run(&inputs, &k), expected);
}

// [compute::cpu::Reference.6]
#[test]
fn ref6_quat_sub_uses_num_sub() {
    struct K(Quat<f32>);
    impl Kernel for K {
        type In = Quat<f32>;
        type Out = Quat<f32>;
        const NAME: &'static str = "qsub";
        fn call(&self, q: Quat<f32>) -> Quat<f32> {
            q - self.0
        }
        fn build<'k>(&self, _: &'k Builder, q: Sym<'k, Quat<f32>>) -> Sym<'k, Quat<f32>> {
            q - self.0
        }
    }
    let k = K(Quat {
        x: 1.0f32,
        y: 0.0,
        z: 0.0,
        w: 0.0,
    });
    let inputs = [Quat {
        x: 2.0f32,
        y: 3.0,
        z: 4.0,
        w: 5.0,
    }];
    let expected: Vec<Quat<f32>> = inputs.iter().map(|&q| k.call(q)).collect();
    assert_eq!(run(&inputs, &k), expected);
}

// [compute::cpu::Reference.6]
#[test]
fn ref6_quat_mul_quat_uses_num_mul() {
    // Quat * Quat uses the non-commutative quaternion product from num
    struct K(Quat<f32>);
    impl Kernel for K {
        type In = Quat<f32>;
        type Out = Quat<f32>;
        const NAME: &'static str = "qmulq";
        fn call(&self, q: Quat<f32>) -> Quat<f32> {
            q * self.0
        }
        fn build<'k>(&self, _: &'k Builder, q: Sym<'k, Quat<f32>>) -> Sym<'k, Quat<f32>> {
            q * self.0
        }
    }
    let k = K(Quat {
        x: 0.0f32,
        y: 0.0,
        z: 1.0,
        w: 0.0,
    });
    let inputs = [
        Quat {
            x: 1.0f32,
            y: 0.0,
            z: 0.0,
            w: 0.0,
        },
        Quat {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 1.0,
        },
    ];
    let expected: Vec<Quat<f32>> = inputs.iter().map(|&q| k.call(q)).collect();
    assert_eq!(run(&inputs, &k), expected);
}

// [compute::cpu::Reference.6]
#[test]
fn ref6_quat_mul_scalar_uses_num_mul() {
    struct K(f32);
    impl Kernel for K {
        type In = Quat<f32>;
        type Out = Quat<f32>;
        const NAME: &'static str = "qmuls";
        fn call(&self, q: Quat<f32>) -> Quat<f32> {
            q * self.0
        }
        fn build<'k>(&self, _: &'k Builder, q: Sym<'k, Quat<f32>>) -> Sym<'k, Quat<f32>> {
            q * self.0
        }
    }
    let k = K(2.0f32);
    let inputs = [Quat {
        x: 1.0f32,
        y: 2.0,
        z: 3.0,
        w: 4.0,
    }];
    let expected: Vec<Quat<f32>> = inputs.iter().map(|&q| k.call(q)).collect();
    assert_eq!(run(&inputs, &k), expected);
}

// [compute::cpu::Reference.6]
#[test]
fn ref6_quat_div_scalar_uses_num_div() {
    struct K(f32);
    impl Kernel for K {
        type In = Quat<f32>;
        type Out = Quat<f32>;
        const NAME: &'static str = "qdivs";
        fn call(&self, q: Quat<f32>) -> Quat<f32> {
            q / self.0
        }
        fn build<'k>(&self, _: &'k Builder, q: Sym<'k, Quat<f32>>) -> Sym<'k, Quat<f32>> {
            q / self.0
        }
    }
    let k = K(2.0f32);
    let inputs = [Quat {
        x: 2.0f32,
        y: 4.0,
        z: 6.0,
        w: 8.0,
    }];
    let expected: Vec<Quat<f32>> = inputs.iter().map(|&q| k.call(q)).collect();
    assert_eq!(run(&inputs, &k), expected);
}

// [compute::cpu::Reference.6]
#[test]
fn ref6_quat_neg_uses_num_neg() {
    struct K;
    impl Kernel for K {
        type In = Quat<f32>;
        type Out = Quat<f32>;
        const NAME: &'static str = "qneg";
        fn call(&self, q: Quat<f32>) -> Quat<f32> {
            -q
        }
        fn build<'k>(&self, _: &'k Builder, q: Sym<'k, Quat<f32>>) -> Sym<'k, Quat<f32>> {
            -q
        }
    }
    assert_eq!(
        run(
            &[Quat {
                x: 1.0f32,
                y: -2.0,
                z: 3.0,
                w: -4.0
            }],
            &K
        ),
        vec![Quat {
            x: -1.0f32,
            y: 2.0,
            z: -3.0,
            w: 4.0
        }]
    );
}

// [compute::cpu::Reference.6]
#[test]
fn ref6_quat_mul_vec3_uses_num_mul() {
    struct K(Quat<f32>);
    impl Kernel for K {
        type In = Vec3<f32>;
        type Out = Vec3<f32>;
        const NAME: &'static str = "qmulv3";
        fn call(&self, v: Vec3<f32>) -> Vec3<f32> {
            self.0 * v
        }
        fn build<'k>(&self, b: &'k Builder, v: Sym<'k, Vec3<f32>>) -> Sym<'k, Vec3<f32>> {
            b.constant(self.0) * v
        }
    }
    // Identity quaternion leaves the vector unchanged
    let k = K(Quat {
        x: 0.0f32,
        y: 0.0,
        z: 0.0,
        w: 1.0,
    });
    let inputs = [
        Vec3 {
            x: 1.0f32,
            y: 0.0,
            z: 0.0,
        },
        Vec3 {
            x: 0.0,
            y: 2.0,
            z: 0.0,
        },
    ];
    let expected: Vec<Vec3<f32>> = inputs.iter().map(|&v| k.call(v)).collect();
    assert_eq!(run(&inputs, &k), expected);
}

// =============================================================================
// Reference.6 — Binary/Unary operators for Complex<f32>
// =============================================================================

// [compute::cpu::Reference.6]
#[test]
fn ref6_complex_add_uses_num_add() {
    struct K(Complex<f32>);
    impl Kernel for K {
        type In = Complex<f32>;
        type Out = Complex<f32>;
        const NAME: &'static str = "cadd";
        fn call(&self, c: Complex<f32>) -> Complex<f32> {
            c + self.0
        }
        fn build<'k>(&self, _: &'k Builder, c: Sym<'k, Complex<f32>>) -> Sym<'k, Complex<f32>> {
            c + self.0
        }
    }
    let k = K(Complex {
        re: 1.0f32,
        im: 2.0,
    });
    let inputs = [Complex {
        re: 3.0f32,
        im: 4.0,
    }];
    let expected: Vec<Complex<f32>> = inputs.iter().map(|&c| k.call(c)).collect();
    assert_eq!(run(&inputs, &k), expected);
}

// [compute::cpu::Reference.6]
#[test]
fn ref6_complex_sub_uses_num_sub() {
    struct K(Complex<f32>);
    impl Kernel for K {
        type In = Complex<f32>;
        type Out = Complex<f32>;
        const NAME: &'static str = "csub";
        fn call(&self, c: Complex<f32>) -> Complex<f32> {
            c - self.0
        }
        fn build<'k>(&self, _: &'k Builder, c: Sym<'k, Complex<f32>>) -> Sym<'k, Complex<f32>> {
            c - self.0
        }
    }
    let k = K(Complex {
        re: 1.0f32,
        im: 1.0,
    });
    let inputs = [Complex {
        re: 3.0f32,
        im: 4.0,
    }];
    let expected: Vec<Complex<f32>> = inputs.iter().map(|&c| k.call(c)).collect();
    assert_eq!(run(&inputs, &k), expected);
}

// [compute::cpu::Reference.6]
#[test]
fn ref6_complex_mul_complex_uses_num_mul() {
    // (a+bi)(c+di) = (ac-bd) + (ad+bc)i
    struct K(Complex<f32>);
    impl Kernel for K {
        type In = Complex<f32>;
        type Out = Complex<f32>;
        const NAME: &'static str = "cmulc";
        fn call(&self, c: Complex<f32>) -> Complex<f32> {
            c * self.0
        }
        fn build<'k>(&self, _: &'k Builder, c: Sym<'k, Complex<f32>>) -> Sym<'k, Complex<f32>> {
            c * self.0
        }
    }
    let k = K(Complex {
        re: 3.0f32,
        im: 4.0,
    });
    let inputs = [Complex {
        re: 1.0f32,
        im: 2.0,
    }];
    let expected: Vec<Complex<f32>> = inputs.iter().map(|&c| k.call(c)).collect();
    assert_eq!(run(&inputs, &k), expected);
}

// [compute::cpu::Reference.6]
#[test]
fn ref6_complex_div_complex_uses_num_div() {
    struct K(Complex<f32>);
    impl Kernel for K {
        type In = Complex<f32>;
        type Out = Complex<f32>;
        const NAME: &'static str = "cdivc";
        fn call(&self, c: Complex<f32>) -> Complex<f32> {
            c / self.0
        }
        fn build<'k>(&self, _: &'k Builder, c: Sym<'k, Complex<f32>>) -> Sym<'k, Complex<f32>> {
            c / self.0
        }
    }
    let k = K(Complex {
        re: 1.0f32,
        im: 0.0,
    });
    let inputs = [Complex {
        re: 3.0f32,
        im: 4.0,
    }];
    let expected: Vec<Complex<f32>> = inputs.iter().map(|&c| k.call(c)).collect();
    assert_eq!(run(&inputs, &k), expected);
}

// [compute::cpu::Reference.6]
#[test]
fn ref6_complex_mul_scalar_uses_num_mul() {
    struct K(f32);
    impl Kernel for K {
        type In = Complex<f32>;
        type Out = Complex<f32>;
        const NAME: &'static str = "cmuls";
        fn call(&self, c: Complex<f32>) -> Complex<f32> {
            c * self.0
        }
        fn build<'k>(&self, _: &'k Builder, c: Sym<'k, Complex<f32>>) -> Sym<'k, Complex<f32>> {
            c * self.0
        }
    }
    let k = K(2.0f32);
    let inputs = [Complex {
        re: 1.0f32,
        im: 2.0,
    }];
    let expected: Vec<Complex<f32>> = inputs.iter().map(|&c| k.call(c)).collect();
    assert_eq!(run(&inputs, &k), expected);
}

// [compute::cpu::Reference.6]
#[test]
fn ref6_complex_div_scalar_uses_num_div() {
    struct K(f32);
    impl Kernel for K {
        type In = Complex<f32>;
        type Out = Complex<f32>;
        const NAME: &'static str = "cdivs";
        fn call(&self, c: Complex<f32>) -> Complex<f32> {
            c / self.0
        }
        fn build<'k>(&self, _: &'k Builder, c: Sym<'k, Complex<f32>>) -> Sym<'k, Complex<f32>> {
            c / self.0
        }
    }
    let k = K(2.0f32);
    let inputs = [Complex {
        re: 2.0f32,
        im: 4.0,
    }];
    let expected: Vec<Complex<f32>> = inputs.iter().map(|&c| k.call(c)).collect();
    assert_eq!(run(&inputs, &k), expected);
}

// [compute::cpu::Reference.6]
#[test]
fn ref6_complex_neg_uses_num_neg() {
    struct K;
    impl Kernel for K {
        type In = Complex<f32>;
        type Out = Complex<f32>;
        const NAME: &'static str = "cneg";
        fn call(&self, c: Complex<f32>) -> Complex<f32> {
            -c
        }
        fn build<'k>(&self, _: &'k Builder, c: Sym<'k, Complex<f32>>) -> Sym<'k, Complex<f32>> {
            -c
        }
    }
    assert_eq!(
        run(
            &[Complex {
                re: 1.0f32,
                im: -2.0
            }],
            &K
        ),
        vec![Complex {
            re: -1.0f32,
            im: 2.0
        }]
    );
}

// =============================================================================
// Kernel.1 — compound expressions for Quat and Complex
// =============================================================================

// [compute::kernel::Kernel.1]
#[test]
fn kernel1_quat_mul_then_normalize_same_as_host() {
    struct K(Quat<f32>);
    impl Kernel for K {
        type In = Quat<f32>;
        type Out = Quat<f32>;
        const NAME: &'static str = "k1qmulnorm";
        fn call(&self, q: Quat<f32>) -> Quat<f32> {
            (q * self.0).normalize()
        }
        fn build<'k>(&self, _: &'k Builder, q: Sym<'k, Quat<f32>>) -> Sym<'k, Quat<f32>> {
            (q * self.0).normalize()
        }
    }
    let k = K(Quat::from_axis_angle(
        Vec3 {
            x: 0.0f32,
            y: 1.0,
            z: 0.0,
        },
        1.0,
    ));
    let inputs = [
        Quat {
            x: 0.0f32,
            y: 0.0,
            z: 0.0,
            w: 1.0,
        },
        Quat {
            x: 1.0,
            y: 0.0,
            z: 0.0,
            w: 0.0,
        },
    ];
    let expected: Vec<Quat<f32>> = inputs.iter().map(|&q| k.call(q)).collect();
    assert_eq!(run(&inputs, &k), expected);
}

// [compute::kernel::Kernel.1]
#[test]
fn kernel1_quat_conj_then_field_same_as_host() {
    struct K;
    impl Kernel for K {
        type In = Quat<f32>;
        type Out = f32;
        const NAME: &'static str = "k1qconjx";
        fn call(&self, q: Quat<f32>) -> f32 {
            q.conj().x
        }
        fn build<'k>(&self, _: &'k Builder, q: Sym<'k, Quat<f32>>) -> Sym<'k, f32> {
            q.conj().x()
        }
    }
    let inputs = [Quat {
        x: 1.0f32,
        y: 2.0,
        z: 3.0,
        w: 4.0,
    }];
    let expected: Vec<f32> = inputs.iter().map(|&q| K.call(q)).collect();
    assert_eq!(run(&inputs, &K), expected);
}

// [compute::kernel::Kernel.1]
#[test]
fn kernel1_complex_mul_then_abs_same_as_host() {
    struct K(Complex<f32>);
    impl Kernel for K {
        type In = Complex<f32>;
        type Out = f32;
        const NAME: &'static str = "k1cmulab";
        fn call(&self, c: Complex<f32>) -> f32 {
            (c * self.0).abs()
        }
        fn build<'k>(&self, _: &'k Builder, c: Sym<'k, Complex<f32>>) -> Sym<'k, f32> {
            (c * self.0).abs()
        }
    }
    let k = K(Complex {
        re: 1.0f32,
        im: 1.0,
    });
    let inputs = [
        Complex {
            re: 3.0f32,
            im: 4.0,
        },
        Complex { re: 1.0, im: 0.0 },
    ];
    let expected: Vec<f32> = inputs.iter().map(|&c| k.call(c)).collect();
    assert_eq!(run(&inputs, &k), expected);
}

// [compute::kernel::Kernel.1]
#[test]
fn kernel1_complex_add_then_arg_same_as_host() {
    struct K(Complex<f32>);
    impl Kernel for K {
        type In = Complex<f32>;
        type Out = f32;
        const NAME: &'static str = "k1caddarg";
        fn call(&self, c: Complex<f32>) -> f32 {
            (c + self.0).arg()
        }
        fn build<'k>(&self, _: &'k Builder, c: Sym<'k, Complex<f32>>) -> Sym<'k, f32> {
            (c + self.0).arg()
        }
    }
    let k = K(Complex {
        re: 1.0f32,
        im: 0.0,
    });
    let inputs = [
        Complex {
            re: 0.0f32,
            im: 1.0,
        },
        Complex { re: -1.0, im: 0.0 },
    ];
    let expected: Vec<f32> = inputs.iter().map(|&c| k.call(c)).collect();
    assert_eq!(run(&inputs, &k), expected);
}
