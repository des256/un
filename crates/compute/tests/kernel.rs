use compute::{
    Element,
    ir::{Function, Intrinsic, Literal, Op, Type, UnaryOp, ValueId},
    kernel::{Builder, Operand, Sym, SymOption},
};
use num::Vec2;

// [compute::kernel::Builder::new.1]
#[test]
fn builder_new_empty() {
    let builder = Builder::new();
    let p = builder.param::<f32>();
    let f = builder.finish("empty", p);
    assert_eq!(f.params.len(), 1);
    assert_eq!(f.steps.len(), 0);
}

// [compute::kernel::Builder::param.1]
#[test]
fn builder_param_adds_element_type() {
    let builder = Builder::new();
    let p = builder.param::<f32>();
    let f = builder.finish("test", p);
    assert_eq!(f.params.len(), 1);
    assert_eq!(f.params[0], Type::Element(f32::LAYOUT));
}

// [compute::kernel::Builder::param.1]
#[test]
fn builder_param_returns_sym_for_first_value() {
    let builder = Builder::new();
    let p = builder.param::<f32>();
    assert_eq!(p.value(), ValueId(0));
}

// [compute::kernel::Builder::literal.1]
#[test]
fn builder_literal_float_variant() {
    let builder = Builder::new();
    let lit = builder.literal(3.14f32);
    let f = builder.finish("test", lit);
    assert_eq!(f.steps.len(), 1);
    if let Op::Literal(Literal::Float(v)) = f.steps[0].op {
        assert_eq!(v, 3.14f32 as f64);
    } else {
        panic!("expected Op::Literal(Literal::Float(_))");
    }
}

// [compute::kernel::Builder::literal.1]
#[test]
fn builder_literal_signed_int_variant() {
    let builder = Builder::new();
    let lit = builder.literal(-42i32);
    let f = builder.finish("test", lit);
    assert_eq!(f.steps.len(), 1);
    assert!(matches!(f.steps[0].op, Op::Literal(Literal::Int(-42))));
}

// [compute::kernel::Builder::literal.1]
#[test]
fn builder_literal_uint_variant() {
    let builder = Builder::new();
    let lit = builder.literal(42u32);
    let f = builder.finish("test", lit);
    assert_eq!(f.steps.len(), 1);
    assert!(matches!(f.steps[0].op, Op::Literal(Literal::Uint(42))));
}

// [compute::kernel::Builder::literal.1]
#[test]
fn builder_literal_bool_variant() {
    let builder = Builder::new();
    let lit = builder.literal(true);
    let f = builder.finish("test", lit);
    assert_eq!(f.steps.len(), 1);
    assert!(matches!(f.steps[0].op, Op::Literal(Literal::Bool(true))));
}

// [compute::kernel::Builder::literal.1]
#[test]
fn builder_literal_int_as_conversion() {
    let builder = Builder::new();
    let lit = builder.literal(-1i32);
    let f = builder.finish("test", lit);
    if let Op::Literal(Literal::Int(v)) = f.steps[0].op {
        assert_eq!(v, -1i32 as i64);
    } else {
        panic!("expected Op::Literal(Literal::Int(_))");
    }
}

// [compute::kernel::Builder::select.1]
#[test]
fn builder_select_adds_select_step() {
    let builder = Builder::new();
    let cond = builder.param::<bool>();
    let a = builder.param::<f32>();
    let b = builder.param::<f32>();
    let result = builder.select(cond, a, b);
    let f = builder.finish("test", result);
    let sel = f.steps.iter().find(|s| s.op == Op::Select);
    assert!(sel.is_some());
    let sel = sel.unwrap();
    assert_eq!(sel.inputs[0], cond.value());
    assert_eq!(sel.inputs[1], a.value());
    assert_eq!(sel.inputs[2], b.value());
    assert_eq!(sel.outputs.len(), 1);
    assert_eq!(sel.outputs[0], Type::Element(f32::LAYOUT));
}

// [compute::kernel::Builder::construct.1]
#[test]
fn builder_construct_adds_construct_step() {
    let builder = Builder::new();
    let x = builder.param::<f32>();
    let y = builder.param::<f32>();
    let v = builder.construct::<Vec2<f32>>(&[x.value(), y.value()]);
    let f = builder.finish("test", v);
    let cs = f.steps.iter().find(|s| s.op == Op::Construct);
    assert!(cs.is_some());
    let cs = cs.unwrap();
    assert_eq!(cs.inputs, vec![x.value(), y.value()]);
    assert_eq!(cs.outputs.len(), 1);
    assert_eq!(cs.outputs[0], Type::Element(Vec2::<f32>::LAYOUT));
}

// [compute::kernel::Builder::intrinsic.1]
#[test]
fn builder_intrinsic_single_output() {
    let builder = Builder::new();
    let x = builder.param::<f32>();
    let result = builder.intrinsic::<f32>(Intrinsic::Abs, &[x.value()]);
    let f = builder.finish("test", result);
    let step = f
        .steps
        .iter()
        .find(|s| s.op == Op::Intrinsic(Intrinsic::Abs));
    assert!(step.is_some());
    let s = step.unwrap();
    assert_eq!(s.inputs, vec![x.value()]);
    assert_eq!(s.outputs.len(), 1);
    assert_eq!(s.outputs[0], Type::Element(f32::LAYOUT));
}

// [compute::kernel::Builder::intrinsic_pair.1]
#[test]
fn builder_intrinsic_pair_two_outputs() {
    let builder = Builder::new();
    let x = builder.param::<u32>();
    let (ok, val) =
        builder.intrinsic_pair::<bool, u32>(Intrinsic::CheckedAdd, &[x.value(), x.value()]);
    let f = builder.finish("test", val);
    let step = f
        .steps
        .iter()
        .find(|s| s.op == Op::Intrinsic(Intrinsic::CheckedAdd));
    assert!(step.is_some());
    let s = step.unwrap();
    assert_eq!(s.outputs.len(), 2);
    assert_eq!(s.outputs[0], Type::Element(bool::LAYOUT));
    assert_eq!(s.outputs[1], Type::Element(u32::LAYOUT));
    assert_ne!(ok.value(), val.value());
}

// [compute::kernel::Builder::constant.1]
#[test]
fn builder_constant_scalar_is_literal() {
    let builder = Builder::new();
    let c = builder.constant(42.0f32);
    let f = builder.finish("test", c);
    assert_eq!(f.steps.len(), 1);
    if let Op::Literal(Literal::Float(v)) = f.steps[0].op {
        assert_eq!(v, 42.0f32 as f64);
    } else {
        panic!("expected Op::Literal(Literal::Float(_)) for scalar constant");
    }
}

// [compute::kernel::Builder::constant.1]
#[test]
fn builder_constant_vector_has_construct_and_literals() {
    let builder = Builder::new();
    let c = builder.constant(Vec2 {
        x: 1.0f32,
        y: 2.0f32,
    });
    let f = builder.finish("test", c);
    assert!(f.steps.iter().any(|s| s.op == Op::Construct));
    assert!(f.steps.iter().any(|s| matches!(s.op, Op::Literal(_))));
}

// [compute::kernel::Sym::field.1]
#[test]
fn sym_field_adds_field_step() {
    let builder = Builder::new();
    let v = builder.param::<Vec2<f32>>();
    let x: Sym<'_, f32> = v.field(0);
    let f = builder.finish("test", x);
    let fs = f.steps.iter().find(|s| s.op == Op::Field(0));
    assert!(fs.is_some());
    let fs = fs.unwrap();
    assert_eq!(fs.inputs, vec![v.value()]);
    assert_eq!(fs.outputs.len(), 1);
    assert_eq!(fs.outputs[0], Type::Element(f32::LAYOUT));
}

// [compute::kernel::Builder.1]
#[test]
#[should_panic]
fn builder_construct_wrong_field_count_panics() {
    let builder = Builder::new();
    let x = builder.param::<f32>();
    // Vec2<f32> requires 2 f32 fields; only 1 provided
    let _ = builder.construct::<Vec2<f32>>(&[x.value()]);
}

// [compute::kernel::Builder.1]
#[test]
#[should_panic]
fn sym_field_on_scalar_panics() {
    let builder = Builder::new();
    let x = builder.param::<f32>();
    // f32 is a scalar; it has no fields
    let _: Sym<'_, f32> = x.field(0);
}

// [compute::kernel::Builder.1]
#[test]
#[should_panic]
fn builder_intrinsic_wrong_input_count_panics() {
    let builder = Builder::new();
    let x = builder.param::<f32>();
    // Abs takes 1 input; 2 provided
    let _ = builder.intrinsic::<f32>(Intrinsic::Abs, &[x.value(), x.value()]);
}

// [compute::kernel::Builder.1]
#[test]
#[should_panic]
fn builder_intrinsic_pair_wrong_input_count_panics() {
    let builder = Builder::new();
    let x = builder.param::<u32>();
    // CheckedAdd requires exactly 2 inputs; 3 provided
    let _ = builder
        .intrinsic_pair::<bool, u32>(Intrinsic::CheckedAdd, &[x.value(), x.value(), x.value()]);
}

// [compute::kernel::Builder::branch.1]
#[test]
fn builder_branch_adds_if_step_with_two_functions() {
    let builder = Builder::new();
    let cond = builder.param::<bool>();
    let a = builder.param::<f32>();
    let result = builder.branch(cond, || a, || a);
    let f = builder.finish("test", result);
    let if_step = f.steps.iter().find(|s| s.op == Op::If);
    assert!(if_step.is_some());
    assert_eq!(if_step.unwrap().functions.len(), 2);
}

// [compute::kernel::Builder::branch.1]
#[test]
fn builder_branch_calls_closures_once_each() {
    use std::cell::Cell;
    let then_count = Cell::new(0u32);
    let otherwise_count = Cell::new(0u32);
    let builder = Builder::new();
    let cond = builder.param::<bool>();
    let a = builder.param::<f32>();
    let result = builder.branch(
        cond,
        || {
            then_count.set(then_count.get() + 1);
            a
        },
        || {
            otherwise_count.set(otherwise_count.get() + 1);
            a
        },
    );
    let _ = builder.finish("test", result);
    assert_eq!(then_count.get(), 1);
    assert_eq!(otherwise_count.get(), 1);
}

// [compute::kernel::Builder::repeat.1]
#[test]
fn builder_repeat_adds_loop_step_with_one_function() {
    let builder = Builder::new();
    let count = builder.param::<u32>();
    let initial = builder.param::<f32>();
    let result = builder.repeat(count, initial, |_iter, v| v);
    let f = builder.finish("test", result);
    let loop_step = f.steps.iter().find(|s| s.op == Op::Loop);
    assert!(loop_step.is_some());
    assert_eq!(loop_step.unwrap().functions.len(), 1);
}

// [compute::kernel::Builder::repeat.1]
#[test]
fn builder_repeat_body_called_once() {
    use std::cell::Cell;
    let call_count = Cell::new(0u32);
    let builder = Builder::new();
    let count = builder.param::<u32>();
    let initial = builder.param::<f32>();
    let result = builder.repeat(count, initial, |_iter, v| {
        call_count.set(call_count.get() + 1);
        v
    });
    let _ = builder.finish("test", result);
    assert_eq!(call_count.get(), 1);
}

// [compute::kernel::Builder.2]
#[test]
fn builder_branch_captures_outer_value_as_input() {
    let builder = Builder::new();
    let cond = builder.param::<bool>();
    let outer = builder.param::<f32>();
    let result = builder.branch(cond, || outer, || outer);
    let f = builder.finish("test", result);
    let if_step = f.steps.iter().find(|s| s.op == Op::If).unwrap();
    assert!(if_step.inputs.contains(&outer.value()));
}

// [compute::kernel::Builder.2]
#[test]
fn builder_branch_outer_value_becomes_inner_param() {
    let builder = Builder::new();
    let cond = builder.param::<bool>();
    let outer = builder.param::<f32>();
    let result = builder.branch(cond, || outer, || outer);
    let f = builder.finish("test", result);
    let if_step = f.steps.iter().find(|s| s.op == Op::If).unwrap();
    for func in &if_step.functions {
        assert!(
            func.params.iter().any(|p| *p == Type::Element(f32::LAYOUT)),
            "inner function should have captured outer value as parameter"
        );
    }
}

// [compute::kernel::Builder.2]
#[test]
fn builder_repeat_captures_outer_value_as_input() {
    let builder = Builder::new();
    let count = builder.param::<u32>();
    let outer = builder.param::<f32>();
    let initial = builder.param::<f32>();
    let result = builder.repeat(count, initial, |_iter, _v| outer);
    let f = builder.finish("test", result);
    let loop_step = f.steps.iter().find(|s| s.op == Op::Loop).unwrap();
    assert!(loop_step.inputs.contains(&outer.value()));
}

// [compute::kernel::Sym::value.1]
#[test]
fn sym_value_returns_correct_value_id() {
    let builder = Builder::new();
    let p0 = builder.param::<f32>();
    let p1 = builder.param::<f32>();
    assert_eq!(p0.value(), ValueId(0));
    assert_eq!(p1.value(), ValueId(1));
    assert_ne!(p0.value(), p1.value());
}

// [compute::kernel::Sym::builder.1]
#[test]
fn sym_builder_returns_same_builder() {
    let builder = Builder::new();
    let p = builder.param::<f32>();
    assert!(std::ptr::eq(
        p.builder() as *const Builder,
        &builder as *const Builder
    ));
}

// [compute::kernel::Builder.3]
#[test]
fn builder_all_steps_in_root_region() {
    let builder = Builder::new();
    let a = builder.param::<f32>();
    let b = builder.param::<f32>();
    let cond = builder.literal(true);
    let _ = builder.literal(1.0f32);
    let _ = builder.select(cond, a, b);
    let f = builder.finish("test", a);
    for step in &f.steps {
        assert_eq!(
            step.region,
            Function::ROOT,
            "step {:?} not in ROOT region",
            step.op
        );
    }
}

// [compute::kernel::Sym.1]
#[test]
#[should_panic]
fn sym_different_builders_panics() {
    let builder1 = Builder::new();
    let builder2 = Builder::new();
    let cond = builder1.param::<bool>();
    let a = builder1.param::<f32>();
    let b = builder2.param::<f32>();
    // b belongs to builder2; select belongs to builder1
    let _ = builder1.select(cond, a, b);
}

// [compute::kernel::Sym.2]
#[test]
#[should_panic]
fn sym_inner_scope_value_after_return_panics() {
    let builder = Builder::new();
    let cond = builder.param::<bool>();
    let outer = builder.param::<f32>();
    let mut saved_inner: Option<Sym<'_, f32>> = None;
    let _result = builder.branch(
        cond,
        || {
            let inner = builder.literal(1.0f32);
            saved_inner = Some(inner);
            outer
        },
        || outer,
    );
    // Use the inner value after its scope has returned
    let inner = saved_inner.unwrap();
    let _ = builder.finish("test", inner);
}

// [compute::kernel::SymOption::new.1]
#[test]
fn sym_option_new_stores_both_values() {
    let builder = Builder::new();
    let some = builder.param::<bool>();
    let val = builder.param::<f32>();
    let opt = SymOption::new(some, val);
    assert_eq!(opt.is_some().value(), some.value());
    assert_eq!(opt.unchecked().value(), val.value());
}

// [compute::kernel::SymOption::is_some.1]
#[test]
fn sym_option_is_some_returns_bool_sym() {
    let builder = Builder::new();
    let some = builder.param::<bool>();
    let val = builder.param::<f32>();
    let opt = SymOption::new(some, val);
    assert_eq!(opt.is_some().value(), some.value());
}

// [compute::kernel::SymOption::is_none.1]
#[test]
fn sym_option_is_none_adds_not_step() {
    let builder = Builder::new();
    let some = builder.param::<bool>();
    let val = builder.param::<f32>();
    let opt = SymOption::new(some, val);
    let is_none = opt.is_none();
    let f = builder.finish("test", is_none);
    let not_step = f.steps.iter().find(|s| s.op == Op::Unary(UnaryOp::Not));
    assert!(not_step.is_some());
    assert_eq!(not_step.unwrap().inputs, vec![some.value()]);
}

// [compute::kernel::SymOption::unwrap_or.1]
#[test]
fn sym_option_unwrap_or_adds_select_step() {
    let builder = Builder::new();
    let some = builder.param::<bool>();
    let val = builder.param::<f32>();
    let opt = SymOption::new(some, val);
    let fallback = builder.literal(0.0f32);
    let result = opt.unwrap_or(fallback);
    let f = builder.finish("test", result);
    let sel = f.steps.iter().find(|s| s.op == Op::Select);
    assert!(sel.is_some());
    let sel = sel.unwrap();
    // condition=some, value_when_true=val, value_when_false=fallback
    assert_eq!(sel.inputs[0], some.value());
    assert_eq!(sel.inputs[1], val.value());
    assert_eq!(sel.inputs[2], fallback.value());
}

// [compute::kernel::SymOption::unchecked.1]
#[test]
fn sym_option_unchecked_returns_value_no_step() {
    let builder = Builder::new();
    let some = builder.param::<bool>();
    let val = builder.param::<f32>();
    let opt = SymOption::new(some, val);
    let result = opt.unchecked();
    // Returns the value sym unchanged
    assert_eq!(result.value(), val.value());
    // No step added — only the two params exist
    let f = builder.finish("test", result);
    assert_eq!(f.steps.len(), 0);
}

// [compute::kernel::Operand::sym.1]
#[test]
fn operand_sym_symbolic_identity() {
    let builder = Builder::new();
    let p = builder.param::<f32>();
    let result = p.sym(&builder);
    assert_eq!(result.value(), p.value());
}

// [compute::kernel::Operand::sym.1]
#[test]
fn operand_sym_host_becomes_constant() {
    let builder = Builder::new();
    let result = (42.0f32).sym(&builder);
    let f = builder.finish("test", result);
    // Builder::constant() for a scalar adds exactly one Op::Literal step
    assert_eq!(f.steps.len(), 1);
    assert!(matches!(f.steps[0].op, Op::Literal(Literal::Float(_))));
}

// [compute::kernel::Builder::finish.1]
#[test]
fn builder_finish_returns_named_function_with_result() {
    let builder = Builder::new();
    let p = builder.param::<f32>();
    let f = builder.finish("my_kernel", p);
    assert_eq!(f.name, "my_kernel");
    assert_eq!(f.results.len(), 1);
    assert_eq!(f.results[0], p.value());
}

// [compute::kernel::Builder::finish.1]
#[test]
fn builder_finish_includes_all_params_and_steps() {
    let builder = Builder::new();
    let _ = builder.param::<f32>();
    let _ = builder.param::<f32>();
    let lit = builder.literal(1.0f32);
    let f = builder.finish("test", lit);
    assert_eq!(f.params.len(), 2);
    assert_eq!(f.steps.len(), 1);
}
