use compute::{
    Graph, Shape,
    cpu::Reference,
    kernel::{Builder, Kernel, Sym},
};
use num::{Vec2, Vec3, Vec4, Vector};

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

// ─── Op::Field.1 ─────────────────────────────────────────────────────────────
// The reference executor evaluates Op::Field as the field/component at the
// given index of the input element.

// [compute::ir::Op::Field.1]
#[test]
fn field_vec2_x_is_index_0() {
    struct K;
    impl Kernel for K {
        type In = Vec2<f32>;
        type Out = f32;
        const NAME: &'static str = "f2x";
        fn call(&self, v: Vec2<f32>) -> f32 {
            v.x
        }
        fn build<'k>(&self, _: &'k Builder, v: Sym<'k, Vec2<f32>>) -> Sym<'k, f32> {
            v.x()
        }
    }
    assert_eq!(
        run(&[Vec2 { x: 1.0f32, y: 2.0 }, Vec2 { x: -5.0, y: 99.0 }], &K),
        vec![1.0f32, -5.0]
    );
}

// [compute::ir::Op::Field.1]
#[test]
fn field_vec2_y_is_index_1() {
    struct K;
    impl Kernel for K {
        type In = Vec2<f32>;
        type Out = f32;
        const NAME: &'static str = "f2y";
        fn call(&self, v: Vec2<f32>) -> f32 {
            v.y
        }
        fn build<'k>(&self, _: &'k Builder, v: Sym<'k, Vec2<f32>>) -> Sym<'k, f32> {
            v.y()
        }
    }
    assert_eq!(
        run(&[Vec2 { x: 1.0f32, y: 2.0 }, Vec2 { x: -5.0, y: 99.0 }], &K),
        vec![2.0f32, 99.0]
    );
}

// [compute::ir::Op::Field.1]
#[test]
fn field_vec3_x_is_index_0() {
    struct K;
    impl Kernel for K {
        type In = Vec3<i32>;
        type Out = i32;
        const NAME: &'static str = "f3x";
        fn call(&self, v: Vec3<i32>) -> i32 {
            v.x
        }
        fn build<'k>(&self, _: &'k Builder, v: Sym<'k, Vec3<i32>>) -> Sym<'k, i32> {
            v.x()
        }
    }
    assert_eq!(
        run(
            &[Vec3 {
                x: 10i32,
                y: 20,
                z: 30
            }],
            &K
        ),
        vec![10]
    );
}

// [compute::ir::Op::Field.1]
#[test]
fn field_vec3_y_is_index_1() {
    struct K;
    impl Kernel for K {
        type In = Vec3<i32>;
        type Out = i32;
        const NAME: &'static str = "f3y";
        fn call(&self, v: Vec3<i32>) -> i32 {
            v.y
        }
        fn build<'k>(&self, _: &'k Builder, v: Sym<'k, Vec3<i32>>) -> Sym<'k, i32> {
            v.y()
        }
    }
    assert_eq!(
        run(
            &[Vec3 {
                x: 10i32,
                y: 20,
                z: 30
            }],
            &K
        ),
        vec![20]
    );
}

// [compute::ir::Op::Field.1]
#[test]
fn field_vec3_z_is_index_2() {
    struct K;
    impl Kernel for K {
        type In = Vec3<i32>;
        type Out = i32;
        const NAME: &'static str = "f3z";
        fn call(&self, v: Vec3<i32>) -> i32 {
            v.z
        }
        fn build<'k>(&self, _: &'k Builder, v: Sym<'k, Vec3<i32>>) -> Sym<'k, i32> {
            v.z()
        }
    }
    assert_eq!(
        run(
            &[Vec3 {
                x: 10i32,
                y: 20,
                z: 30
            }],
            &K
        ),
        vec![30]
    );
}

// [compute::ir::Op::Field.1]
#[test]
fn field_vec4_each_component_correct() {
    struct Kx;
    impl Kernel for Kx {
        type In = Vec4<f32>;
        type Out = f32;
        const NAME: &'static str = "f4x";
        fn call(&self, v: Vec4<f32>) -> f32 {
            v.x
        }
        fn build<'k>(&self, _: &'k Builder, v: Sym<'k, Vec4<f32>>) -> Sym<'k, f32> {
            v.x()
        }
    }
    struct Ky;
    impl Kernel for Ky {
        type In = Vec4<f32>;
        type Out = f32;
        const NAME: &'static str = "f4y";
        fn call(&self, v: Vec4<f32>) -> f32 {
            v.y
        }
        fn build<'k>(&self, _: &'k Builder, v: Sym<'k, Vec4<f32>>) -> Sym<'k, f32> {
            v.y()
        }
    }
    struct Kz;
    impl Kernel for Kz {
        type In = Vec4<f32>;
        type Out = f32;
        const NAME: &'static str = "f4z";
        fn call(&self, v: Vec4<f32>) -> f32 {
            v.z
        }
        fn build<'k>(&self, _: &'k Builder, v: Sym<'k, Vec4<f32>>) -> Sym<'k, f32> {
            v.z()
        }
    }
    struct Kw;
    impl Kernel for Kw {
        type In = Vec4<f32>;
        type Out = f32;
        const NAME: &'static str = "f4w";
        fn call(&self, v: Vec4<f32>) -> f32 {
            v.w
        }
        fn build<'k>(&self, _: &'k Builder, v: Sym<'k, Vec4<f32>>) -> Sym<'k, f32> {
            v.w()
        }
    }
    let inputs = [Vec4 {
        x: 1.0f32,
        y: 2.0,
        z: 3.0,
        w: 4.0,
    }];
    assert_eq!(run(&inputs, &Kx), vec![1.0f32]);
    assert_eq!(run(&inputs, &Ky), vec![2.0f32]);
    assert_eq!(run(&inputs, &Kz), vec![3.0f32]);
    assert_eq!(run(&inputs, &Kw), vec![4.0f32]);
}

// [compute::ir::Op::Field.1]
#[test]
fn field_indices_are_distinct_across_components() {
    // x and y of Vec2 must map to different indices
    struct Kx;
    impl Kernel for Kx {
        type In = Vec2<f32>;
        type Out = f32;
        const NAME: &'static str = "f2x_v2";
        fn call(&self, v: Vec2<f32>) -> f32 {
            v.x
        }
        fn build<'k>(&self, _: &'k Builder, v: Sym<'k, Vec2<f32>>) -> Sym<'k, f32> {
            v.x()
        }
    }
    struct Ky;
    impl Kernel for Ky {
        type In = Vec2<f32>;
        type Out = f32;
        const NAME: &'static str = "f2y_v2";
        fn call(&self, v: Vec2<f32>) -> f32 {
            v.y
        }
        fn build<'k>(&self, _: &'k Builder, v: Sym<'k, Vec2<f32>>) -> Sym<'k, f32> {
            v.y()
        }
    }
    let inputs = [Vec2 { x: 7.0f32, y: 13.0 }];
    let rx = run(&inputs, &Kx);
    let ry = run(&inputs, &Ky);
    assert_eq!(rx, vec![7.0f32]);
    assert_eq!(ry, vec![13.0f32]);
    assert_ne!(rx[0], ry[0]);
}

// ─── Op::Construct.1 ─────────────────────────────────────────────────────────
// The reference executor assembles the output element from the input values
// in the order they are given to Op::Construct.

// [compute::ir::Op::Construct.1]
#[test]
fn construct_vec2_assembles_in_given_order() {
    // Pass components in reversed order; x of output becomes field-0 argument.
    struct K;
    impl Kernel for K {
        type In = Vec2<f32>;
        type Out = Vec2<f32>;
        const NAME: &'static str = "c2swap";
        fn call(&self, v: Vec2<f32>) -> Vec2<f32> {
            Vec2 { x: v.y, y: v.x }
        }
        fn build<'k>(&self, b: &'k Builder, v: Sym<'k, Vec2<f32>>) -> Sym<'k, Vec2<f32>> {
            let x = v.x();
            let y = v.y();
            b.construct::<Vec2<f32>>(&[y.value(), x.value()])
        }
    }
    assert_eq!(
        run(&[Vec2 { x: 1.0f32, y: 2.0 }, Vec2 { x: 3.0, y: 4.0 }], &K),
        vec![Vec2 { x: 2.0f32, y: 1.0 }, Vec2 { x: 4.0, y: 3.0 }]
    );
}

// [compute::ir::Op::Construct.1]
#[test]
fn construct_vec3_assembles_in_given_order() {
    // Construct [z, y, x]: first field arg becomes x of the output.
    struct K;
    impl Kernel for K {
        type In = Vec3<f32>;
        type Out = Vec3<f32>;
        const NAME: &'static str = "c3rev";
        fn call(&self, v: Vec3<f32>) -> Vec3<f32> {
            Vec3 {
                x: v.z,
                y: v.y,
                z: v.x,
            }
        }
        fn build<'k>(&self, b: &'k Builder, v: Sym<'k, Vec3<f32>>) -> Sym<'k, Vec3<f32>> {
            let x = v.x();
            let y = v.y();
            let z = v.z();
            b.construct::<Vec3<f32>>(&[z.value(), y.value(), x.value()])
        }
    }
    assert_eq!(
        run(
            &[Vec3 {
                x: 1.0f32,
                y: 2.0,
                z: 3.0
            }],
            &K
        ),
        vec![Vec3 {
            x: 3.0f32,
            y: 2.0,
            z: 1.0
        }]
    );
}

// [compute::ir::Op::Construct.1]
#[test]
fn construct_vec4_assembles_in_given_order() {
    // Construct [w, z, y, x]: fully reversed components.
    struct K;
    impl Kernel for K {
        type In = Vec4<f32>;
        type Out = Vec4<f32>;
        const NAME: &'static str = "c4rev";
        fn call(&self, v: Vec4<f32>) -> Vec4<f32> {
            Vec4 {
                x: v.w,
                y: v.z,
                z: v.y,
                w: v.x,
            }
        }
        fn build<'k>(&self, b: &'k Builder, v: Sym<'k, Vec4<f32>>) -> Sym<'k, Vec4<f32>> {
            let x = v.x();
            let y = v.y();
            let z = v.z();
            let w = v.w();
            b.construct::<Vec4<f32>>(&[w.value(), z.value(), y.value(), x.value()])
        }
    }
    assert_eq!(
        run(
            &[Vec4 {
                x: 1.0f32,
                y: 2.0,
                z: 3.0,
                w: 4.0
            }],
            &K
        ),
        vec![Vec4 {
            x: 4.0f32,
            y: 3.0,
            z: 2.0,
            w: 1.0
        }]
    );
}

// [compute::ir::Op::Construct.1]
#[test]
fn construct_vec3_identity_roundtrip() {
    // Deconstruct then reconstruct in the same order gives back the original.
    struct K;
    impl Kernel for K {
        type In = Vec3<i32>;
        type Out = Vec3<i32>;
        const NAME: &'static str = "c3id";
        fn call(&self, v: Vec3<i32>) -> Vec3<i32> {
            v
        }
        fn build<'k>(&self, b: &'k Builder, v: Sym<'k, Vec3<i32>>) -> Sym<'k, Vec3<i32>> {
            let x = v.x();
            let y = v.y();
            let z = v.z();
            b.construct::<Vec3<i32>>(&[x.value(), y.value(), z.value()])
        }
    }
    let inputs = [
        Vec3 {
            x: 1i32,
            y: 2,
            z: 3,
        },
        Vec3 { x: -7, y: 0, z: 42 },
    ];
    assert_eq!(run(&inputs, &K), inputs.to_vec());
}

// ─── Op::Intrinsic.4 ─────────────────────────────────────────────────────────
// When try_normalize's bool output is true (nonzero input), the value output
// equals the normalized vector — what the method returns inside Some.

// [compute::ir::Op::Intrinsic.4]
#[test]
fn intrinsic4_try_normalize_vec2_value_is_some_content() {
    // unchecked() extracts the value output directly; when bool=true it is normalize(v).
    struct K;
    impl Kernel for K {
        type In = Vec2<f32>;
        type Out = Vec2<f32>;
        const NAME: &'static str = "tn2unc";
        fn call(&self, v: Vec2<f32>) -> Vec2<f32> {
            // nonzero input always returns Some
            v.try_normalize().expect("expected Some for nonzero vector")
        }
        fn build<'k>(&self, _: &'k Builder, v: Sym<'k, Vec2<f32>>) -> Sym<'k, Vec2<f32>> {
            v.try_normalize().unchecked()
        }
    }
    let input = Vec2 { x: 3.0f32, y: 4.0 };
    let expected = input.try_normalize().unwrap();
    let result = run(&[input], &K);
    assert_eq!(result[0], expected);
}

// [compute::ir::Op::Intrinsic.4]
#[test]
fn intrinsic4_try_normalize_vec3_value_is_some_content() {
    struct K;
    impl Kernel for K {
        type In = Vec3<f32>;
        type Out = Vec3<f32>;
        const NAME: &'static str = "tn3unc";
        fn call(&self, v: Vec3<f32>) -> Vec3<f32> {
            v.try_normalize().expect("expected Some for nonzero vector")
        }
        fn build<'k>(&self, _: &'k Builder, v: Sym<'k, Vec3<f32>>) -> Sym<'k, Vec3<f32>> {
            v.try_normalize().unchecked()
        }
    }
    let input = Vec3 {
        x: 1.0f32,
        y: 2.0,
        z: 2.0,
    };
    let expected = input.try_normalize().unwrap();
    let result = run(&[input], &K);
    assert_eq!(result[0], expected);
}

// [compute::ir::Op::Intrinsic.4]
#[test]
fn intrinsic4_try_normalize_vec4_value_is_some_content() {
    struct K;
    impl Kernel for K {
        type In = Vec4<f32>;
        type Out = Vec4<f32>;
        const NAME: &'static str = "tn4unc";
        fn call(&self, v: Vec4<f32>) -> Vec4<f32> {
            v.try_normalize().expect("expected Some for nonzero vector")
        }
        fn build<'k>(&self, _: &'k Builder, v: Sym<'k, Vec4<f32>>) -> Sym<'k, Vec4<f32>> {
            v.try_normalize().unchecked()
        }
    }
    let input = Vec4 {
        x: 0.0f32,
        y: 0.0,
        z: 1.0,
        w: 0.0,
    };
    let expected = input.try_normalize().unwrap();
    let result = run(&[input], &K);
    assert_eq!(result[0], expected);
}

// [compute::ir::Op::Intrinsic.4]
#[test]
fn intrinsic4_try_normalize_bool_true_gives_normalized_not_fallback() {
    // When bool=true the unwrap_or gives the normalized value, not the sentinel.
    struct K;
    impl Kernel for K {
        type In = Vec3<f32>;
        type Out = Vec3<f32>;
        const NAME: &'static str = "tn3unwrap";
        fn call(&self, v: Vec3<f32>) -> Vec3<f32> {
            v.try_normalize().unwrap_or(Vec3 {
                x: 999.0,
                y: 999.0,
                z: 999.0,
            })
        }
        fn build<'k>(&self, _: &'k Builder, v: Sym<'k, Vec3<f32>>) -> Sym<'k, Vec3<f32>> {
            v.try_normalize().unwrap_or(Vec3 {
                x: 999.0f32,
                y: 999.0,
                z: 999.0,
            })
        }
    }
    let input = Vec3 {
        x: 3.0f32,
        y: 4.0,
        z: 0.0,
    };
    let result = run(&[input], &K);
    // Must be the normalized vector, not the 999 sentinel
    assert_eq!(result[0], input.normalize());
    assert_ne!(
        result[0],
        Vec3 {
            x: 999.0f32,
            y: 999.0,
            z: 999.0
        }
    );
}

// [compute::ir::Op::Intrinsic.4]
#[test]
fn intrinsic4_try_normalize_vec2_bool_true_multiple_inputs() {
    // Verify across multiple distinct nonzero vectors
    struct K;
    impl Kernel for K {
        type In = Vec2<f32>;
        type Out = Vec2<f32>;
        const NAME: &'static str = "tn2multi";
        fn call(&self, v: Vec2<f32>) -> Vec2<f32> {
            v.try_normalize().unwrap_or(Vec2 { x: 0.0, y: 0.0 })
        }
        fn build<'k>(&self, _: &'k Builder, v: Sym<'k, Vec2<f32>>) -> Sym<'k, Vec2<f32>> {
            v.try_normalize().unwrap_or(Vec2 { x: 0.0f32, y: 0.0 })
        }
    }
    let inputs = [
        Vec2 { x: 1.0f32, y: 0.0 },
        Vec2 { x: 0.0, y: 1.0 },
        Vec2 { x: 3.0, y: 4.0 },
    ];
    let expected: Vec<_> = inputs
        .iter()
        .map(|&v| v.try_normalize().unwrap_or(Vec2 { x: 0.0, y: 0.0 }))
        .collect();
    assert_eq!(run(&inputs, &K), expected);
}

// ─── Kernel.1 ────────────────────────────────────────────────────────────────
// A kernel with the same expression in call() and build() computes the same
// values in the reference executor as on the host.

// [compute::kernel::Kernel.1]
#[test]
fn kernel1_vec2_add_same_as_host() {
    struct K(Vec2<f32>);
    impl Kernel for K {
        type In = Vec2<f32>;
        type Out = Vec2<f32>;
        const NAME: &'static str = "k1v2add";
        fn call(&self, v: Vec2<f32>) -> Vec2<f32> {
            v + self.0
        }
        fn build<'k>(&self, _: &'k Builder, v: Sym<'k, Vec2<f32>>) -> Sym<'k, Vec2<f32>> {
            v + self.0
        }
    }
    let k = K(Vec2 {
        x: 10.0f32,
        y: 20.0,
    });
    let inputs = [Vec2 { x: 1.0f32, y: 2.0 }, Vec2 { x: -5.0, y: 3.0 }];
    let expected: Vec<_> = inputs.iter().map(|&v| k.call(v)).collect();
    assert_eq!(run(&inputs, &k), expected);
}

// [compute::kernel::Kernel.1]
#[test]
fn kernel1_vec3_dot_product_same_as_host() {
    struct K(Vec3<f32>);
    impl Kernel for K {
        type In = Vec3<f32>;
        type Out = f32;
        const NAME: &'static str = "k1v3dot";
        fn call(&self, v: Vec3<f32>) -> f32 {
            v.dot(self.0)
        }
        fn build<'k>(&self, _: &'k Builder, v: Sym<'k, Vec3<f32>>) -> Sym<'k, f32> {
            v.dot(self.0)
        }
    }
    let k = K(Vec3 {
        x: 1.0f32,
        y: 2.0,
        z: 3.0,
    });
    let inputs = [
        Vec3 {
            x: 4.0f32,
            y: 5.0,
            z: 6.0,
        },
        Vec3 {
            x: -1.0,
            y: 0.0,
            z: 1.0,
        },
    ];
    let expected: Vec<_> = inputs.iter().map(|&v| k.call(v)).collect();
    assert_eq!(run(&inputs, &k), expected);
}

// [compute::kernel::Kernel.1]
#[test]
fn kernel1_vec4_length_squared_same_as_host() {
    struct K;
    impl Kernel for K {
        type In = Vec4<f32>;
        type Out = f32;
        const NAME: &'static str = "k1v4lensq";
        fn call(&self, v: Vec4<f32>) -> f32 {
            v.length_squared()
        }
        fn build<'k>(&self, _: &'k Builder, v: Sym<'k, Vec4<f32>>) -> Sym<'k, f32> {
            v.length_squared()
        }
    }
    let inputs = [
        Vec4 {
            x: 1.0f32,
            y: 2.0,
            z: 3.0,
            w: 4.0,
        },
        Vec4 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 1.0,
        },
    ];
    let expected: Vec<_> = inputs.iter().map(|&v| K.call(v)).collect();
    assert_eq!(run(&inputs, &K), expected);
}

// [compute::kernel::Kernel.1]
#[test]
fn kernel1_vec3_normalize_same_as_host() {
    struct K;
    impl Kernel for K {
        type In = Vec3<f32>;
        type Out = Vec3<f32>;
        const NAME: &'static str = "k1v3norm";
        fn call(&self, v: Vec3<f32>) -> Vec3<f32> {
            v.normalize()
        }
        fn build<'k>(&self, _: &'k Builder, v: Sym<'k, Vec3<f32>>) -> Sym<'k, Vec3<f32>> {
            v.normalize()
        }
    }
    let inputs = [
        Vec3 {
            x: 3.0f32,
            y: 4.0,
            z: 0.0,
        },
        Vec3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
    ];
    let expected: Vec<_> = inputs.iter().map(|&v| K.call(v)).collect();
    assert_eq!(run(&inputs, &K), expected);
}

// [compute::kernel::Kernel.1]
#[test]
fn kernel1_vec2_try_normalize_same_as_host() {
    struct K;
    impl Kernel for K {
        type In = Vec2<f32>;
        type Out = Vec2<f32>;
        const NAME: &'static str = "k1v2tn";
        fn call(&self, v: Vec2<f32>) -> Vec2<f32> {
            v.try_normalize().unwrap_or(Vec2 { x: 0.0, y: 0.0 })
        }
        fn build<'k>(&self, _: &'k Builder, v: Sym<'k, Vec2<f32>>) -> Sym<'k, Vec2<f32>> {
            v.try_normalize().unwrap_or(Vec2 { x: 0.0f32, y: 0.0 })
        }
    }
    let inputs = [
        Vec2 { x: 3.0f32, y: 4.0 }, // nonzero: Some
        Vec2 { x: 0.0, y: 0.0 },    // zero: None
    ];
    let expected: Vec<_> = inputs.iter().map(|&v| K.call(v)).collect();
    assert_eq!(run(&inputs, &K), expected);
}

// [compute::kernel::Kernel.1]
#[test]
fn kernel1_vec3_mul_scalar_same_as_host() {
    struct K(f32);
    impl Kernel for K {
        type In = Vec3<f32>;
        type Out = Vec3<f32>;
        const NAME: &'static str = "k1v3scale";
        fn call(&self, v: Vec3<f32>) -> Vec3<f32> {
            v * self.0
        }
        fn build<'k>(&self, _: &'k Builder, v: Sym<'k, Vec3<f32>>) -> Sym<'k, Vec3<f32>> {
            v * self.0
        }
    }
    let k = K(2.0f32);
    let inputs = [
        Vec3 {
            x: 1.0f32,
            y: -2.0,
            z: 3.0,
        },
        Vec3 {
            x: 0.5,
            y: 0.0,
            z: -1.0,
        },
    ];
    let expected: Vec<_> = inputs.iter().map(|&v| k.call(v)).collect();
    assert_eq!(run(&inputs, &k), expected);
}

// [compute::kernel::Kernel.1]
#[test]
fn kernel1_vec4_sub_same_as_host() {
    struct K(Vec4<f32>);
    impl Kernel for K {
        type In = Vec4<f32>;
        type Out = Vec4<f32>;
        const NAME: &'static str = "k1v4sub";
        fn call(&self, v: Vec4<f32>) -> Vec4<f32> {
            v - self.0
        }
        fn build<'k>(&self, _: &'k Builder, v: Sym<'k, Vec4<f32>>) -> Sym<'k, Vec4<f32>> {
            v - self.0
        }
    }
    let k = K(Vec4 {
        x: 1.0f32,
        y: 2.0,
        z: 3.0,
        w: 4.0,
    });
    let inputs = [Vec4 {
        x: 5.0f32,
        y: 6.0,
        z: 7.0,
        w: 8.0,
    }];
    let expected: Vec<_> = inputs.iter().map(|&v| k.call(v)).collect();
    assert_eq!(run(&inputs, &k), expected);
}

// ─── Reference.6 ─────────────────────────────────────────────────────────────
// BinaryOp/UnaryOp steps whose operands are vectors use num's definitions
// for those types (component-wise for Add/Sub/Mul, etc.).

// [compute::cpu::Reference.6]
#[test]
fn ref6_vec2_add_is_componentwise() {
    struct K(Vec2<f32>);
    impl Kernel for K {
        type In = Vec2<f32>;
        type Out = Vec2<f32>;
        const NAME: &'static str = "r6v2add";
        fn call(&self, v: Vec2<f32>) -> Vec2<f32> {
            v + self.0
        }
        fn build<'k>(&self, _: &'k Builder, v: Sym<'k, Vec2<f32>>) -> Sym<'k, Vec2<f32>> {
            v + self.0
        }
    }
    let k = K(Vec2 { x: 1.0f32, y: 2.0 });
    assert_eq!(
        run(&[Vec2 { x: 3.0f32, y: 4.0 }], &k),
        vec![Vec2 { x: 4.0f32, y: 6.0 }]
    );
}

// [compute::cpu::Reference.6]
#[test]
fn ref6_vec3_sub_is_componentwise() {
    struct K(Vec3<f32>);
    impl Kernel for K {
        type In = Vec3<f32>;
        type Out = Vec3<f32>;
        const NAME: &'static str = "r6v3sub";
        fn call(&self, v: Vec3<f32>) -> Vec3<f32> {
            v - self.0
        }
        fn build<'k>(&self, _: &'k Builder, v: Sym<'k, Vec3<f32>>) -> Sym<'k, Vec3<f32>> {
            v - self.0
        }
    }
    let k = K(Vec3 {
        x: 1.0f32,
        y: 1.0,
        z: 1.0,
    });
    assert_eq!(
        run(
            &[Vec3 {
                x: 5.0f32,
                y: 6.0,
                z: 7.0
            }],
            &k
        ),
        vec![Vec3 {
            x: 4.0f32,
            y: 5.0,
            z: 6.0
        }]
    );
}

// [compute::cpu::Reference.6]
#[test]
fn ref6_vec4_mul_is_componentwise() {
    struct K(Vec4<f32>);
    impl Kernel for K {
        type In = Vec4<f32>;
        type Out = Vec4<f32>;
        const NAME: &'static str = "r6v4mul";
        fn call(&self, v: Vec4<f32>) -> Vec4<f32> {
            v * self.0
        }
        fn build<'k>(&self, _: &'k Builder, v: Sym<'k, Vec4<f32>>) -> Sym<'k, Vec4<f32>> {
            v * self.0
        }
    }
    let k = K(Vec4 {
        x: 2.0f32,
        y: 3.0,
        z: 4.0,
        w: 5.0,
    });
    assert_eq!(
        run(
            &[Vec4 {
                x: 1.0f32,
                y: 2.0,
                z: 3.0,
                w: 4.0
            }],
            &k
        ),
        vec![Vec4 {
            x: 2.0f32,
            y: 6.0,
            z: 12.0,
            w: 20.0
        }]
    );
}

// [compute::cpu::Reference.6]
#[test]
fn ref6_vec3_neg_is_componentwise() {
    struct K;
    impl Kernel for K {
        type In = Vec3<f32>;
        type Out = Vec3<f32>;
        const NAME: &'static str = "r6v3neg";
        fn call(&self, v: Vec3<f32>) -> Vec3<f32> {
            -v
        }
        fn build<'k>(&self, _: &'k Builder, v: Sym<'k, Vec3<f32>>) -> Sym<'k, Vec3<f32>> {
            -v
        }
    }
    assert_eq!(
        run(
            &[Vec3 {
                x: 1.0f32,
                y: -2.0,
                z: 3.0
            }],
            &K
        ),
        vec![Vec3 {
            x: -1.0f32,
            y: 2.0,
            z: -3.0
        }]
    );
}

// [compute::cpu::Reference.6]
#[test]
fn ref6_vec2_mul_scalar_scales_each_component() {
    struct K(f32);
    impl Kernel for K {
        type In = Vec2<f32>;
        type Out = Vec2<f32>;
        const NAME: &'static str = "r6v2scale";
        fn call(&self, v: Vec2<f32>) -> Vec2<f32> {
            v * self.0
        }
        fn build<'k>(&self, _: &'k Builder, v: Sym<'k, Vec2<f32>>) -> Sym<'k, Vec2<f32>> {
            v * self.0
        }
    }
    assert_eq!(
        run(&[Vec2 { x: 1.0f32, y: 2.0 }], &K(3.0)),
        vec![Vec2 { x: 3.0f32, y: 6.0 }]
    );
}

// [compute::cpu::Reference.6]
#[test]
fn ref6_vec4_i32_add_is_componentwise() {
    struct K(Vec4<i32>);
    impl Kernel for K {
        type In = Vec4<i32>;
        type Out = Vec4<i32>;
        const NAME: &'static str = "r6v4i32add";
        fn call(&self, v: Vec4<i32>) -> Vec4<i32> {
            v + self.0
        }
        fn build<'k>(&self, _: &'k Builder, v: Sym<'k, Vec4<i32>>) -> Sym<'k, Vec4<i32>> {
            v + self.0
        }
    }
    let k = K(Vec4 {
        x: 1i32,
        y: 2,
        z: 3,
        w: 4,
    });
    assert_eq!(
        run(
            &[Vec4 {
                x: 10i32,
                y: 20,
                z: 30,
                w: 40
            }],
            &k
        ),
        vec![Vec4 {
            x: 11i32,
            y: 22,
            z: 33,
            w: 44
        }]
    );
}

// [compute::cpu::Reference.6]
#[test]
fn ref6_vec3_neg_integer_is_componentwise() {
    struct K;
    impl Kernel for K {
        type In = Vec3<i32>;
        type Out = Vec3<i32>;
        const NAME: &'static str = "r6v3negi32";
        fn call(&self, v: Vec3<i32>) -> Vec3<i32> {
            -v
        }
        fn build<'k>(&self, _: &'k Builder, v: Sym<'k, Vec3<i32>>) -> Sym<'k, Vec3<i32>> {
            -v
        }
    }
    assert_eq!(
        run(
            &[Vec3 {
                x: 1i32,
                y: -2,
                z: 3
            }],
            &K
        ),
        vec![Vec3 {
            x: -1i32,
            y: 2,
            z: -3
        }]
    );
}

// [compute::cpu::Reference.6]
#[test]
fn ref6_vec2_sub_is_componentwise() {
    struct K(Vec2<f32>);
    impl Kernel for K {
        type In = Vec2<f32>;
        type Out = Vec2<f32>;
        const NAME: &'static str = "r6v2sub";
        fn call(&self, v: Vec2<f32>) -> Vec2<f32> {
            v - self.0
        }
        fn build<'k>(&self, _: &'k Builder, v: Sym<'k, Vec2<f32>>) -> Sym<'k, Vec2<f32>> {
            v - self.0
        }
    }
    let k = K(Vec2 { x: 1.0f32, y: 1.0 });
    assert_eq!(
        run(&[Vec2 { x: 4.0f32, y: 5.0 }, Vec2 { x: -1.0, y: 3.0 }], &k),
        vec![Vec2 { x: 3.0f32, y: 4.0 }, Vec2 { x: -2.0, y: 2.0 }]
    );
}

// [compute::cpu::Reference.6]
#[test]
fn ref6_vec4_neg_is_componentwise() {
    struct K;
    impl Kernel for K {
        type In = Vec4<f32>;
        type Out = Vec4<f32>;
        const NAME: &'static str = "r6v4neg";
        fn call(&self, v: Vec4<f32>) -> Vec4<f32> {
            -v
        }
        fn build<'k>(&self, _: &'k Builder, v: Sym<'k, Vec4<f32>>) -> Sym<'k, Vec4<f32>> {
            -v
        }
    }
    assert_eq!(
        run(
            &[Vec4 {
                x: 1.0f32,
                y: -2.0,
                z: 0.0,
                w: 5.0
            }],
            &K
        ),
        vec![Vec4 {
            x: -1.0f32,
            y: 2.0,
            z: -0.0,
            w: -5.0
        }]
    );
}
