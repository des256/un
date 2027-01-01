use std::{cell::RefCell, rc::Rc};

use compute::{
    Buffer, Dim, Element, Error, Graph, Shape,
    ir::{Conv, Literal, Op, Type, ValueId},
    kernel::{Builder, Kernel, Sym},
};

// Minimal identity kernel used throughout these tests.
struct IdentityF32;

impl Kernel for IdentityF32 {
    type In = f32;
    type Out = f32;
    const NAME: &'static str = "identity_f32";
    fn call(&self, x: f32) -> f32 {
        x
    }
    fn build<'k>(&self, _b: &'k Builder, x: Sym<'k, f32>) -> Sym<'k, f32> {
        x
    }
}

// [compute::Buffer::value.1]
#[test]
fn buffer_value_returns_parameter_value_ids() {
    let g = Graph::new();
    let b0 = g.input::<f32>(Shape::fixed(&[3]));
    let b1 = g.input::<f32>(Shape::fixed(&[4]));
    // Parameters are numbered from 0 in the order added.
    assert_eq!(b0.value(), ValueId(0));
    assert_eq!(b1.value(), ValueId(1));
}

// [compute::Buffer::value.1]
#[test]
fn buffer_value_returns_step_output_value_id() {
    let g = Graph::new();
    // No parameters; the constant step's single output is ValueId(0).
    let buf = g.constant::<f32>(&[2], &[1.0f32, 2.0f32]).unwrap();
    assert_eq!(buf.value(), ValueId(0));
}

// [compute::Buffer::shape.1]
#[test]
fn buffer_shape_matches_input_shape() {
    let g = Graph::new();
    let shape = Shape::fixed(&[3, 4]);
    let buf = g.input::<f32>(shape.clone());
    assert_eq!(buf.shape(), shape);
}

// [compute::Buffer::shape.1]
#[test]
fn buffer_shape_rank0_input() {
    let g = Graph::new();
    let buf = g.input::<bool>(Shape::fixed(&[]));
    assert_eq!(buf.shape().rank(), 0);
}

// [compute::Buffer::map.1]
#[test]
fn buffer_map_adds_op_map_with_kernel_function() {
    let g = Graph::new();
    let input = g.input::<f32>(Shape::fixed(&[4]));
    let output = input.map(&IdentityF32);
    let f = g.finish("f", &[output.value()]);

    // Exactly one step added.
    assert_eq!(f.steps.len(), 1);
    assert!(matches!(f.steps[0].op, Op::Map));
    // Op::Map owns exactly one function (the kernel function).
    assert_eq!(f.steps[0].functions.len(), 1);

    let kfn = &f.steps[0].functions[0];
    // The function's name equals K::NAME.
    assert_eq!(kfn.name, IdentityF32::NAME);
    // The function has one parameter of type K::In.
    assert_eq!(kfn.params.len(), 1);
    assert_eq!(kfn.params[0], Type::Element(f32::LAYOUT));
}

// [compute::Buffer::map.1]
#[test]
fn buffer_map_returns_buffer_of_output() {
    let g = Graph::new();
    let input = g.input::<f32>(Shape::fixed(&[4])); // param ValueId(0)
    let output = input.map(&IdentityF32);
    // map step has one output; it follows the one parameter → ValueId(1).
    assert_eq!(output.value(), ValueId(1));
}

// [compute::Buffer::conv.1]
#[test]
fn buffer_conv_adds_op_conv_step() {
    let g = Graph::new();
    let input = g.input::<f32>(Shape::fixed(&[5]));
    let weights = g.input::<f32>(Shape::fixed(&[3]));
    let result = input
        .conv(
            &weights,
            Conv {
                stride: vec![1],
                padding: vec![0],
            },
        )
        .unwrap();
    let f = g.finish("f", &[result.value()]);
    assert_eq!(f.steps.len(), 1);
    assert!(matches!(f.steps[0].op, Op::Conv(_)));
}

// [compute::Buffer::conv.1]
#[test]
fn buffer_conv_step_uses_self_then_weights_as_inputs() {
    let g = Graph::new();
    let input = g.input::<f32>(Shape::fixed(&[5])); // ValueId(0)
    let weights = g.input::<f32>(Shape::fixed(&[3])); // ValueId(1)
    let result = input
        .conv(
            &weights,
            Conv {
                stride: vec![1],
                padding: vec![0],
            },
        )
        .unwrap();
    let f = g.finish("f", &[result.value()]);
    let step = &f.steps[0];
    assert_eq!(step.inputs.len(), 2);
    assert_eq!(step.inputs[0], input.value());
    assert_eq!(step.inputs[1], weights.value());
}

// [compute::Buffer::conv.2]
#[test]
fn buffer_conv_foreign_weights_returns_foreign_buffer() {
    let g1 = Graph::new();
    let g2 = Graph::new();
    let input = g1.input::<f32>(Shape::fixed(&[5]));
    let weights = g2.input::<f32>(Shape::fixed(&[3]));
    let result = input.conv(
        &weights,
        Conv {
            stride: vec![1],
            padding: vec![0],
        },
    );
    assert!(matches!(result, Err(Error::ForeignBuffer)));
}

// [compute::Buffer::conv.3]
#[test]
fn buffer_conv_weight_rank_mismatch_returns_shape_mismatch() {
    let g = Graph::new();
    let input = g.input::<f32>(Shape::fixed(&[5, 5])); // rank 2
    let weights = g.input::<f32>(Shape::fixed(&[3])); // rank 1 ≠ rank of input
    let result = input.conv(
        &weights,
        Conv {
            stride: vec![1, 1],
            padding: vec![0, 0],
        },
    );
    assert!(matches!(result, Err(Error::ShapeMismatch { .. })));
}

// [compute::Buffer::conv.3]
#[test]
fn buffer_conv_stride_rank_mismatch_returns_shape_mismatch() {
    let g = Graph::new();
    let input = g.input::<f32>(Shape::fixed(&[5, 5]));
    let weights = g.input::<f32>(Shape::fixed(&[3, 3]));
    // stride has length 1, but rank of input is 2.
    let result = input.conv(
        &weights,
        Conv {
            stride: vec![1],
            padding: vec![0, 0],
        },
    );
    assert!(matches!(result, Err(Error::ShapeMismatch { .. })));
}

// [compute::Buffer::conv.3]
#[test]
fn buffer_conv_padding_rank_mismatch_returns_shape_mismatch() {
    let g = Graph::new();
    let input = g.input::<f32>(Shape::fixed(&[5, 5]));
    let weights = g.input::<f32>(Shape::fixed(&[3, 3]));
    // padding has length 1, but rank of input is 2.
    let result = input.conv(
        &weights,
        Conv {
            stride: vec![1, 1],
            padding: vec![0],
        },
    );
    assert!(matches!(result, Err(Error::ShapeMismatch { .. })));
}

// [compute::Buffer::conv.3]
#[test]
fn buffer_conv_dim_bounds_none_returns_shape_mismatch() {
    let g = Graph::new();
    // n ∈ [1, 5]; kernel size 4 → result dim = n − 3; at n=1 this is negative,
    // so Dim::bounds() returns None and conv must return ShapeMismatch.
    let n = g.size("n", 1, 5);
    let input = g.input::<f32>(Shape(vec![n]));
    let weights = g.input::<f32>(Shape::fixed(&[4]));
    let result = input.conv(
        &weights,
        Conv {
            stride: vec![1],
            padding: vec![0],
        },
    );
    assert!(matches!(result, Err(Error::ShapeMismatch { .. })));
}

// [compute::Buffer::conv.4]
#[test]
fn buffer_conv_result_dim_formula_1d() {
    let g = Graph::new();
    let input = g.input::<f32>(Shape::fixed(&[10]));
    let weights = g.input::<f32>(Shape::fixed(&[3]));
    // (10 + 2*1 − 3) / 2 + 1 = 9/2 + 1 = 4 + 1 = 5
    let result = input
        .conv(
            &weights,
            Conv {
                stride: vec![2],
                padding: vec![1],
            },
        )
        .unwrap();
    let shape = result.shape();
    assert_eq!(shape.rank(), 1);
    assert_eq!(shape.0[0].value(|_| None), Some(5));
}

// [compute::Buffer::conv.4]
#[test]
fn buffer_conv_result_dim_formula_2d() {
    let g = Graph::new();
    let input = g.input::<f32>(Shape::fixed(&[6, 8]));
    let weights = g.input::<f32>(Shape::fixed(&[3, 5]));
    // dim 0: (6 + 2*0 − 3) / 1 + 1 = 3 + 1 = 4
    // dim 1: (8 + 2*1 − 5) / 2 + 1 = 5/2 + 1 = 2 + 1 = 3
    let result = input
        .conv(
            &weights,
            Conv {
                stride: vec![1, 2],
                padding: vec![0, 1],
            },
        )
        .unwrap();
    let shape = result.shape();
    assert_eq!(shape.rank(), 2);
    assert_eq!(shape.0[0].value(|_| None), Some(4));
    assert_eq!(shape.0[1].value(|_| None), Some(3));
}

// [compute::Graph::branch.1]
#[test]
fn graph_branch_calls_each_closure_exactly_once() {
    let g = Graph::new();
    let cond = g.input::<bool>(Shape::fixed(&[]));
    let a = g.input::<f32>(Shape::fixed(&[4]));
    let b = g.input::<f32>(Shape::fixed(&[4]));
    let mut then_count = 0u32;
    let mut otherwise_count = 0u32;
    let _r = g.branch(
        &cond,
        || {
            then_count += 1;
            a.clone()
        },
        || {
            otherwise_count += 1;
            b.clone()
        },
    );
    assert_eq!(then_count, 1);
    assert_eq!(otherwise_count, 1);
}

// [compute::Graph::branch.1]
#[test]
fn graph_branch_adds_op_if_step_with_two_owned_functions() {
    let g = Graph::new();
    let cond = g.input::<bool>(Shape::fixed(&[]));
    let a = g.input::<f32>(Shape::fixed(&[4]));
    let b = g.input::<f32>(Shape::fixed(&[4]));
    let result = g.branch(&cond, || a.clone(), || b.clone()).unwrap();
    let f = g.finish("f", &[result.value()]);
    let if_step = f.steps.iter().find(|s| matches!(s.op, Op::If));
    assert!(if_step.is_some(), "expected an Op::If step");
    assert_eq!(if_step.unwrap().functions.len(), 2);
}

// [compute::Graph::branch.2]
#[test]
fn graph_branch_condition_nonzero_rank_returns_shape_mismatch() {
    let g = Graph::new();
    let cond = g.input::<bool>(Shape::fixed(&[2])); // rank 1, not 0
    let a = g.input::<f32>(Shape::fixed(&[4]));
    let b = g.input::<f32>(Shape::fixed(&[4]));
    let result = g.branch(&cond, || a.clone(), || b.clone());
    assert!(matches!(result, Err(Error::ShapeMismatch { .. })));
}

// [compute::Graph::branch.2]
#[test]
fn graph_branch_then_otherwise_shape_mismatch_returns_error() {
    let g = Graph::new();
    let cond = g.input::<bool>(Shape::fixed(&[]));
    let a = g.input::<f32>(Shape::fixed(&[4]));
    let b = g.input::<f32>(Shape::fixed(&[3])); // different shape
    let result = g.branch(&cond, || a.clone(), || b.clone());
    assert!(matches!(result, Err(Error::ShapeMismatch { .. })));
}

// [compute::Graph::repeat.1]
#[test]
fn graph_repeat_calls_body_exactly_once() {
    let g = Graph::new();
    let count = g.input::<u32>(Shape::fixed(&[]));
    let initial = g.input::<f32>(Shape::fixed(&[4]));
    let mut calls = 0u32;
    let _r = g.repeat(&count, &initial, |_i, c| {
        calls += 1;
        c.clone()
    });
    assert_eq!(calls, 1);
}

// [compute::Graph::repeat.1]
#[test]
fn graph_repeat_adds_op_loop_step_with_one_function() {
    let g = Graph::new();
    let count = g.input::<u32>(Shape::fixed(&[]));
    let initial = g.input::<f32>(Shape::fixed(&[4]));
    let result = g.repeat(&count, &initial, |_i, c| c.clone()).unwrap();
    let f = g.finish("f", &[result.value()]);
    let loop_step = f.steps.iter().find(|s| matches!(s.op, Op::Loop));
    assert!(loop_step.is_some(), "expected an Op::Loop step");
    assert_eq!(loop_step.unwrap().functions.len(), 1);
}

// [compute::Graph::repeat.1]
#[test]
fn graph_repeat_loop_function_returns_true() {
    let g = Graph::new();
    let count = g.input::<u32>(Shape::fixed(&[]));
    let initial = g.input::<f32>(Shape::fixed(&[4]));
    let result = g.repeat(&count, &initial, |_i, c| c.clone()).unwrap();
    let f = g.finish("f", &[result.value()]);
    let loop_step = f.steps.iter().find(|s| matches!(s.op, Op::Loop)).unwrap();
    let loop_fn = &loop_step.functions[0];
    // Results: at least [bool_continuation, carried_tensor].
    assert!(
        loop_fn.results.len() >= 2,
        "loop function should have at least 2 results (bool + carried)"
    );
    // The continuation bool must always be true.
    let has_literal_true = loop_fn
        .steps
        .iter()
        .any(|s| matches!(s.op, Op::Literal(Literal::Bool(true))));
    assert!(
        has_literal_true,
        "loop function should contain Literal::Bool(true)"
    );
}

// [compute::Graph::repeat.2]
#[test]
fn graph_repeat_count_nonzero_rank_returns_shape_mismatch() {
    let g = Graph::new();
    let count = g.input::<u32>(Shape::fixed(&[3])); // rank 1, not 0
    let initial = g.input::<f32>(Shape::fixed(&[4]));
    let result = g.repeat(&count, &initial, |_i, c| c.clone());
    assert!(matches!(result, Err(Error::ShapeMismatch { .. })));
}

// [compute::Graph::repeat.2]
#[test]
fn graph_repeat_body_shape_mismatch_returns_error() {
    let g = Graph::new();
    let count = g.input::<u32>(Shape::fixed(&[]));
    let initial = g.input::<f32>(Shape::fixed(&[4]));
    let other = g.input::<f32>(Shape::fixed(&[3])); // shape differs from initial
    let result = g.repeat(&count, &initial, |_i, _c| other.clone());
    assert!(matches!(result, Err(Error::ShapeMismatch { .. })));
}

// [compute::Graph.2]
#[test]
fn graph_branch_outer_value_becomes_step_input_and_param() {
    let g = Graph::new();
    let cond = g.input::<bool>(Shape::fixed(&[]));
    // Both closures use outer values that they did not add themselves.
    let a = g.input::<f32>(Shape::fixed(&[4]));
    let b = g.input::<f32>(Shape::fixed(&[4]));
    let result = g.branch(&cond, || a.clone(), || b.clone()).unwrap();
    let f = g.finish("f", &[result.value()]);
    let if_step = f.steps.iter().find(|s| matches!(s.op, Op::If)).unwrap();
    // Both outer values must appear as inputs to Op::If.
    assert!(
        if_step.inputs.contains(&a.value()),
        "a should be an input of the Op::If step"
    );
    assert!(
        if_step.inputs.contains(&b.value()),
        "b should be an input of the Op::If step"
    );
    // Each owned function must have parameters for the captured values.
    assert!(!if_step.functions[0].params.is_empty());
    assert!(!if_step.functions[1].params.is_empty());
}

// [compute::Graph.2]
#[test]
fn graph_repeat_outer_value_becomes_step_input_and_param() {
    let g = Graph::new();
    let count = g.input::<u32>(Shape::fixed(&[]));
    let initial = g.input::<f32>(Shape::fixed(&[4]));
    // The body uses 'extra', an outer value it did not add.
    let extra = g.input::<f32>(Shape::fixed(&[4]));
    let result = g.repeat(&count, &initial, |_i, _c| extra.clone()).unwrap();
    let f = g.finish("f", &[result.value()]);
    let loop_step = f.steps.iter().find(|s| matches!(s.op, Op::Loop)).unwrap();
    // The captured outer value must appear as an input to Op::Loop.
    assert!(
        loop_step.inputs.contains(&extra.value()),
        "extra should be an input of the Op::Loop step"
    );
    // The loop function must have parameters: iter (u32), carried (f32), extra (f32) = ≥ 3.
    let loop_fn = &loop_step.functions[0];
    assert!(
        loop_fn.params.len() >= 3,
        "loop function should have params for iter, carried, and captured extra"
    );
}

// [compute::Graph::branch.3]
#[test]
fn graph_branch_foreign_condition_returns_foreign_buffer() {
    let g1 = Graph::new();
    let g2 = Graph::new();
    let cond = g1.input::<bool>(Shape::fixed(&[])); // belongs to g1
    let a = g2.input::<f32>(Shape::fixed(&[4]));
    let b = g2.input::<f32>(Shape::fixed(&[4]));
    let result = g2.branch(&cond, || a.clone(), || b.clone());
    assert!(matches!(result, Err(Error::ForeignBuffer)));
}

// [compute::Graph::branch.3]
#[test]
fn graph_repeat_foreign_count_returns_foreign_buffer() {
    let g1 = Graph::new();
    let g2 = Graph::new();
    let count = g1.input::<u32>(Shape::fixed(&[])); // belongs to g1
    let initial = g2.input::<f32>(Shape::fixed(&[4]));
    let result = g2.repeat(&count, &initial, |_i, c| c.clone());
    assert!(matches!(result, Err(Error::ForeignBuffer)));
}

// [compute::Graph::branch.3]
#[test]
fn graph_repeat_foreign_initial_returns_foreign_buffer() {
    let g1 = Graph::new();
    let g2 = Graph::new();
    let count = g2.input::<u32>(Shape::fixed(&[]));
    let initial = g1.input::<f32>(Shape::fixed(&[4])); // belongs to g1
    let result = g2.repeat(&count, &initial, |_i, c| c.clone());
    assert!(matches!(result, Err(Error::ForeignBuffer)));
}

// [compute::Graph.3]
#[test]
#[should_panic]
fn graph_method_panics_with_escaped_inner_scope_buffer() {
    let g = Graph::new();
    let cond = g.input::<bool>(Shape::fixed(&[]));
    let outer = g.input::<f32>(Shape::fixed(&[4]));

    // Capture a buffer that was created inside the 'then' closure.
    let escaped: Rc<RefCell<Option<Buffer<f32>>>> = Rc::new(RefCell::new(None));
    let escaped2 = escaped.clone();

    let _result = g.branch(
        &cond,
        || {
            // inner_map's Place belongs to the inner scope.
            let inner_map = outer.map(&IdentityF32);
            *escaped2.borrow_mut() = Some(inner_map.clone());
            inner_map
        },
        || outer.clone(),
    );

    // After branch() returns the inner scope is gone.
    // Calling any method on the escaped buffer must panic.
    let leaked = escaped.borrow_mut().take().unwrap();
    let _ = leaked.value();
}
