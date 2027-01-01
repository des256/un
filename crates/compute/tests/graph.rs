use compute::{
    Dim, Element, Error, Graph, Handle, Shape, SizeId,
    ir::{Op, Type, ValueId},
    store::Store,
};

// [compute::Graph::new.1]
#[test]
fn graph_new_is_empty() {
    let g = Graph::new();
    let f = g.finish("f", &[]);
    assert!(f.params.is_empty());
    assert!(f.steps.is_empty());
}

// [compute::Graph::new.1]
#[test]
fn graph_new_has_own_independent_store() {
    let g1 = Graph::new();
    let g2 = Graph::new();
    let digest = g1.store().put(b"data");
    assert!(g1.store().contains(digest));
    assert!(!g2.store().contains(digest));
}

// [compute::Graph::with_store.1]
#[test]
fn graph_with_store_uses_given_store() {
    let store = Store::new();
    let digest = store.put(b"hello");
    let g = Graph::with_store(store);
    assert!(g.store().contains(digest));
}

// [compute::Graph::with_store.1]
#[test]
fn graph_with_store_is_empty() {
    let g = Graph::with_store(Store::new());
    let f = g.finish("f", &[]);
    assert!(f.params.is_empty());
    assert!(f.steps.is_empty());
}

// [compute::Graph::store.1]
#[test]
fn graph_store_returns_store_of_graph() {
    let store = Store::new();
    let g = Graph::with_store(store.clone());
    // g.store() refers to the same blobs as the original store
    let digest = g.store().put(b"bytes");
    assert!(store.contains(digest));
}

// [compute::Graph::store.1]
#[test]
fn graph_store_reflects_additions() {
    let g = Graph::new();
    let s = g.store();
    let digest = s.put(b"test");
    assert!(g.store().contains(digest));
}

// [compute::Graph.1]
#[test]
fn graph_clone_refers_to_same_graph() {
    let g = Graph::new();
    let g2 = g.clone();
    assert!(g.same(&g2));
}

// [compute::Graph.1]
#[test]
fn graph_clone_shares_state() {
    let g = Graph::new();
    let g2 = g.clone();
    // Add a parameter through g2; g should see it too
    let _buf = g2.input::<f32>(Shape::fixed(&[3]));
    let f = g.finish("f", &[]);
    assert_eq!(f.params.len(), 1);
}

// [compute::Graph::same.1]
#[test]
fn graph_same_true_for_clone() {
    let g = Graph::new();
    let g2 = g.clone();
    assert!(g.same(&g2));
}

// [compute::Graph::same.1]
#[test]
fn graph_same_false_for_distinct_graphs() {
    let g1 = Graph::new();
    let g2 = Graph::new();
    assert!(!g1.same(&g2));
}

// [compute::Handle::graph.1]
#[test]
fn handle_graph_returns_graph_of_buffer() {
    let g = Graph::new();
    let buf = g.input::<f32>(Shape::fixed(&[4]));
    assert!(buf.graph().same(&g));
}

// [compute::Handle::graph.1]
#[test]
fn handle_graph_for_ref_returns_same_graph() {
    let g = Graph::new();
    let buf = g.input::<f32>(Shape::fixed(&[2]));
    let buf_ref: &compute::Buffer<f32> = &buf;
    assert!(buf_ref.graph().same(&g));
}

// [compute::Graph::size.1]
#[test]
fn graph_size_returns_dim_size() {
    let g = Graph::new();
    let dim = g.size("n", 1, 10);
    assert!(matches!(dim, Dim::Size(_)));
}

// [compute::Graph::size.2]
#[test]
fn graph_size_numbered_from_zero_in_order() {
    let g = Graph::new();
    let d0 = g.size("a", 1, 10);
    let d1 = g.size("b", 2, 20);
    let d2 = g.size("c", 3, 30);
    assert_eq!(d0, Dim::Size(SizeId(0)));
    assert_eq!(d1, Dim::Size(SizeId(1)));
    assert_eq!(d2, Dim::Size(SizeId(2)));
}

// [compute::Graph::size.3]
#[test]
#[should_panic]
fn graph_size_panics_when_min_greater_than_max() {
    let g = Graph::new();
    g.size("n", 5, 3);
}

// [compute::Graph::size_info.1]
#[test]
fn graph_size_info_returns_copy_of_size() {
    let g = Graph::new();
    let dim = g.size("batch", 1, 128);
    let Dim::Size(id) = dim else {
        panic!("expected Dim::Size");
    };
    let info = g.size_info(id).expect("size should exist");
    assert_eq!(info.name, "batch");
    assert_eq!(info.min, 1);
    assert_eq!(info.max, 128);
}

// [compute::Graph::size_info.1]
#[test]
fn graph_size_info_returns_none_for_missing() {
    let g = Graph::new();
    assert!(g.size_info(SizeId(0)).is_none());
    assert!(g.size_info(SizeId(99)).is_none());
}

// [compute::Graph::input.1]
#[test]
fn graph_input_adds_tensor_param_of_correct_type() {
    let g = Graph::new();
    let shape = Shape::fixed(&[3, 4]);
    let _buf = g.input::<f32>(shape.clone());
    let f = g.finish("f", &[]);
    assert_eq!(f.params.len(), 1);
    assert_eq!(f.params[0], Type::Tensor(f32::LAYOUT, shape));
}

// [compute::Graph::input.1]
#[test]
fn graph_input_returns_buffer_for_param_value() {
    let g = Graph::new();
    let buf = g.input::<f32>(Shape::fixed(&[5]));
    // The buffer refers to the first parameter value
    assert_eq!(buf.value(), ValueId(0));
}

// [compute::Graph::input.1]
#[test]
fn graph_input_multiple_params_in_order() {
    let g = Graph::new();
    let b0 = g.input::<f32>(Shape::fixed(&[2]));
    let b1 = g.input::<i32>(Shape::fixed(&[3]));
    let f = g.finish("f", &[]);
    assert_eq!(f.params.len(), 2);
    assert_eq!(f.params[0], Type::Tensor(f32::LAYOUT, Shape::fixed(&[2])));
    assert_eq!(f.params[1], Type::Tensor(i32::LAYOUT, Shape::fixed(&[3])));
    assert_eq!(b0.value(), ValueId(0));
    assert_eq!(b1.value(), ValueId(1));
}

// [compute::Graph::constant.1]
#[test]
fn graph_constant_adds_op_constant_step() {
    let g = Graph::new();
    let data: &[f32] = &[1.0, 2.0, 3.0];
    let buf = g.constant::<f32>(&[3], data).unwrap();
    let f = g.finish("f", &[buf.value()]);
    assert_eq!(f.steps.len(), 1);
    assert!(matches!(f.steps[0].op, Op::Constant(_)));
}

// [compute::Graph::constant.1]
#[test]
fn graph_constant_puts_bytes_in_store() {
    let g = Graph::new();
    let data: &[f32] = &[1.0, 2.0, 3.0];
    let buf = g.constant::<f32>(&[3], data).unwrap();
    let f = g.finish("f", &[buf.value()]);
    let Op::Constant(digest) = f.steps[0].op else {
        panic!("expected Op::Constant");
    };
    assert!(g.store().contains(digest));
}

// [compute::Graph::constant.1]
#[test]
fn graph_constant_stores_element_bytes_in_order() {
    let g = Graph::new();
    let data: &[f32] = &[1.0, 2.0, 3.0];
    let buf = g.constant::<f32>(&[3], data).unwrap();
    let f = g.finish("f", &[buf.value()]);
    let Op::Constant(digest) = f.steps[0].op else {
        panic!("expected Op::Constant");
    };
    let stored = g.store().get(digest).unwrap();
    let mut expected = vec![0u8; data.len() * std::mem::size_of::<f32>()];
    for (i, &x) in data.iter().enumerate() {
        let off = i * 4;
        x.write(&mut expected[off..off + 4]);
    }
    assert_eq!(&*stored, expected.as_slice());
}

// [compute::Graph::constant.1]
#[test]
fn graph_constant_output_type_is_fixed_tensor() {
    let g = Graph::new();
    let data: &[f32] = &[1.0, 2.0];
    let buf = g.constant::<f32>(&[2], data).unwrap();
    let f = g.finish("f", &[buf.value()]);
    let step = &f.steps[0];
    assert_eq!(step.outputs.len(), 1);
    assert_eq!(
        step.outputs[0],
        Type::Tensor(f32::LAYOUT, Shape::fixed(&[2]))
    );
}

// [compute::Graph::constant.2]
#[test]
fn graph_constant_data_length_mismatch_returns_error() {
    let g = Graph::new();
    // shape says 3 elements but data has 2
    let result = g.constant::<f32>(&[3], &[1.0f32, 2.0f32]);
    assert!(matches!(result, Err(Error::DataLength { .. })));
}

// [compute::Graph::constant.2]
#[test]
fn graph_constant_data_length_mismatch_multidim() {
    let g = Graph::new();
    // shape says 2*3=6 elements but data has 5
    let result = g.constant::<f32>(&[2, 3], &[1.0f32; 5]);
    assert!(matches!(result, Err(Error::DataLength { .. })));
}

// [compute::Graph::finish.1]
#[test]
fn graph_finish_uses_given_name() {
    let g = Graph::new();
    let f = g.finish("my_function", &[]);
    assert_eq!(f.name, "my_function");
}

// [compute::Graph::finish.1]
#[test]
fn graph_finish_includes_results() {
    let g = Graph::new();
    let buf = g.input::<f32>(Shape::fixed(&[2]));
    let f = g.finish("f", &[buf.value()]);
    assert_eq!(f.results, vec![buf.value()]);
}

// [compute::Graph::finish.1]
#[test]
fn graph_finish_includes_parameters() {
    let g = Graph::new();
    let _b1 = g.input::<f32>(Shape::fixed(&[2]));
    let _b2 = g.input::<i32>(Shape::fixed(&[3]));
    let f = g.finish("f", &[]);
    assert_eq!(f.params.len(), 2);
}

// [compute::Graph::finish.1]
#[test]
fn graph_finish_includes_steps() {
    let g = Graph::new();
    let _c = g.constant::<u8>(&[2], &[10u8, 20u8]).unwrap();
    let f = g.finish("f", &[]);
    assert_eq!(f.steps.len(), 1);
}

// [compute::Graph::finish.1]
#[test]
fn graph_finish_includes_sizes() {
    let g = Graph::new();
    g.size("n", 1, 10);
    g.size("m", 2, 20);
    let f = g.finish("f", &[]);
    assert_eq!(f.sizes.len(), 2);
    assert_eq!(f.sizes[0].name, "n");
    assert_eq!(f.sizes[1].name, "m");
}

// [compute::Graph::finish.1]
#[test]
fn graph_finish_empty_results_when_no_results() {
    let g = Graph::new();
    let f = g.finish("f", &[]);
    assert!(f.results.is_empty());
}

// [compute::Graph::digest.1]
#[test]
fn graph_digest_empty_graph_matches_finish() {
    let g = Graph::new();
    let digest = g.digest();
    let f = g.finish("any", &[]);
    assert_eq!(digest, f.digest());
}

// [compute::Graph::digest.1]
#[test]
fn graph_digest_unused_input_as_result() {
    let g = Graph::new();
    let buf = g.input::<f32>(Shape::fixed(&[4]));
    // buf.value() is not used by any step, so it should be a result
    let digest = g.digest();
    let f = g.finish("any", &[buf.value()]);
    assert_eq!(digest, f.digest());
}

// [compute::Graph::digest.1]
#[test]
fn graph_digest_unused_constant_as_result() {
    let g = Graph::new();
    let buf = g.constant::<f32>(&[2], &[1.0f32, 2.0f32]).unwrap();
    // buf.value() is not consumed by any step
    let digest = g.digest();
    let f = g.finish("any", &[buf.value()]);
    assert_eq!(digest, f.digest());
}
