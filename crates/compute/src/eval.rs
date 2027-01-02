//! Evaluation of functions for the reference executor.

use crate::{
    Element, Error, Layout, ScalarKind,
    ir::{BinaryOp, Function, Intrinsic, Literal, Op, Step, Type, UnaryOp, ValueId},
    store::Store,
};

/// A value while a function is evaluated: bytes as `Element::write()` writes them.
#[derive(Clone, PartialEq, Debug)]
pub(crate) enum Value {
    Element(Vec<u8>),
    Tensor { data: Vec<u8>, shape: Vec<usize> },
}

pub(crate) struct Context<'a> {
    pub(crate) sizes: &'a [Option<usize>],
    pub(crate) store: &'a Store,
}

pub(crate) fn needed(function: &Function, wanted: &[ValueId]) -> Vec<bool> {
    let n_params = function.params.len();
    let n_steps = function.steps.len();

    let mut value_to_step: Vec<usize> = Vec::new();
    for (i, step) in function.steps.iter().enumerate() {
        for _ in 0..step.outputs.len() {
            value_to_step.push(i);
        }
    }

    let mut result = vec![false; n_steps];
    let mut work: Vec<u32> = wanted.iter().map(|v| v.0).collect();

    while let Some(vid) = work.pop() {
        let vid = vid as usize;
        if vid < n_params {
            continue;
        }
        let idx = vid - n_params;
        if idx >= value_to_step.len() {
            continue;
        }
        let step_idx = value_to_step[idx];
        if result[step_idx] {
            continue;
        }
        result[step_idx] = true;
        for &input_vid in &function.steps[step_idx].inputs {
            work.push(input_vid.0);
        }
    }

    result
}

pub(crate) fn eval(
    function: &Function,
    arguments: &[Option<Value>],
    wanted: &[ValueId],
    context: &Context<'_>,
) -> Result<Vec<Value>, Error> {
    let n_params = function.params.len();
    let needed_steps = needed(function, wanted);

    let mut values: Vec<Option<Value>> = Vec::with_capacity(function.value_count());

    for i in 0..n_params {
        values.push(arguments.get(i).cloned().flatten());
    }

    for (step_idx, step) in function.steps.iter().enumerate() {
        let n_outputs = step.outputs.len();

        if !needed_steps[step_idx] {
            for _ in 0..n_outputs {
                values.push(None);
            }
            continue;
        }

        let mut input_vals: Vec<Value> = Vec::with_capacity(step.inputs.len());
        for &input_vid in &step.inputs {
            let vid = input_vid.0 as usize;
            match values.get(vid).and_then(|v| v.as_ref()) {
                Some(v) => input_vals.push(v.clone()),
                None => {
                    if vid < n_params {
                        return Err(Error::MissingFeed(ValueId(vid as u32)));
                    }
                    panic!("value {} should have been computed before use", vid);
                }
            }
        }

        let input_types: Vec<Type> = step
            .inputs
            .iter()
            .map(|&vid| function.value_type(vid).unwrap())
            .collect();

        let input_refs: Vec<&Value> = input_vals.iter().collect();

        let outputs = eval_step(step, &input_refs, &input_types, context)?;

        for output in outputs {
            values.push(Some(output));
        }
    }

    let mut result = Vec::with_capacity(wanted.len());
    for &vid in wanted {
        let vid_usize = vid.0 as usize;
        match values.get(vid_usize).and_then(|v| v.as_ref()) {
            Some(v) => result.push(v.clone()),
            None => {
                if vid_usize < n_params {
                    return Err(Error::MissingFeed(vid));
                }
                panic!("wanted value {} was not computed", vid_usize);
            }
        }
    }

    Ok(result)
}

pub(crate) fn eval_step(
    step: &Step,
    inputs: &[&Value],
    input_types: &[Type],
    context: &Context<'_>,
) -> Result<Vec<Value>, Error> {
    match &step.op {
        Op::Literal(lit) => {
            let layout = match &step.outputs[0] {
                Type::Element(l) => l,
                _ => panic!("Literal must produce an Element"),
            };
            Ok(vec![Value::Element(eval_literal(lit, layout))])
        }

        Op::Unary(op) => {
            let layout = match &input_types[0] {
                Type::Element(l) => l,
                _ => panic!("Unary op on non-element"),
            };
            let bytes = value_element_bytes(inputs[0]);
            Ok(vec![Value::Element(unary(*op, bytes, layout))])
        }

        Op::Binary(op) => {
            let l0 = match &input_types[0] {
                Type::Element(l) => l,
                _ => panic!("Binary op on non-element"),
            };
            let l1 = match &input_types[1] {
                Type::Element(l) => l,
                _ => panic!("Binary op on non-element"),
            };
            let b0 = value_element_bytes(inputs[0]);
            let b1 = value_element_bytes(inputs[1]);
            Ok(vec![Value::Element(binary(*op, [b0, b1], [l0, l1]))])
        }

        Op::Select => {
            let cond = bool::read(value_element_bytes(inputs[0]));
            let chosen = if cond { inputs[1] } else { inputs[2] };
            Ok(vec![chosen.clone()])
        }

        Op::Field(idx) => {
            let input_layout = match &input_types[0] {
                Type::Element(l) => l,
                _ => panic!("Field on non-element"),
            };
            let bytes = value_element_bytes(inputs[0]);
            Ok(vec![Value::Element(eval_field(*idx, bytes, input_layout))])
        }

        Op::Construct => {
            let output_layout = match &step.outputs[0] {
                Type::Element(l) => l,
                _ => panic!("Construct must produce an Element"),
            };
            let input_bytes: Vec<&[u8]> = inputs.iter().map(|v| value_element_bytes(v)).collect();
            Ok(vec![Value::Element(eval_construct(
                &input_bytes,
                output_layout,
            ))])
        }

        Op::Intrinsic(intr) => {
            let input_bytes: Vec<&[u8]> = inputs.iter().map(|v| value_element_bytes(v)).collect();
            let input_layouts: Vec<Layout> = input_types
                .iter()
                .map(|t| match t {
                    Type::Element(l) => *l,
                    _ => panic!("Intrinsic expects Element types"),
                })
                .collect();
            let output_layouts: Vec<Layout> = step
                .outputs
                .iter()
                .map(|t| match t {
                    Type::Element(l) => *l,
                    _ => panic!("Intrinsic outputs must be Elements"),
                })
                .collect();
            let results = intrinsic(*intr, &input_bytes, &input_layouts, &output_layouts);
            Ok(results.into_iter().map(Value::Element).collect())
        }

        Op::Constant(digest) => {
            let bytes = context
                .store
                .get(*digest)
                .ok_or(Error::MissingConstant(*digest))?;
            let (layout, shape) = match &step.outputs[0] {
                Type::Tensor(l, s) => (l, s),
                _ => panic!("Constant must produce a Tensor"),
            };
            let shape_values: Vec<usize> = shape
                .0
                .iter()
                .map(|d| {
                    d.value(|sid| context.sizes.get(sid.0 as usize).copied().flatten())
                        .expect("Constant shape has unresolved size")
                })
                .collect();
            let _ = layout;
            Ok(vec![Value::Tensor {
                data: bytes.to_vec(),
                shape: shape_values,
            }])
        }

        Op::Map => {
            let kernel_func = &step.functions[0];

            let (_, first_shape) = match inputs[0] {
                Value::Tensor { data, shape } => (data.as_slice(), shape.as_slice()),
                _ => panic!("Map expects Tensor input"),
            };

            let n_elements: usize = first_shape.iter().product();

            let input_elem_sizes: Vec<usize> = input_types
                .iter()
                .map(|t| match t {
                    Type::Tensor(layout, _) => layout.size(),
                    _ => panic!("Map input must be Tensor type"),
                })
                .collect();

            let output_elem_sizes: Vec<usize> = step
                .outputs
                .iter()
                .map(|t| match t {
                    Type::Tensor(layout, _) => layout.size(),
                    _ => panic!("Map output must be Tensor type"),
                })
                .collect();

            let mut output_datas: Vec<Vec<u8>> = output_elem_sizes
                .iter()
                .map(|&s| vec![0u8; n_elements * s])
                .collect();

            let kernel_wanted: Vec<ValueId> = kernel_func.results.clone();

            for elem_idx in 0..n_elements {
                let kernel_args: Vec<Option<Value>> = inputs
                    .iter()
                    .zip(input_elem_sizes.iter())
                    .map(|(inp, &elem_size)| {
                        let data = match inp {
                            Value::Tensor { data, .. } => data.as_slice(),
                            _ => panic!("Map input must be Tensor"),
                        };
                        let start = elem_idx * elem_size;
                        Some(Value::Element(data[start..start + elem_size].to_vec()))
                    })
                    .collect();

                let kernel_results = eval(kernel_func, &kernel_args, &kernel_wanted, context)?;

                for (out_idx, result) in kernel_results.iter().enumerate() {
                    let result_bytes = value_element_bytes(result);
                    let elem_size = output_elem_sizes[out_idx];
                    let start = elem_idx * elem_size;
                    output_datas[out_idx][start..start + elem_size].copy_from_slice(result_bytes);
                }
            }

            Ok(output_datas
                .into_iter()
                .map(|data| Value::Tensor {
                    data,
                    shape: first_shape.to_vec(),
                })
                .collect())
        }

        Op::Conv(conv_params) => {
            let (input_data, input_shape) = match inputs[0] {
                Value::Tensor { data, shape } => (data.as_slice(), shape.as_slice()),
                _ => panic!("Conv input must be Tensor"),
            };
            let (weights_data, weights_shape) = match inputs[1] {
                Value::Tensor { data, shape } => (data.as_slice(), shape.as_slice()),
                _ => panic!("Conv weights must be Tensor"),
            };
            let layout = match &input_types[0] {
                Type::Tensor(l, _) => *l,
                _ => panic!("Conv input must be Tensor type"),
            };

            let rank = input_shape.len();
            let elem_size = layout.size();

            let mut out_shape = Vec::with_capacity(rank);
            for i in 0..rank {
                let n = input_shape[i];
                let k = weights_shape[i];
                let p = conv_params.padding[i];
                let s = conv_params.stride[i];
                out_shape.push((n + 2 * p - k) / s + 1);
            }

            let out_data = eval_conv_op(
                input_data,
                input_shape,
                weights_data,
                weights_shape,
                &out_shape,
                &conv_params.stride,
                &conv_params.padding,
                elem_size,
                &layout,
            );

            Ok(vec![Value::Tensor {
                data: out_data,
                shape: out_shape,
            }])
        }

        Op::If => {
            let cond = bool::read(value_scalar_bytes(inputs[0]));
            let func = if cond {
                &step.functions[0]
            } else {
                &step.functions[1]
            };

            let mut args: Vec<Option<Value>> =
                (1..inputs.len()).map(|i| Some(inputs[i].clone())).collect();
            while args.len() < func.params.len() {
                args.push(None);
            }

            let wanted: Vec<ValueId> = func.results.clone();
            eval(func, &args, &wanted, context)
        }

        Op::Loop => {
            let count = u32::read(value_scalar_bytes(inputs[0]));
            let func = &step.functions[0];
            let n_outputs = step.outputs.len();

            let mut carried: Vec<Value> = (1..=n_outputs).map(|i| inputs[i].clone()).collect();
            let captures: Vec<Value> = ((1 + n_outputs)..inputs.len())
                .map(|i| inputs[i].clone())
                .collect();

            let wanted: Vec<ValueId> = func.results.clone();

            // The inner function's first parameter is the iteration number (u32).
            // In element context it's Type::Element; in tensor context it's Type::Tensor
            // with an empty shape. Produce the matching Value variant.
            let iter_is_tensor = matches!(func.params.first(), Some(Type::Tensor(_, _)));

            for iter_num in 0..count {
                let mut args: Vec<Option<Value>> = Vec::new();
                let mut iter_bytes = vec![0u8; 4];
                iter_num.write(&mut iter_bytes);
                let iter_val = if iter_is_tensor {
                    Value::Tensor {
                        data: iter_bytes,
                        shape: vec![],
                    }
                } else {
                    Value::Element(iter_bytes)
                };
                args.push(Some(iter_val));
                for v in &carried {
                    args.push(Some(v.clone()));
                }
                for v in &captures {
                    args.push(Some(v.clone()));
                }

                let results = eval(func, &args, &wanted, context)?;

                let continue_flag = match &results[0] {
                    Value::Element(b) => bool::read(b),
                    Value::Tensor { data, shape } if shape.is_empty() => bool::read(data),
                    _ => panic!("Loop first result must be bool"),
                };

                carried = results[1..].to_vec();

                if !continue_flag {
                    break;
                }
            }

            Ok(carried)
        }
    }
}

pub(crate) fn unary(op: UnaryOp, input: &[u8], layout: &Layout) -> Vec<u8> {
    crate::eval_scalar::unary(op, input, layout)
        .or_else(|| crate::eval_vector::unary(op, input, layout))
        .or_else(|| crate::eval_matrix::unary(op, input, layout))
        .or_else(|| crate::eval_quat::unary(op, input, layout))
        .or_else(|| crate::eval_complex::unary(op, input, layout))
        .expect("unary: no module handled the operation")
}

pub(crate) fn binary(op: BinaryOp, inputs: [&[u8]; 2], layouts: [&Layout; 2]) -> Vec<u8> {
    crate::eval_scalar::binary(op, inputs, layouts)
        .or_else(|| crate::eval_vector::binary(op, inputs, layouts))
        .or_else(|| crate::eval_matrix::binary(op, inputs, layouts))
        .or_else(|| crate::eval_quat::binary(op, inputs, layouts))
        .or_else(|| crate::eval_complex::binary(op, inputs, layouts))
        .expect("binary: no module handled the operation")
}

pub(crate) fn intrinsic(
    intrinsic: Intrinsic,
    inputs: &[&[u8]],
    input_layouts: &[Layout],
    output_layouts: &[Layout],
) -> Vec<Vec<u8>> {
    crate::eval_scalar::intrinsic(intrinsic, inputs, input_layouts, output_layouts)
        .or_else(|| crate::eval_vector::intrinsic(intrinsic, inputs, input_layouts, output_layouts))
        .or_else(|| crate::eval_matrix::intrinsic(intrinsic, inputs, input_layouts, output_layouts))
        .or_else(|| crate::eval_quat::intrinsic(intrinsic, inputs, input_layouts, output_layouts))
        .or_else(|| {
            crate::eval_complex::intrinsic(intrinsic, inputs, input_layouts, output_layouts)
        })
        .expect("intrinsic: no module handled the operation")
}

// ─── Helpers ─────────────────────────────────────────────────────────────────

fn value_element_bytes(value: &Value) -> &[u8] {
    match value {
        Value::Element(b) => b,
        Value::Tensor { .. } => panic!("expected Element value, got Tensor"),
    }
}

/// Extract bytes from an Element or a rank-0 Tensor (both represent one scalar).
fn value_scalar_bytes(value: &Value) -> &[u8] {
    match value {
        Value::Element(b) => b,
        Value::Tensor { data, shape } if shape.is_empty() => data,
        Value::Tensor { .. } => panic!("expected scalar value, got higher-rank Tensor"),
    }
}

fn eval_literal(lit: &Literal, layout: &Layout) -> Vec<u8> {
    let kind = match layout {
        Layout::Scalar(k) => *k,
        _ => panic!("Literal must produce a scalar"),
    };
    let mut bytes = vec![0u8; kind.size()];
    match kind {
        ScalarKind::Bool => {
            let v = match lit {
                Literal::Bool(b) => *b,
                Literal::Int(i) => *i != 0,
                Literal::Uint(u) => *u != 0,
                Literal::Float(f) => *f != 0.0,
            };
            v.write(&mut bytes);
        }
        ScalarKind::I8 => {
            let v: i8 = match lit {
                Literal::Bool(b) => *b as i8,
                Literal::Int(i) => *i as i8,
                Literal::Uint(u) => *u as i8,
                Literal::Float(f) => *f as i8,
            };
            v.write(&mut bytes);
        }
        ScalarKind::I16 => {
            let v: i16 = match lit {
                Literal::Bool(b) => *b as i16,
                Literal::Int(i) => *i as i16,
                Literal::Uint(u) => *u as i16,
                Literal::Float(f) => *f as i16,
            };
            v.write(&mut bytes);
        }
        ScalarKind::I32 => {
            let v: i32 = match lit {
                Literal::Bool(b) => *b as i32,
                Literal::Int(i) => *i as i32,
                Literal::Uint(u) => *u as i32,
                Literal::Float(f) => *f as i32,
            };
            v.write(&mut bytes);
        }
        ScalarKind::I64 => {
            let v: i64 = match lit {
                Literal::Bool(b) => *b as i64,
                Literal::Int(i) => *i,
                Literal::Uint(u) => *u as i64,
                Literal::Float(f) => *f as i64,
            };
            v.write(&mut bytes);
        }
        ScalarKind::U8 => {
            let v: u8 = match lit {
                Literal::Bool(b) => *b as u8,
                Literal::Int(i) => *i as u8,
                Literal::Uint(u) => *u as u8,
                Literal::Float(f) => *f as u8,
            };
            v.write(&mut bytes);
        }
        ScalarKind::U16 => {
            let v: u16 = match lit {
                Literal::Bool(b) => *b as u16,
                Literal::Int(i) => *i as u16,
                Literal::Uint(u) => *u as u16,
                Literal::Float(f) => *f as u16,
            };
            v.write(&mut bytes);
        }
        ScalarKind::U32 => {
            let v: u32 = match lit {
                Literal::Bool(b) => *b as u32,
                Literal::Int(i) => *i as u32,
                Literal::Uint(u) => *u as u32,
                Literal::Float(f) => *f as u32,
            };
            v.write(&mut bytes);
        }
        ScalarKind::U64 => {
            let v: u64 = match lit {
                Literal::Bool(b) => *b as u64,
                Literal::Int(i) => *i as u64,
                Literal::Uint(u) => *u,
                Literal::Float(f) => *f as u64,
            };
            v.write(&mut bytes);
        }
        ScalarKind::F32 => {
            let v: f32 = match lit {
                Literal::Bool(b) => *b as u8 as f32,
                Literal::Int(i) => *i as f32,
                Literal::Uint(u) => *u as f32,
                Literal::Float(f) => *f as f32,
            };
            v.write(&mut bytes);
        }
        ScalarKind::F64 => {
            let v: f64 = match lit {
                Literal::Bool(b) => *b as u8 as f64,
                Literal::Int(i) => *i as f64,
                Literal::Uint(u) => *u as f64,
                Literal::Float(f) => *f,
            };
            v.write(&mut bytes);
        }
    }
    bytes
}

fn eval_field(idx: usize, input_bytes: &[u8], input_layout: &Layout) -> Vec<u8> {
    match input_layout {
        Layout::Vector(kind, _) => {
            let comp_size = kind.size();
            let start = idx * comp_size;
            input_bytes[start..start + comp_size].to_vec()
        }
        Layout::Matrix(kind, dim) => {
            let col_size = kind.size() * dim;
            let start = idx * col_size;
            input_bytes[start..start + col_size].to_vec()
        }
        Layout::Quaternion(kind) | Layout::Complex(kind) => {
            let comp_size = kind.size();
            let start = idx * comp_size;
            input_bytes[start..start + comp_size].to_vec()
        }
        Layout::Struct { fields, .. } => {
            let field = &fields[idx];
            let field_size = field.layout.size();
            input_bytes[field.offset..field.offset + field_size].to_vec()
        }
        Layout::Scalar(_) => panic!("Field on scalar"),
    }
}

fn eval_construct(input_bytes: &[&[u8]], output_layout: &Layout) -> Vec<u8> {
    let total_size = output_layout.size();
    let mut result = vec![0u8; total_size];
    match output_layout {
        Layout::Vector(kind, _) => {
            let comp_size = kind.size();
            for (i, &bytes) in input_bytes.iter().enumerate() {
                result[i * comp_size..(i + 1) * comp_size].copy_from_slice(bytes);
            }
        }
        Layout::Matrix(kind, dim) => {
            let col_size = kind.size() * dim;
            for (i, &bytes) in input_bytes.iter().enumerate() {
                result[i * col_size..(i + 1) * col_size].copy_from_slice(bytes);
            }
        }
        Layout::Quaternion(kind) | Layout::Complex(kind) => {
            let comp_size = kind.size();
            for (i, &bytes) in input_bytes.iter().enumerate() {
                result[i * comp_size..(i + 1) * comp_size].copy_from_slice(bytes);
            }
        }
        Layout::Struct { fields, .. } => {
            for (i, &bytes) in input_bytes.iter().enumerate() {
                let field = &fields[i];
                result[field.offset..field.offset + bytes.len()].copy_from_slice(bytes);
            }
        }
        Layout::Scalar(_) => {
            if !input_bytes.is_empty() {
                result[..input_bytes[0].len()].copy_from_slice(input_bytes[0]);
            }
        }
    }
    result
}

fn strides_of(shape: &[usize]) -> Vec<usize> {
    let rank = shape.len();
    if rank == 0 {
        return vec![];
    }
    let mut strides = vec![1usize; rank];
    for i in (0..rank - 1).rev() {
        strides[i] = strides[i + 1] * shape[i + 1];
    }
    strides
}

fn flat_to_nd(flat: usize, strides: &[usize]) -> Vec<usize> {
    let rank = strides.len();
    let mut indices = vec![0usize; rank];
    let mut remaining = flat;
    for i in 0..rank {
        indices[i] = remaining / strides[i];
        remaining %= strides[i];
    }
    indices
}

fn nd_to_flat(indices: &[usize], strides: &[usize]) -> usize {
    indices.iter().zip(strides.iter()).map(|(i, s)| i * s).sum()
}

fn eval_conv_op(
    input_data: &[u8],
    input_shape: &[usize],
    weights_data: &[u8],
    weights_shape: &[usize],
    out_shape: &[usize],
    stride: &[usize],
    padding: &[usize],
    elem_size: usize,
    layout: &Layout,
) -> Vec<u8> {
    let rank = input_shape.len();
    let n_out: usize = out_shape.iter().product();
    let n_weights: usize = weights_shape.iter().product();
    let mut out_data = vec![0u8; n_out * elem_size];

    let out_strides = strides_of(out_shape);
    let in_strides = strides_of(input_shape);
    let w_strides = strides_of(weights_shape);

    for out_flat in 0..n_out {
        let out_indices = flat_to_nd(out_flat, &out_strides);
        let mut acc = vec![0u8; elem_size];

        for w_flat in 0..n_weights {
            let w_indices = flat_to_nd(w_flat, &w_strides);

            let mut in_valid = true;
            let mut in_indices = Vec::with_capacity(rank);
            for d in 0..rank {
                let o = out_indices[d];
                let w = w_indices[d];
                let s = stride[d];
                let p = padding[d];
                let pos = o * s + w;
                if pos < p {
                    in_valid = false;
                    break;
                }
                let pos = pos - p;
                if pos >= input_shape[d] {
                    in_valid = false;
                    break;
                }
                in_indices.push(pos);
            }

            if in_valid {
                let in_flat = nd_to_flat(&in_indices, &in_strides);
                let in_elem = &input_data[in_flat * elem_size..(in_flat + 1) * elem_size];
                let w_elem = &weights_data[w_flat * elem_size..(w_flat + 1) * elem_size];
                let product = binary(BinaryOp::Mul, [in_elem, w_elem], [layout, layout]);
                acc = binary(BinaryOp::Add, [&acc, &product], [layout, layout]);
            }
        }

        let out_start = out_flat * elem_size;
        out_data[out_start..out_start + elem_size].copy_from_slice(&acc);
    }

    out_data
}
