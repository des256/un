use compute::{
    Element,
    ir::{Op, Type, ValueId},
    kernel::Builder,
};

// [compute::kernel::Sym::value.2]
// outer.value() called inside a `then` closure returns the same ValueId as outside.
#[test]
fn sym_value_inside_then_equals_outside() {
    let builder = Builder::new();
    let cond = builder.param::<bool>();
    let outer = builder.param::<f32>();
    let outer_id = outer.value();

    let mut id_captured = ValueId(u32::MAX);
    let result = builder.branch(
        cond,
        || {
            id_captured = outer.value();
            outer
        },
        || outer,
    );
    let _ = builder.finish("test", result);

    assert_eq!(id_captured, outer_id);
}

// [compute::kernel::Sym::value.2]
// outer.value() called inside an `otherwise` closure returns the same ValueId as outside.
#[test]
fn sym_value_inside_otherwise_equals_outside() {
    let builder = Builder::new();
    let cond = builder.param::<bool>();
    let outer = builder.param::<f32>();
    let outer_id = outer.value();

    let mut id_captured = ValueId(u32::MAX);
    let result = builder.branch(
        cond,
        || outer,
        || {
            id_captured = outer.value();
            outer
        },
    );
    let _ = builder.finish("test", result);

    assert_eq!(id_captured, outer_id);
}

// [compute::kernel::Sym::value.2]
// outer.value() called inside a `body` closure returns the same ValueId as outside.
#[test]
fn sym_value_inside_body_equals_outside() {
    let builder = Builder::new();
    let count = builder.param::<u32>();
    let initial = builder.param::<f32>();
    let outer = builder.param::<f32>();
    let outer_id = outer.value();

    let mut id_captured = ValueId(u32::MAX);
    let result = builder.repeat(count, initial, |_iter, _carried| {
        id_captured = outer.value();
        outer
    });
    let _ = builder.finish("test", result);

    assert_eq!(id_captured, outer_id);
}

// [compute::kernel::Sym::value.2]
// The ValueId from outer.value() is numbered in the outer function, which differs
// from the ValueId the inner function assigns to the same captured value as a parameter.
#[test]
fn sym_value_outer_numbering_differs_from_inner_captured_param_position() {
    let builder = Builder::new();
    let cond = builder.param::<bool>(); // outer ValueId(0)
    let outer = builder.param::<f32>(); // outer ValueId(1)

    let result = builder.branch(cond, || outer, || outer);
    let f = builder.finish("test", result);

    let if_step = f.steps.iter().find(|s| s.op == Op::If).unwrap();
    let then_func = &if_step.functions[0];

    // outer.value() reflects the outer function numbering: ValueId(1)
    assert_eq!(outer.value(), ValueId(1));
    // The inner function has exactly one captured param for `outer`
    assert_eq!(then_func.params.len(), 1);
    // In the inner function outer is the first (and only) param, so its inner-function
    // ValueId would be ValueId(0).  outer.value() is ValueId(1) — they differ.
    assert_ne!(outer.value(), ValueId(0));
}

// [compute::kernel::Builder.2]
// A step output produced outside (not a param) is captured as an input of the Op::If
// step and as a parameter of both inner functions when used inside `then`/`otherwise`.
#[test]
fn builder_branch_captures_step_output_from_outside() {
    let builder = Builder::new();
    let cond = builder.param::<bool>();
    let lit = builder.literal(42.0f32); // step output from outside

    let result = builder.branch(cond, || lit, || lit);
    let f = builder.finish("test", result);

    let if_step = f.steps.iter().find(|s| s.op == Op::If).unwrap();
    assert!(
        if_step.inputs.contains(&lit.value()),
        "captured step output must be an input of the Op::If step"
    );
    for func in &if_step.functions {
        assert!(
            func.params.iter().any(|p| *p == Type::Element(f32::LAYOUT)),
            "each inner function must have the captured value as a parameter"
        );
    }
}

// [compute::kernel::Builder.2]
// A step output produced outside is captured as an input of the Op::Loop step and
// as a parameter of the loop function when used inside `body`.
#[test]
fn builder_repeat_captures_step_output_from_outside() {
    let builder = Builder::new();
    let count = builder.param::<u32>();
    let initial = builder.param::<f32>();
    let lit = builder.literal(1.0f32); // step output from outside

    let result = builder.repeat(count, initial, |_iter, v| {
        let cond_true = builder.literal(true);
        builder.select(cond_true, lit, v)
    });
    let f = builder.finish("test", result);

    let loop_step = f.steps.iter().find(|s| s.op == Op::Loop).unwrap();
    assert!(
        loop_step.inputs.contains(&lit.value()),
        "captured step output must be an input of the Op::Loop step"
    );
    let loop_func = &loop_step.functions[0];
    // iter (u32) + carried (f32) + captured lit (f32) = at least 3 params
    assert!(
        loop_func.params.len() >= 3,
        "loop function must include natural params plus the captured param"
    );
}
