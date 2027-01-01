use compute::{
    Graph, Shape,
    cpu::Reference,
    ir::{Conv, Op, Type},
};

// [compute::ir::Op::Conv.1]
#[test]
fn conv_step_has_one_output() {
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
    let step = f
        .steps
        .iter()
        .find(|s| matches!(s.op, Op::Conv(_)))
        .unwrap();
    assert_eq!(step.outputs.len(), 1);
}

// [compute::ir::Op::Conv.1]
#[test]
fn conv_step_output_is_tensor_type() {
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
    let step = f
        .steps
        .iter()
        .find(|s| matches!(s.op, Op::Conv(_)))
        .unwrap();
    assert!(
        matches!(step.outputs[0], Type::Tensor(_, _)),
        "expected Type::Tensor, got {:?}",
        step.outputs[0]
    );
}

// [compute::cpu::Reference.4]
#[test]
fn conv_1d_sum_over_weights() {
    // result[o] = sum_w input[o*s - p + w] * weights[w]
    // input=[1,2,3,4,5], weights=[1,2,1], stride=1, padding=0
    // result[0] = 1*1 + 2*2 + 3*1 = 8
    // result[1] = 2*1 + 3*2 + 4*1 = 12
    // result[2] = 3*1 + 4*2 + 5*1 = 16
    let g = Graph::new();
    let input = g.input::<f32>(Shape::fixed(&[5]));
    let weights = g.constant::<f32>(&[3], &[1.0, 2.0, 1.0]).unwrap();
    let result = input
        .conv(
            &weights,
            Conv {
                stride: vec![1],
                padding: vec![0],
            },
        )
        .unwrap();
    let mut r = Reference::new(&g);
    r.feed(&input, &[1.0f32, 2.0, 3.0, 4.0, 5.0]).unwrap();
    let out = r.read(&result).unwrap();
    assert_eq!(out, vec![8.0f32, 12.0, 16.0]);
}

// [compute::cpu::Reference.4]
#[test]
fn conv_1d_stride_shifts_input_position() {
    // result[o] = sum_w input[o*s - p + w] * weights[w]
    // input=[1,2,3,4,5], weights=[1,1], stride=2, padding=0
    // output shape: (5-2)/2+1 = 2
    // result[0] = input[0]*1 + input[1]*1 = 3
    // result[1] = input[2]*1 + input[3]*1 = 7
    let g = Graph::new();
    let input = g.input::<f32>(Shape::fixed(&[5]));
    let weights = g.constant::<f32>(&[2], &[1.0, 1.0]).unwrap();
    let result = input
        .conv(
            &weights,
            Conv {
                stride: vec![2],
                padding: vec![0],
            },
        )
        .unwrap();
    let mut r = Reference::new(&g);
    r.feed(&input, &[1.0f32, 2.0, 3.0, 4.0, 5.0]).unwrap();
    let out = r.read(&result).unwrap();
    assert_eq!(out, vec![3.0f32, 7.0]);
}

// [compute::cpu::Reference.4]
#[test]
fn conv_2d_sum_computed_per_direction() {
    // result[o0,o1] = sum_{w0,w1} input[o0*s0-p0+w0, o1*s1-p1+w1] * weights[w0,w1]
    // input [[1,2],[3,4]], weights [[1,0],[0,1]], stride [1,1], padding [0,0]
    // output shape [1,1]
    // result[0,0] = input[0,0]*1 + input[0,1]*0 + input[1,0]*0 + input[1,1]*1 = 1+4 = 5
    let g = Graph::new();
    let input = g.input::<f32>(Shape::fixed(&[2, 2]));
    let weights = g.constant::<f32>(&[2, 2], &[1.0, 0.0, 0.0, 1.0]).unwrap();
    let result = input
        .conv(
            &weights,
            Conv {
                stride: vec![1, 1],
                padding: vec![0, 0],
            },
        )
        .unwrap();
    let mut r = Reference::new(&g);
    r.feed(&input, &[1.0f32, 2.0, 3.0, 4.0]).unwrap();
    let out = r.read(&result).unwrap();
    assert_eq!(out, vec![5.0f32]);
}

// [compute::cpu::Reference.4]
#[test]
fn conv_2d_multiple_outputs_per_direction() {
    // input [[1,2,3],[4,5,6]], weights [[1,1],[1,1]], stride [1,1], padding [0,0]
    // output shape [(2-2)/1+1, (3-2)/1+1] = [1,2]
    // result[0,0] = 1+2+4+5 = 12
    // result[0,1] = 2+3+5+6 = 16
    let g = Graph::new();
    let input = g.input::<f32>(Shape::fixed(&[2, 3]));
    let weights = g.constant::<f32>(&[2, 2], &[1.0, 1.0, 1.0, 1.0]).unwrap();
    let result = input
        .conv(
            &weights,
            Conv {
                stride: vec![1, 1],
                padding: vec![0, 0],
            },
        )
        .unwrap();
    let mut r = Reference::new(&g);
    r.feed(&input, &[1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0]).unwrap();
    let out = r.read(&result).unwrap();
    assert_eq!(out, vec![12.0f32, 16.0]);
}

// [compute::cpu::Reference.5]
#[test]
fn conv_padding_lower_out_of_bounds_is_zero() {
    // position before start of input contributes ZERO
    // input=[1,2,3], weights=[1,1], stride=1, padding=1
    // result[0] = input[-1]*1 + input[0]*1 = 0 + 1 = 1  ← index -1 is out of bounds
    let g = Graph::new();
    let input = g.input::<f32>(Shape::fixed(&[3]));
    let weights = g.constant::<f32>(&[2], &[1.0, 1.0]).unwrap();
    let result = input
        .conv(
            &weights,
            Conv {
                stride: vec![1],
                padding: vec![1],
            },
        )
        .unwrap();
    let mut r = Reference::new(&g);
    r.feed(&input, &[1.0f32, 2.0, 3.0]).unwrap();
    let out = r.read(&result).unwrap();
    // output shape: (3+2-2)/1+1 = 4
    assert_eq!(out.len(), 4);
    assert_eq!(out[0], 1.0f32);
}

// [compute::cpu::Reference.5]
#[test]
fn conv_padding_upper_out_of_bounds_is_zero() {
    // position after end of input contributes ZERO
    // input=[1,2,3], weights=[1,1], stride=1, padding=1
    // result[3] = input[2]*1 + input[3]*1 = 3 + 0 = 3  ← index 3 is out of bounds
    let g = Graph::new();
    let input = g.input::<f32>(Shape::fixed(&[3]));
    let weights = g.constant::<f32>(&[2], &[1.0, 1.0]).unwrap();
    let result = input
        .conv(
            &weights,
            Conv {
                stride: vec![1],
                padding: vec![1],
            },
        )
        .unwrap();
    let mut r = Reference::new(&g);
    r.feed(&input, &[1.0f32, 2.0, 3.0]).unwrap();
    let out = r.read(&result).unwrap();
    assert_eq!(out.len(), 4);
    assert_eq!(out[3], 3.0f32);
}

// [compute::cpu::Reference.5]
#[test]
fn conv_padding_full_output() {
    // input=[1,2,3], weights=[1,1], stride=1, padding=1
    // result = [1, 3, 5, 3]
    let g = Graph::new();
    let input = g.input::<f32>(Shape::fixed(&[3]));
    let weights = g.constant::<f32>(&[2], &[1.0, 1.0]).unwrap();
    let result = input
        .conv(
            &weights,
            Conv {
                stride: vec![1],
                padding: vec![1],
            },
        )
        .unwrap();
    let mut r = Reference::new(&g);
    r.feed(&input, &[1.0f32, 2.0, 3.0]).unwrap();
    let out = r.read(&result).unwrap();
    assert_eq!(out, vec![1.0f32, 3.0, 5.0, 3.0]);
}

// [compute::cpu::Reference.5]
#[test]
fn conv_integer_out_of_bounds_contributes_zero() {
    // ZERO for i32 is 0
    // input=[10,20,30], weights=[1,1], stride=1, padding=1
    // result[0] = 0 + 10 = 10   (index -1 is out of bounds → 0)
    // result[1] = 10 + 20 = 30
    // result[2] = 20 + 30 = 50
    // result[3] = 30 + 0 = 30   (index 3 is out of bounds → 0)
    let g = Graph::new();
    let input = g.input::<i32>(Shape::fixed(&[3]));
    let weights = g.constant::<i32>(&[2], &[1, 1]).unwrap();
    let result = input
        .conv(
            &weights,
            Conv {
                stride: vec![1],
                padding: vec![1],
            },
        )
        .unwrap();
    let mut r = Reference::new(&g);
    r.feed(&input, &[10i32, 20, 30]).unwrap();
    let out = r.read(&result).unwrap();
    assert_eq!(out, vec![10i32, 30, 50, 30]);
}
