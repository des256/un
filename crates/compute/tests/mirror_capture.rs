use compute::{
    Element,
    ir::{BinaryOp, Intrinsic, Op, Type},
    kernel::Builder,
};
use num::Vec2;

// [compute::kernel::Sym.18]
// Operator (scalar): `outer + outer` inside `then`; outer is from outside the closure.
// The Op::If step must list outer as an input, the `then` function must have a param
// for it, and the Add step inside must reference that inner param.
#[test]
fn capture_operator_scalar_in_branch_then() {
    let b = Builder::new();
    let cond = b.param::<bool>(); // ValueId(0) outer
    let outer = b.param::<f32>(); // ValueId(1) outer
    let result = b.branch(cond, || outer + outer, || b.literal(0.0f32));
    let f = b.finish("t", result);

    let if_step = f.steps.iter().find(|s| s.op == Op::If).unwrap();
    assert!(
        if_step.inputs.contains(&outer.value()),
        "captured outer value must be an input of Op::If"
    );
    let then_fn = &if_step.functions[0];
    assert!(
        then_fn
            .params
            .iter()
            .any(|p| *p == Type::Element(f32::LAYOUT)),
        "then-function must have f32 param for captured outer"
    );
    let add_step = then_fn
        .steps
        .iter()
        .find(|s| s.op == Op::Binary(BinaryOp::Add))
        .unwrap();
    // inputs must reference inner-function params, not the outer value ID
    for &inp in &add_step.inputs {
        assert!(
            inp.0 < then_fn.params.len() as u32,
            "add step input {:?} must be a param of the inner function",
            inp
        );
    }
    assert_ne!(
        add_step.inputs[0],
        outer.value(),
        "inner step must not use the outer function's value ID directly"
    );
}

// [compute::kernel::Sym.18]
// Comparison method (scalar): `outer_a.less(outer_b)` inside `then`.
#[test]
fn capture_comparison_scalar_in_branch_then() {
    let b = Builder::new();
    let cond = b.param::<bool>(); // ValueId(0) outer
    let outer_a = b.param::<i32>(); // ValueId(1) outer
    let outer_b = b.param::<i32>(); // ValueId(2) outer
    let result = b.branch(cond, || outer_a.less(outer_b), || b.literal(false));
    let f = b.finish("t", result);

    let if_step = f.steps.iter().find(|s| s.op == Op::If).unwrap();
    assert!(if_step.inputs.contains(&outer_a.value()));
    assert!(if_step.inputs.contains(&outer_b.value()));
    let then_fn = &if_step.functions[0];
    // both i32 values are captured as params
    let i32_count = then_fn
        .params
        .iter()
        .filter(|p| **p == Type::Element(i32::LAYOUT))
        .count();
    assert_eq!(
        i32_count, 2,
        "then-function must have two i32 params for the two captured values"
    );
    let lt_step = then_fn
        .steps
        .iter()
        .find(|s| s.op == Op::Binary(BinaryOp::Lt))
        .unwrap();
    for &inp in &lt_step.inputs {
        assert!(
            inp.0 < then_fn.params.len() as u32,
            "lt step input {:?} must be a param of the inner function",
            inp
        );
    }
}

// [compute::kernel::Sym.18]
// Intrinsic method with one output (scalar): `outer.sqrt()` inside `then`.
#[test]
fn capture_method_one_output_scalar_in_branch_then() {
    let b = Builder::new();
    let cond = b.param::<bool>(); // ValueId(0) outer
    let outer = b.param::<f32>(); // ValueId(1) outer
    let result = b.branch(cond, || outer.sqrt(), || b.literal(0.0f32));
    let f = b.finish("t", result);

    let if_step = f.steps.iter().find(|s| s.op == Op::If).unwrap();
    assert!(if_step.inputs.contains(&outer.value()));
    let then_fn = &if_step.functions[0];
    assert!(
        then_fn
            .params
            .iter()
            .any(|p| *p == Type::Element(f32::LAYOUT))
    );
    let sqrt_step = then_fn
        .steps
        .iter()
        .find(|s| s.op == Op::Intrinsic(Intrinsic::Sqrt))
        .unwrap();
    assert_eq!(sqrt_step.inputs.len(), 1);
    assert!(
        sqrt_step.inputs[0].0 < then_fn.params.len() as u32,
        "sqrt input must reference inner-function param"
    );
    assert_ne!(
        sqrt_step.inputs[0],
        outer.value(),
        "sqrt input must use the inner param, not the outer value ID"
    );
}

// [compute::kernel::Sym.18]
// Checked method (scalar): `outer.checked_add(outer)` inside `then`.
// The step must have two outputs and its inputs must reference inner params.
#[test]
fn capture_checked_method_scalar_in_branch_then() {
    let b = Builder::new();
    let cond = b.param::<bool>(); // ValueId(0) outer
    let outer = b.param::<i32>(); // ValueId(1) outer
    let result = b.branch(
        cond,
        || outer.checked_add(outer).unchecked(),
        || b.literal(0i32),
    );
    let f = b.finish("t", result);

    let if_step = f.steps.iter().find(|s| s.op == Op::If).unwrap();
    assert!(if_step.inputs.contains(&outer.value()));
    let then_fn = &if_step.functions[0];
    assert!(
        then_fn
            .params
            .iter()
            .any(|p| *p == Type::Element(i32::LAYOUT))
    );
    let checked_step = then_fn
        .steps
        .iter()
        .find(|s| s.op == Op::Intrinsic(Intrinsic::CheckedAdd))
        .unwrap();
    assert_eq!(
        checked_step.outputs.len(),
        2,
        "checked method must produce two outputs"
    );
    for &inp in &checked_step.inputs {
        assert!(
            inp.0 < then_fn.params.len() as u32,
            "checked_add input {:?} must reference inner-function param",
            inp
        );
    }
    assert_ne!(checked_step.inputs[0], outer.value());
}

// [compute::kernel::Sym.18]
// Operator (vector): `outer + outer` for Vec2<f32> inside `then`.
#[test]
fn capture_operator_vector_in_branch_then() {
    let b = Builder::new();
    let cond = b.param::<bool>(); // ValueId(0) outer
    let outer = b.param::<Vec2<f32>>(); // ValueId(1) outer
    let result = b.branch(
        cond,
        || outer + outer,
        || b.constant(Vec2::<f32> { x: 0.0, y: 0.0 }),
    );
    let f = b.finish("t", result);

    let if_step = f.steps.iter().find(|s| s.op == Op::If).unwrap();
    assert!(if_step.inputs.contains(&outer.value()));
    let then_fn = &if_step.functions[0];
    assert!(
        then_fn
            .params
            .iter()
            .any(|p| *p == Type::Element(Vec2::<f32>::LAYOUT))
    );
    let add_step = then_fn
        .steps
        .iter()
        .find(|s| s.op == Op::Binary(BinaryOp::Add))
        .unwrap();
    for &inp in &add_step.inputs {
        assert!(
            inp.0 < then_fn.params.len() as u32,
            "vector add step input {:?} must reference inner-function param",
            inp
        );
    }
    assert_ne!(add_step.inputs[0], outer.value());
}

// [compute::kernel::Sym.18]
// Comparison method (vector): `outer_a.lt_mask(outer_b)` inside `then`.
#[test]
fn capture_comparison_vector_in_branch_then() {
    let b = Builder::new();
    let cond = b.param::<bool>();
    let outer_a = b.param::<Vec2<f32>>();
    let outer_b = b.param::<Vec2<f32>>();
    let result = b.branch(
        cond,
        || outer_a.lt_mask(outer_b),
        || b.constant(Vec2::<bool> { x: false, y: false }),
    );
    let f = b.finish("t", result);

    let if_step = f.steps.iter().find(|s| s.op == Op::If).unwrap();
    assert!(if_step.inputs.contains(&outer_a.value()));
    assert!(if_step.inputs.contains(&outer_b.value()));
    let then_fn = &if_step.functions[0];
    let lt_mask_step = then_fn
        .steps
        .iter()
        .find(|s| s.op == Op::Intrinsic(Intrinsic::LtMask))
        .unwrap();
    for &inp in &lt_mask_step.inputs {
        assert!(
            inp.0 < then_fn.params.len() as u32,
            "lt_mask input {:?} must reference inner-function param",
            inp
        );
    }
}

// [compute::kernel::Sym.18]
// Intrinsic method with one output (vector): `outer.normalize()` inside `then`.
#[test]
fn capture_method_one_output_vector_in_branch_then() {
    let b = Builder::new();
    let cond = b.param::<bool>();
    let outer = b.param::<Vec2<f32>>();
    let result = b.branch(
        cond,
        || outer.normalize(),
        || b.constant(Vec2::<f32> { x: 0.0, y: 0.0 }),
    );
    let f = b.finish("t", result);

    let if_step = f.steps.iter().find(|s| s.op == Op::If).unwrap();
    assert!(if_step.inputs.contains(&outer.value()));
    let then_fn = &if_step.functions[0];
    assert!(
        then_fn
            .params
            .iter()
            .any(|p| *p == Type::Element(Vec2::<f32>::LAYOUT))
    );
    let norm_step = then_fn
        .steps
        .iter()
        .find(|s| s.op == Op::Intrinsic(Intrinsic::Normalize))
        .unwrap();
    assert_eq!(norm_step.inputs.len(), 1);
    assert!(
        norm_step.inputs[0].0 < then_fn.params.len() as u32,
        "normalize input must reference inner-function param"
    );
    assert_ne!(norm_step.inputs[0], outer.value());
}

// [compute::kernel::Sym.18]
// Checked method (vector): `outer.try_normalize()` inside `then`.
// The step must have two outputs.
#[test]
fn capture_checked_method_vector_in_branch_then() {
    let b = Builder::new();
    let cond = b.param::<bool>();
    let outer = b.param::<Vec2<f32>>();
    let result = b.branch(
        cond,
        || outer.try_normalize().unchecked(),
        || b.constant(Vec2::<f32> { x: 0.0, y: 0.0 }),
    );
    let f = b.finish("t", result);

    let if_step = f.steps.iter().find(|s| s.op == Op::If).unwrap();
    assert!(if_step.inputs.contains(&outer.value()));
    let then_fn = &if_step.functions[0];
    assert!(
        then_fn
            .params
            .iter()
            .any(|p| *p == Type::Element(Vec2::<f32>::LAYOUT))
    );
    let try_norm_step = then_fn
        .steps
        .iter()
        .find(|s| s.op == Op::Intrinsic(Intrinsic::TryNormalize))
        .unwrap();
    assert_eq!(
        try_norm_step.outputs.len(),
        2,
        "try_normalize must produce two outputs"
    );
    assert_eq!(try_norm_step.inputs.len(), 1);
    assert!(try_norm_step.inputs[0].0 < then_fn.params.len() as u32);
    assert_ne!(try_norm_step.inputs[0], outer.value());
}

// [compute::kernel::Sym.18]
// Operator in `otherwise` (scalar): capture also occurs in the second closure.
#[test]
fn capture_operator_scalar_in_branch_otherwise() {
    let b = Builder::new();
    let cond = b.param::<bool>(); // ValueId(0) outer
    let outer = b.param::<f32>(); // ValueId(1) outer
    // outer is used only inside `otherwise`
    let result = b.branch(cond, || b.literal(0.0f32), || outer + outer);
    let f = b.finish("t", result);

    let if_step = f.steps.iter().find(|s| s.op == Op::If).unwrap();
    assert!(if_step.inputs.contains(&outer.value()));
    // `otherwise` is functions[1]
    let otherwise_fn = &if_step.functions[1];
    assert!(
        otherwise_fn
            .params
            .iter()
            .any(|p| *p == Type::Element(f32::LAYOUT))
    );
    let add_step = otherwise_fn
        .steps
        .iter()
        .find(|s| s.op == Op::Binary(BinaryOp::Add))
        .unwrap();
    for &inp in &add_step.inputs {
        assert!(
            inp.0 < otherwise_fn.params.len() as u32,
            "add step input {:?} must reference inner-function param in otherwise",
            inp
        );
    }
    assert_ne!(add_step.inputs[0], outer.value());
}

// [compute::kernel::Sym.18]
// Method in `body` of `repeat` (scalar): capture also occurs in the Loop body closure.
// Uses `abs()` on an outer f32 that is neither `count` nor the carried value.
#[test]
fn capture_method_scalar_in_repeat_body() {
    let b = Builder::new();
    let count = b.param::<u32>(); // ValueId(0) outer
    let outer = b.param::<f32>(); // ValueId(1) outer – captured
    let initial = b.param::<f32>(); // ValueId(2) outer – carried
    let result = b.repeat(count, initial, |_iter, _v| outer.abs());
    let f = b.finish("t", result);

    let loop_step = f.steps.iter().find(|s| s.op == Op::Loop).unwrap();
    assert!(
        loop_step.inputs.contains(&outer.value()),
        "captured outer value must be an input of Op::Loop"
    );
    let body_fn = &loop_step.functions[0];
    // body params: [u32 iter, f32 carried, f32 captured-outer]
    assert!(
        body_fn
            .params
            .iter()
            .any(|p| *p == Type::Element(f32::LAYOUT))
    );
    let abs_step = body_fn
        .steps
        .iter()
        .find(|s| s.op == Op::Intrinsic(Intrinsic::Abs))
        .unwrap();
    assert_eq!(abs_step.inputs.len(), 1);
    assert!(
        abs_step.inputs[0].0 < body_fn.params.len() as u32,
        "abs input must reference a param of the body function"
    );
    // outer's value ID in the outer fn (ValueId(1)) differs from its captured
    // position in the body fn (ValueId(2): after iter(0) and carried(1))
    assert_ne!(
        abs_step.inputs[0],
        outer.value(),
        "body step must not use the outer fn's value ID directly"
    );
}
