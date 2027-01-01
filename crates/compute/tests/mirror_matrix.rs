use compute::ir::{Intrinsic, Literal, Op, ValueId};
use compute::kernel::Builder;
use num::{Mat2x2, Mat3x3, Mat4x4};

fn sole_step(f: &compute::ir::Function) -> &compute::ir::Step {
    assert_eq!(
        f.steps.len(),
        1,
        "expected exactly 1 step, got {}",
        f.steps.len()
    );
    &f.steps[0]
}

// ─────────────────────────────────────────────────────────────
// [compute::kernel::Sym.13]
// column() of a symbolic matrix adds an Op::Field step for column n.
// ─────────────────────────────────────────────────────────────

// [compute::kernel::Sym.13]
#[test]
fn sym13_mat2x2_column_0_adds_field_0() {
    let b = Builder::new();
    let m = b.param::<Mat2x2<f32>>();
    let f = b.finish("t", m.column(0));
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Field(0));
    assert_eq!(s.inputs, vec![ValueId(0)]);
}

// [compute::kernel::Sym.13]
#[test]
fn sym13_mat2x2_column_1_adds_field_1() {
    let b = Builder::new();
    let m = b.param::<Mat2x2<f32>>();
    let f = b.finish("t", m.column(1));
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Field(1));
    assert_eq!(s.inputs, vec![ValueId(0)]);
}

// [compute::kernel::Sym.13]
#[test]
fn sym13_mat3x3_column_0_adds_field_0() {
    let b = Builder::new();
    let m = b.param::<Mat3x3<f32>>();
    let f = b.finish("t", m.column(0));
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Field(0));
    assert_eq!(s.inputs, vec![ValueId(0)]);
}

// [compute::kernel::Sym.13]
#[test]
fn sym13_mat3x3_column_1_adds_field_1() {
    let b = Builder::new();
    let m = b.param::<Mat3x3<f32>>();
    let f = b.finish("t", m.column(1));
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Field(1));
    assert_eq!(s.inputs, vec![ValueId(0)]);
}

// [compute::kernel::Sym.13]
#[test]
fn sym13_mat3x3_column_2_adds_field_2() {
    let b = Builder::new();
    let m = b.param::<Mat3x3<f32>>();
    let f = b.finish("t", m.column(2));
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Field(2));
    assert_eq!(s.inputs, vec![ValueId(0)]);
}

// [compute::kernel::Sym.13]
#[test]
fn sym13_mat4x4_column_0_adds_field_0() {
    let b = Builder::new();
    let m = b.param::<Mat4x4<f32>>();
    let f = b.finish("t", m.column(0));
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Field(0));
    assert_eq!(s.inputs, vec![ValueId(0)]);
}

// [compute::kernel::Sym.13]
#[test]
fn sym13_mat4x4_column_1_adds_field_1() {
    let b = Builder::new();
    let m = b.param::<Mat4x4<f32>>();
    let f = b.finish("t", m.column(1));
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Field(1));
    assert_eq!(s.inputs, vec![ValueId(0)]);
}

// [compute::kernel::Sym.13]
#[test]
fn sym13_mat4x4_column_2_adds_field_2() {
    let b = Builder::new();
    let m = b.param::<Mat4x4<f32>>();
    let f = b.finish("t", m.column(2));
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Field(2));
    assert_eq!(s.inputs, vec![ValueId(0)]);
}

// [compute::kernel::Sym.13]
#[test]
fn sym13_mat4x4_column_3_adds_field_3() {
    let b = Builder::new();
    let m = b.param::<Mat4x4<f32>>();
    let f = b.finish("t", m.column(3));
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Field(3));
    assert_eq!(s.inputs, vec![ValueId(0)]);
}

// [compute::kernel::Sym.13]
#[test]
fn sym13_column_index_matches_n_mat3x3() {
    // Verify the field index directly equals n for each valid column
    for n in 0..3 {
        let b = Builder::new();
        let m = b.param::<Mat3x3<f32>>();
        let col = m.column(n);
        let f = b.finish("t", col);
        let s = sole_step(&f);
        assert_eq!(s.op, Op::Field(n), "column({n}) should add Op::Field({n})");
    }
}

// [compute::kernel::Sym.13]
#[test]
fn sym13_column_index_matches_n_mat4x4() {
    for n in 0..4 {
        let b = Builder::new();
        let m = b.param::<Mat4x4<i32>>();
        let col = m.column(n);
        let f = b.finish("t", col);
        let s = sole_step(&f);
        assert_eq!(s.op, Op::Field(n), "column({n}) should add Op::Field({n})");
    }
}

// ─────────────────────────────────────────────────────────────
// [compute::kernel::Sym.14]
// row() of a symbolic matrix adds an Op::Intrinsic step with
// Intrinsic::Row and n as a literal.
// ─────────────────────────────────────────────────────────────

// [compute::kernel::Sym.14]
#[test]
fn sym14_mat2x2_row_0_adds_intrinsic_row() {
    let b = Builder::new();
    let m = b.param::<Mat2x2<f32>>();
    let r = m.row(0);
    let f = b.finish("t", r);
    assert!(
        f.steps
            .iter()
            .any(|s| s.op == Op::Intrinsic(Intrinsic::Row)),
        "expected an Op::Intrinsic(Intrinsic::Row) step"
    );
}

// [compute::kernel::Sym.14]
#[test]
fn sym14_mat2x2_row_1_adds_intrinsic_row() {
    let b = Builder::new();
    let m = b.param::<Mat2x2<f32>>();
    let r = m.row(1);
    let f = b.finish("t", r);
    assert!(
        f.steps
            .iter()
            .any(|s| s.op == Op::Intrinsic(Intrinsic::Row)),
        "expected an Op::Intrinsic(Intrinsic::Row) step"
    );
}

// [compute::kernel::Sym.14]
#[test]
fn sym14_mat3x3_row_2_adds_intrinsic_row() {
    let b = Builder::new();
    let m = b.param::<Mat3x3<f32>>();
    let r = m.row(2);
    let f = b.finish("t", r);
    assert!(
        f.steps
            .iter()
            .any(|s| s.op == Op::Intrinsic(Intrinsic::Row)),
        "expected an Op::Intrinsic(Intrinsic::Row) step"
    );
}

// [compute::kernel::Sym.14]
#[test]
fn sym14_mat4x4_row_3_adds_intrinsic_row() {
    let b = Builder::new();
    let m = b.param::<Mat4x4<f32>>();
    let r = m.row(3);
    let f = b.finish("t", r);
    assert!(
        f.steps
            .iter()
            .any(|s| s.op == Op::Intrinsic(Intrinsic::Row)),
        "expected an Op::Intrinsic(Intrinsic::Row) step"
    );
}

// [compute::kernel::Sym.14]
#[test]
fn sym14_row_also_adds_literal_for_n() {
    // The n argument must be represented as a Literal step (u32 literal per spec)
    let b = Builder::new();
    let m = b.param::<Mat2x2<f32>>();
    let r = m.row(0);
    let f = b.finish("t", r);
    assert!(
        f.steps.iter().any(|s| matches!(s.op, Op::Literal(_))),
        "expected a literal step encoding n"
    );
}

// [compute::kernel::Sym.14]
#[test]
fn sym14_mat2x2_row_0_literal_encodes_0() {
    let b = Builder::new();
    let m = b.param::<Mat2x2<f32>>();
    let r = m.row(0);
    let f = b.finish("t", r);
    let lit = f
        .steps
        .iter()
        .find_map(|s| {
            if let Op::Literal(l) = s.op {
                Some(l)
            } else {
                None
            }
        })
        .expect("literal step for n=0");
    assert_eq!(lit, Literal::Uint(0));
}

// [compute::kernel::Sym.14]
#[test]
fn sym14_mat2x2_row_1_literal_encodes_1() {
    let b = Builder::new();
    let m = b.param::<Mat2x2<f32>>();
    let r = m.row(1);
    let f = b.finish("t", r);
    let lit = f
        .steps
        .iter()
        .find_map(|s| {
            if let Op::Literal(l) = s.op {
                Some(l)
            } else {
                None
            }
        })
        .expect("literal step for n=1");
    assert_eq!(lit, Literal::Uint(1));
}

// [compute::kernel::Sym.14]
#[test]
fn sym14_mat3x3_row_2_literal_encodes_2() {
    let b = Builder::new();
    let m = b.param::<Mat3x3<f32>>();
    let r = m.row(2);
    let f = b.finish("t", r);
    let lit = f
        .steps
        .iter()
        .find_map(|s| {
            if let Op::Literal(l) = s.op {
                Some(l)
            } else {
                None
            }
        })
        .expect("literal step for n=2");
    assert_eq!(lit, Literal::Uint(2));
}

// [compute::kernel::Sym.14]
#[test]
fn sym14_mat4x4_row_3_literal_encodes_3() {
    let b = Builder::new();
    let m = b.param::<Mat4x4<f32>>();
    let r = m.row(3);
    let f = b.finish("t", r);
    let lit = f
        .steps
        .iter()
        .find_map(|s| {
            if let Op::Literal(l) = s.op {
                Some(l)
            } else {
                None
            }
        })
        .expect("literal step for n=3");
    assert_eq!(lit, Literal::Uint(3));
}

// [compute::kernel::Sym.14]
#[test]
fn sym14_row_intrinsic_first_input_is_matrix() {
    // The first input to the Row intrinsic is the matrix itself
    let b = Builder::new();
    let m = b.param::<Mat2x2<f32>>();
    let f = b.finish("t", m.row(0));
    let row_step = f
        .steps
        .iter()
        .find(|s| s.op == Op::Intrinsic(Intrinsic::Row))
        .expect("Row intrinsic step");
    assert_eq!(
        row_step.inputs[0],
        ValueId(0),
        "first input to Row must be the matrix"
    );
}

// [compute::kernel::Sym.14]
#[test]
fn sym14_row_adds_exactly_two_steps() {
    // 1 literal for n and 1 Row intrinsic
    let b = Builder::new();
    let m = b.param::<Mat2x2<f32>>();
    let r = m.row(0);
    let f = b.finish("t", r);
    assert_eq!(
        f.steps.len(),
        2,
        "row() should add exactly 2 steps (literal + intrinsic)"
    );
}

// [compute::kernel::Sym.14]
#[test]
fn sym14_different_n_produce_different_literals() {
    let b0 = Builder::new();
    let m0 = b0.param::<Mat3x3<f32>>();
    let r0 = m0.row(0);
    let f0 = b0.finish("t", r0);
    let lit0 = f0
        .steps
        .iter()
        .find_map(|s| {
            if let Op::Literal(l) = s.op {
                Some(l)
            } else {
                None
            }
        })
        .expect("literal step for n=0");

    let b2 = Builder::new();
    let m2 = b2.param::<Mat3x3<f32>>();
    let r2 = m2.row(2);
    let f2 = b2.finish("t", r2);
    let lit2 = f2
        .steps
        .iter()
        .find_map(|s| {
            if let Op::Literal(l) = s.op {
                Some(l)
            } else {
                None
            }
        })
        .expect("literal step for n=2");

    assert_ne!(lit0, lit2, "n=0 and n=2 should produce different literals");
}

// [compute::kernel::Sym.14]
#[test]
fn sym14_row_intrinsic_has_two_inputs() {
    // The Row step takes the matrix and the literal as its two inputs
    let b = Builder::new();
    let m = b.param::<Mat3x3<f32>>();
    let f = b.finish("t", m.row(1));
    let row_step = f
        .steps
        .iter()
        .find(|s| s.op == Op::Intrinsic(Intrinsic::Row))
        .expect("Row intrinsic step");
    assert_eq!(
        row_step.inputs.len(),
        2,
        "Row step must have exactly 2 inputs"
    );
}

// ─────────────────────────────────────────────────────────────
// [compute::kernel::Sym.15]
// column() and row() panic when n is not less than the dimension.
// ─────────────────────────────────────────────────────────────

// [compute::kernel::Sym.15]
#[test]
#[should_panic]
fn sym15_mat2x2_column_at_dim_panics() {
    let b = Builder::new();
    let m = b.param::<Mat2x2<f32>>();
    let _ = m.column(2); // n == dim == 2, must panic
}

// [compute::kernel::Sym.15]
#[test]
#[should_panic]
fn sym15_mat2x2_column_beyond_dim_panics() {
    let b = Builder::new();
    let m = b.param::<Mat2x2<f32>>();
    let _ = m.column(5); // n >> dim, must panic
}

// [compute::kernel::Sym.15]
#[test]
#[should_panic]
fn sym15_mat3x3_column_at_dim_panics() {
    let b = Builder::new();
    let m = b.param::<Mat3x3<f32>>();
    let _ = m.column(3); // n == dim == 3, must panic
}

// [compute::kernel::Sym.15]
#[test]
#[should_panic]
fn sym15_mat4x4_column_at_dim_panics() {
    let b = Builder::new();
    let m = b.param::<Mat4x4<f32>>();
    let _ = m.column(4); // n == dim == 4, must panic
}

// [compute::kernel::Sym.15]
#[test]
#[should_panic]
fn sym15_mat2x2_row_at_dim_panics() {
    let b = Builder::new();
    let m = b.param::<Mat2x2<f32>>();
    let _ = m.row(2); // n == dim == 2, must panic
}

// [compute::kernel::Sym.15]
#[test]
#[should_panic]
fn sym15_mat2x2_row_beyond_dim_panics() {
    let b = Builder::new();
    let m = b.param::<Mat2x2<f32>>();
    let _ = m.row(99); // n >> dim, must panic
}

// [compute::kernel::Sym.15]
#[test]
#[should_panic]
fn sym15_mat3x3_row_at_dim_panics() {
    let b = Builder::new();
    let m = b.param::<Mat3x3<f32>>();
    let _ = m.row(3); // n == dim == 3, must panic
}

// [compute::kernel::Sym.15]
#[test]
#[should_panic]
fn sym15_mat4x4_row_at_dim_panics() {
    let b = Builder::new();
    let m = b.param::<Mat4x4<f32>>();
    let _ = m.row(4); // n == dim == 4, must panic
}

// Verify that valid in-bound indices do NOT panic (guards against over-eager panics)

// [compute::kernel::Sym.15]
#[test]
fn sym15_mat2x2_column_last_valid_does_not_panic() {
    let b = Builder::new();
    let m = b.param::<Mat2x2<f32>>();
    let _ = m.column(1); // n == dim-1 == 1, valid
}

// [compute::kernel::Sym.15]
#[test]
fn sym15_mat3x3_column_last_valid_does_not_panic() {
    let b = Builder::new();
    let m = b.param::<Mat3x3<f32>>();
    let _ = m.column(2); // n == dim-1 == 2, valid
}

// [compute::kernel::Sym.15]
#[test]
fn sym15_mat4x4_column_last_valid_does_not_panic() {
    let b = Builder::new();
    let m = b.param::<Mat4x4<f32>>();
    let _ = m.column(3); // n == dim-1 == 3, valid
}

// [compute::kernel::Sym.15]
#[test]
fn sym15_mat2x2_row_last_valid_does_not_panic() {
    let b = Builder::new();
    let m = b.param::<Mat2x2<f32>>();
    let _ = m.row(1); // n == dim-1 == 1, valid
}

// [compute::kernel::Sym.15]
#[test]
fn sym15_mat3x3_row_last_valid_does_not_panic() {
    let b = Builder::new();
    let m = b.param::<Mat3x3<f32>>();
    let _ = m.row(2); // n == dim-1 == 2, valid
}

// [compute::kernel::Sym.15]
#[test]
fn sym15_mat4x4_row_last_valid_does_not_panic() {
    let b = Builder::new();
    let m = b.param::<Mat4x4<f32>>();
    let _ = m.row(3); // n == dim-1 == 3, valid
}
