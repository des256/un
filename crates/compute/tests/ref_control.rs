use compute::{
    Element, Graph, Shape,
    cpu::Reference,
    ir::{Op, Type},
    kernel::{Builder, Kernel, Sym},
};

/// Build a 1-element graph, map `kernel` over it, feed `input`, and return
/// the single output element.
fn run_kernel<In, Out, K>(input: In, kernel: &K) -> Out
where
    In: Element,
    Out: Element,
    K: Kernel<In = In, Out = Out>,
{
    let g = Graph::new();
    let buf = g.input::<In>(Shape::fixed(&[1]));
    let out = buf.map(kernel);
    let mut exec = Reference::new(&g);
    exec.feed(&buf, &[input]).unwrap();
    exec.read(&out).unwrap().into_iter().next().unwrap()
}

// ─── Op::If — IR structure (element context via Builder::branch) ──────────────

// [compute::ir::Op::If.1]
#[test]
fn op_if_inputs_are_bool_then_values() {
    let builder = Builder::new();
    let cond = builder.param::<bool>();
    let val = builder.param::<f32>();
    let result = builder.branch(cond, || val, || val);
    let f = builder.finish("test", result);
    let if_step = f.steps.iter().find(|s| s.op == Op::If).unwrap();
    // The bool condition must be the first input.
    assert_eq!(if_step.inputs[0], cond.value());
    // The captured value is also an input ("any number of values").
    assert!(if_step.inputs.contains(&val.value()));
}

// [compute::ir::Op::If.1]
#[test]
fn op_if_owns_exactly_two_functions() {
    let builder = Builder::new();
    let cond = builder.param::<bool>();
    let a = builder.param::<i32>();
    let result = builder.branch(cond, || a, || a);
    let f = builder.finish("test", result);
    let if_step = f.steps.iter().find(|s| s.op == Op::If).unwrap();
    assert_eq!(if_step.functions.len(), 2);
}

// [compute::ir::Op::If.1]
#[test]
fn op_if_function_parameters_are_the_captured_values() {
    let builder = Builder::new();
    let cond = builder.param::<bool>();
    let a = builder.param::<f32>();
    let b = builder.param::<f32>();
    let result = builder.branch(cond, || a, || b);
    let f = builder.finish("test", result);
    let if_step = f.steps.iter().find(|s| s.op == Op::If).unwrap();
    // Both inner functions must have f32 parameters for the captured values.
    assert!(
        if_step.functions[0]
            .params
            .contains(&Type::Element(f32::LAYOUT))
    );
    assert!(
        if_step.functions[1]
            .params
            .contains(&Type::Element(f32::LAYOUT))
    );
}

// [compute::ir::Op::If.1]
#[test]
fn op_if_function_results_have_same_types() {
    let builder = Builder::new();
    let cond = builder.param::<bool>();
    let a = builder.param::<i64>();
    let b = builder.param::<i64>();
    let result = builder.branch(cond, || a, || b);
    let f = builder.finish("test", result);
    let if_step = f.steps.iter().find(|s| s.op == Op::If).unwrap();
    // Both functions must have the same number of results.
    assert_eq!(
        if_step.functions[0].results.len(),
        if_step.functions[1].results.len()
    );
    // The type of the first result must match between the two functions.
    let result0 = if_step.functions[0].results[0];
    let type0 = if_step.functions[0].value_type(result0).unwrap();
    let result1 = if_step.functions[1].results[0];
    let type1 = if_step.functions[1].value_type(result1).unwrap();
    assert_eq!(type0, type1);
}

// ─── Op::If — execution (element context) ────────────────────────────────────

// [compute::ir::Op::If.1]
#[test]
fn op_if_true_selects_first_function_result_element() {
    struct IfK;
    impl Kernel for IfK {
        type In = bool;
        type Out = i32;
        const NAME: &'static str = "if_true_elem";
        fn call(&self, c: bool) -> i32 {
            if c { 10 } else { 20 }
        }
        fn build<'k>(&self, b: &'k Builder, c: Sym<'k, bool>) -> Sym<'k, i32> {
            b.branch(c, || b.literal(10i32), || b.literal(20i32))
        }
    }
    assert_eq!(run_kernel(true, &IfK), 10i32);
}

// [compute::ir::Op::If.1]
#[test]
fn op_if_false_selects_second_function_result_element() {
    struct IfK;
    impl Kernel for IfK {
        type In = bool;
        type Out = i32;
        const NAME: &'static str = "if_false_elem";
        fn call(&self, c: bool) -> i32 {
            if c { 10 } else { 20 }
        }
        fn build<'k>(&self, b: &'k Builder, c: Sym<'k, bool>) -> Sym<'k, i32> {
            b.branch(c, || b.literal(10i32), || b.literal(20i32))
        }
    }
    assert_eq!(run_kernel(false, &IfK), 20i32);
}

// ─── Op::If — tensor context (Graph::branch) ─────────────────────────────────

// [compute::ir::Op::If.1] [compute::ir::Op.1]
#[test]
fn op_if_tensor_step_is_op_if_with_two_functions() {
    let g = Graph::new();
    let cond = g.input::<bool>(Shape::fixed(&[]));
    let a = g.input::<f32>(Shape::fixed(&[4]));
    let b = g.input::<f32>(Shape::fixed(&[4]));
    let result = g.branch(&cond, || a.clone(), || b.clone()).unwrap();
    let f = g.finish("test", &[result.value()]);
    let if_step = f.steps.iter().find(|s| s.op == Op::If).unwrap();
    // The bool condition must be the first input.
    assert_eq!(if_step.inputs[0], cond.value());
    // Exactly two owned functions.
    assert_eq!(if_step.functions.len(), 2);
}

// [compute::ir::Op::If.1] [compute::ir::Op.1]
#[test]
fn op_if_tensor_true_branch_returns_first_function_result() {
    let g = Graph::new();
    let cond = g.input::<bool>(Shape::fixed(&[]));
    let a = g.input::<f32>(Shape::fixed(&[3]));
    let b = g.input::<f32>(Shape::fixed(&[3]));
    let result = g.branch(&cond, || a.clone(), || b.clone()).unwrap();
    let mut exec = Reference::new(&g);
    exec.feed(&cond, &[true]).unwrap();
    exec.feed(&a, &[1.0f32, 2.0, 3.0]).unwrap();
    exec.feed(&b, &[4.0f32, 5.0, 6.0]).unwrap();
    let out: Vec<f32> = exec.read(&result).unwrap();
    assert_eq!(out, vec![1.0f32, 2.0, 3.0]);
}

// [compute::ir::Op::If.1] [compute::ir::Op.1]
#[test]
fn op_if_tensor_false_branch_returns_second_function_result() {
    let g = Graph::new();
    let cond = g.input::<bool>(Shape::fixed(&[]));
    let a = g.input::<f32>(Shape::fixed(&[3]));
    let b = g.input::<f32>(Shape::fixed(&[3]));
    let result = g.branch(&cond, || a.clone(), || b.clone()).unwrap();
    let mut exec = Reference::new(&g);
    exec.feed(&cond, &[false]).unwrap();
    exec.feed(&a, &[1.0f32, 2.0, 3.0]).unwrap();
    exec.feed(&b, &[4.0f32, 5.0, 6.0]).unwrap();
    let out: Vec<f32> = exec.read(&result).unwrap();
    assert_eq!(out, vec![4.0f32, 5.0, 6.0]);
}

// ─── Op::Loop — IR structure (element context via Builder::repeat) ────────────

// [compute::ir::Op::Loop.1]
#[test]
fn op_loop_inputs_are_u32_count_then_carried() {
    let builder = Builder::new();
    let count = builder.param::<u32>();
    let initial = builder.param::<f32>();
    let result = builder.repeat(count, initial, |_iter, v| v);
    let f = builder.finish("test", result);
    let loop_step = f.steps.iter().find(|s| s.op == Op::Loop).unwrap();
    // The u32 count must be the first input.
    assert_eq!(loop_step.inputs[0], count.value());
    // The carried value is also an input.
    assert!(loop_step.inputs.contains(&initial.value()));
}

// [compute::ir::Op::Loop.1]
#[test]
fn op_loop_owns_exactly_one_function() {
    let builder = Builder::new();
    let count = builder.param::<u32>();
    let initial = builder.param::<f32>();
    let result = builder.repeat(count, initial, |_iter, v| v);
    let f = builder.finish("test", result);
    let loop_step = f.steps.iter().find(|s| s.op == Op::Loop).unwrap();
    assert_eq!(loop_step.functions.len(), 1);
}

// [compute::ir::Op::Loop.1]
#[test]
fn op_loop_function_first_param_is_u32_iteration_number() {
    let builder = Builder::new();
    let count = builder.param::<u32>();
    let initial = builder.param::<f32>();
    let result = builder.repeat(count, initial, |_iter, v| v);
    let f = builder.finish("test", result);
    let loop_step = f.steps.iter().find(|s| s.op == Op::Loop).unwrap();
    let loop_fn = &loop_step.functions[0];
    // The first parameter of the owned function must be u32 (iteration number).
    assert_eq!(loop_fn.params[0], Type::Element(u32::LAYOUT));
}

// [compute::ir::Op::Loop.1]
#[test]
fn op_loop_function_params_include_carried_type() {
    let builder = Builder::new();
    let count = builder.param::<u32>();
    let initial = builder.param::<i64>();
    let result = builder.repeat(count, initial, |_iter, v| v);
    let f = builder.finish("test", result);
    let loop_step = f.steps.iter().find(|s| s.op == Op::Loop).unwrap();
    let loop_fn = &loop_step.functions[0];
    // The function must have a parameter for the carried i64 value.
    assert!(loop_fn.params.contains(&Type::Element(i64::LAYOUT)));
}

// [compute::ir::Op::Loop.1]
#[test]
fn op_loop_function_first_result_is_bool() {
    let builder = Builder::new();
    let count = builder.param::<u32>();
    let initial = builder.param::<f32>();
    let result = builder.repeat(count, initial, |_iter, v| v);
    let f = builder.finish("test", result);
    let loop_step = f.steps.iter().find(|s| s.op == Op::Loop).unwrap();
    let loop_fn = &loop_step.functions[0];
    // Results: at minimum [bool, carried].
    assert!(loop_fn.results.len() >= 2);
    let first_type = loop_fn.value_type(loop_fn.results[0]).unwrap();
    assert_eq!(first_type, Type::Element(bool::LAYOUT));
}

// [compute::ir::Op::Loop.1]
#[test]
fn op_loop_function_results_include_carried_type() {
    let builder = Builder::new();
    let count = builder.param::<u32>();
    let initial = builder.param::<f32>();
    let result = builder.repeat(count, initial, |_iter, v| v);
    let f = builder.finish("test", result);
    let loop_step = f.steps.iter().find(|s| s.op == Op::Loop).unwrap();
    let loop_fn = &loop_step.functions[0];
    assert!(loop_fn.results.len() >= 2);
    // The second result must be the carried f32.
    let second_type = loop_fn.value_type(loop_fn.results[1]).unwrap();
    assert_eq!(second_type, Type::Element(f32::LAYOUT));
}

// ─── Op::Loop — execution (element context) ──────────────────────────────────

// [compute::ir::Op::Loop.2]
#[test]
fn op_loop_count_zero_returns_initial_value_element() {
    // When count=0 the loop must return the initial value without running.
    // Initial is hard-coded to 7; count comes from the kernel input.
    struct InitK;
    impl Kernel for InitK {
        type In = u32;
        type Out = u32;
        const NAME: &'static str = "init_k";
        fn call(&self, count: u32) -> u32 {
            let mut acc = 7u32;
            for _ in 0..count {
                acc = acc.wrapping_add(1);
            }
            acc
        }
        fn build<'k>(&self, b: &'k Builder, count: Sym<'k, u32>) -> Sym<'k, u32> {
            let initial = b.literal(7u32);
            b.repeat(count, initial, |_iter, acc| acc + b.literal(1u32))
        }
    }
    // count=0 → no iterations → result = 7 (initial)
    assert_eq!(run_kernel(0u32, &InitK), 7u32);
    // count=3 → 3 additions of 1 → result = 10
    assert_eq!(run_kernel(3u32, &InitK), 10u32);
}

// [compute::ir::Op::Loop.2]
#[test]
fn op_loop_iteration_numbers_are_0_1_2_sequential() {
    // Each iteration adds its iteration index to the accumulator.
    // Sum after n iterations = 0+1+…+(n−1) = n*(n−1)/2.
    struct SumIterK;
    impl Kernel for SumIterK {
        type In = u32;
        type Out = u32;
        const NAME: &'static str = "sum_iter_k";
        fn call(&self, count: u32) -> u32 {
            (0..count).sum::<u32>()
        }
        fn build<'k>(&self, b: &'k Builder, count: Sym<'k, u32>) -> Sym<'k, u32> {
            let initial = b.literal(0u32);
            b.repeat(count, initial, |iter, acc| acc + iter)
        }
    }
    assert_eq!(run_kernel(0u32, &SumIterK), 0u32); // no iterations
    assert_eq!(run_kernel(1u32, &SumIterK), 0u32); // iter[0]=0
    assert_eq!(run_kernel(4u32, &SumIterK), 6u32); // 0+1+2+3=6
    assert_eq!(run_kernel(5u32, &SumIterK), 10u32); // 0+1+2+3+4=10
}

// [compute::ir::Op::Loop.2]
#[test]
fn op_loop_each_iteration_receives_carried_value_from_previous() {
    // acc doubles each iteration: after n iterations acc = 1 * 2^n.
    struct DoubleAccK;
    impl Kernel for DoubleAccK {
        type In = u32;
        type Out = u32;
        const NAME: &'static str = "double_acc_k";
        fn call(&self, count: u32) -> u32 {
            let mut acc = 1u32;
            for _ in 0..count {
                acc *= 2;
            }
            acc
        }
        fn build<'k>(&self, b: &'k Builder, count: Sym<'k, u32>) -> Sym<'k, u32> {
            let initial = b.literal(1u32);
            b.repeat(count, initial, |_iter, acc| acc + acc)
        }
    }
    assert_eq!(run_kernel(0u32, &DoubleAccK), 1u32); // 1 * 2^0 = 1
    assert_eq!(run_kernel(1u32, &DoubleAccK), 2u32); // 1 * 2^1 = 2
    assert_eq!(run_kernel(3u32, &DoubleAccK), 8u32); // 1 * 2^3 = 8
    assert_eq!(run_kernel(4u32, &DoubleAccK), 16u32); // 1 * 2^4 = 16
}

// ─── Op::Loop — tensor context (Graph::repeat) ───────────────────────────────

// [compute::ir::Op::Loop.1] [compute::ir::Op.1]
#[test]
fn op_loop_tensor_step_has_u32_count_input_and_one_function() {
    let g = Graph::new();
    let count = g.input::<u32>(Shape::fixed(&[]));
    let initial = g.input::<f32>(Shape::fixed(&[4]));
    let result = g.repeat(&count, &initial, |_i, c| c.clone()).unwrap();
    let f = g.finish("test", &[result.value()]);
    let loop_step = f.steps.iter().find(|s| s.op == Op::Loop).unwrap();
    // First input is the u32 count (rank-0 tensor).
    assert_eq!(loop_step.inputs[0], count.value());
    assert_eq!(loop_step.functions.len(), 1);
}

// [compute::ir::Op::Loop.2] [compute::ir::Op.1]
#[test]
fn op_loop_tensor_count_zero_returns_initial_tensor() {
    // When count=0 the loop must return the initial tensor without running.
    let g = Graph::new();
    let count = g.input::<u32>(Shape::fixed(&[]));
    let initial = g.input::<f32>(Shape::fixed(&[3]));
    let result = g.repeat(&count, &initial, |_i, c| c.clone()).unwrap();
    let mut exec = Reference::new(&g);
    exec.feed(&count, &[0u32]).unwrap();
    exec.feed(&initial, &[1.0f32, 2.0, 3.0]).unwrap();
    let out: Vec<f32> = exec.read(&result).unwrap();
    assert_eq!(out, vec![1.0f32, 2.0, 3.0]);
}

// [compute::ir::Op::Loop.2] [compute::ir::Op.1]
#[test]
fn op_loop_tensor_runs_exactly_count_times() {
    // Doubles each element once per iteration. After n doublings v * 2^n.
    struct DoubleK;
    impl Kernel for DoubleK {
        type In = f32;
        type Out = f32;
        const NAME: &'static str = "double_f32_k";
        fn call(&self, x: f32) -> f32 {
            x + x
        }
        fn build<'k>(&self, _b: &'k Builder, x: Sym<'k, f32>) -> Sym<'k, f32> {
            x + x
        }
    }
    let g = Graph::new();
    let count = g.input::<u32>(Shape::fixed(&[]));
    let initial = g.input::<f32>(Shape::fixed(&[2]));
    let result = g.repeat(&count, &initial, |_i, c| c.map(&DoubleK)).unwrap();
    let mut exec = Reference::new(&g);
    exec.feed(&count, &[3u32]).unwrap();
    exec.feed(&initial, &[1.0f32, 2.0]).unwrap();
    let out: Vec<f32> = exec.read(&result).unwrap();
    // 1.0 * 2^3 = 8.0, 2.0 * 2^3 = 16.0
    assert_eq!(out, vec![8.0f32, 16.0]);
}
