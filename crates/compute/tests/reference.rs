use compute::{Dim, Error, Graph, Shape, SizeId, cpu::Reference, ir::Licence};

// [compute::ir::Op::Constant.1]
#[test]
fn constant_elements_match_input_data() {
    let g = Graph::new();
    let data = [10i32, 20, 30];
    let buf = g.constant(&[3], &data).unwrap();
    let r = Reference::new(&g);
    let result: Vec<i32> = r.read(&buf).unwrap();
    assert_eq!(result, vec![10, 20, 30]);
}

// [compute::ir::Op::Constant.1]
#[test]
fn constant_elements_2d_row_major() {
    let g = Graph::new();
    let data = [1i32, 2, 3, 4, 5, 6];
    let buf = g.constant(&[2, 3], &data).unwrap();
    let r = Reference::new(&g);
    let result: Vec<i32> = r.read(&buf).unwrap();
    assert_eq!(result, vec![1, 2, 3, 4, 5, 6]);
}

// [compute::cpu::Reference::new.1]
#[test]
fn new_no_size_set() {
    let g = Graph::new();
    let sid = match g.size("n", 1, 10) {
        Dim::Size(id) => id,
        _ => panic!("expected Dim::Size"),
    };
    let buf = g.input::<i32>(Shape(vec![Dim::Size(sid)]));
    let r = Reference::new(&g);
    let err = r.shape(&buf).unwrap_err();
    assert_eq!(err, Error::MissingSize(sid));
}

// [compute::cpu::Reference::new.1]
#[test]
fn new_no_input_fed() {
    let g = Graph::new();
    let buf = g.input::<i32>(Shape::fixed(&[3]));
    let r = Reference::new(&g);
    let err = r.read(&buf).unwrap_err();
    assert!(matches!(err, Error::MissingFeed(_)));
}

// [compute::cpu::Reference::size.1]
#[test]
fn size_sets_value() {
    let g = Graph::new();
    let sid = match g.size("n", 1, 10) {
        Dim::Size(id) => id,
        _ => panic!("expected Dim::Size"),
    };
    let buf = g.input::<i32>(Shape(vec![Dim::Size(sid)]));
    let mut r = Reference::new(&g);
    r.size(sid, 5).unwrap();
    let shape = r.shape(&buf).unwrap();
    assert_eq!(shape, vec![5usize]);
}

// [compute::cpu::Reference::size.2]
#[test]
fn size_missing_size_error() {
    let g = Graph::new();
    let mut r = Reference::new(&g);
    let fake = SizeId(99);
    let err = r.size(fake, 5).unwrap_err();
    assert_eq!(err, Error::MissingSize(fake));
}

// [compute::cpu::Reference::size.2]
#[test]
fn size_out_of_range_below_min() {
    let g = Graph::new();
    let sid = match g.size("n", 2, 8) {
        Dim::Size(id) => id,
        _ => panic!("expected Dim::Size"),
    };
    let mut r = Reference::new(&g);
    let err = r.size(sid, 1).unwrap_err();
    assert_eq!(
        err,
        Error::SizeOutOfRange {
            size: sid,
            value: 1,
        }
    );
}

// [compute::cpu::Reference::size.2]
#[test]
fn size_out_of_range_above_max() {
    let g = Graph::new();
    let sid = match g.size("n", 2, 8) {
        Dim::Size(id) => id,
        _ => panic!("expected Dim::Size"),
    };
    let mut r = Reference::new(&g);
    let err = r.size(sid, 9).unwrap_err();
    assert_eq!(
        err,
        Error::SizeOutOfRange {
            size: sid,
            value: 9,
        }
    );
}

// [compute::cpu::Reference::feed.1]
#[test]
fn feed_sets_data() {
    let g = Graph::new();
    let buf = g.input::<f32>(Shape::fixed(&[3]));
    let mut r = Reference::new(&g);
    r.feed(&buf, &[1.0f32, 2.0, 3.0]).unwrap();
    let result: Vec<f32> = r.read(&buf).unwrap();
    assert_eq!(result, vec![1.0f32, 2.0, 3.0]);
}

// [compute::cpu::Reference::feed.2]
#[test]
fn feed_not_input_error() {
    let g = Graph::new();
    let buf = g.constant(&[2], &[1i32, 2]).unwrap();
    let mut r = Reference::new(&g);
    let err = r.feed(&buf, &[1i32, 2]).unwrap_err();
    assert!(matches!(err, Error::NotInput(_)));
}

// [compute::cpu::Reference::feed.2]
#[test]
fn feed_foreign_buffer_error() {
    let g1 = Graph::new();
    let g2 = Graph::new();
    let buf1 = g1.input::<i32>(Shape::fixed(&[3]));
    let mut r2 = Reference::new(&g2);
    let err = r2.feed(&buf1, &[1i32, 2, 3]).unwrap_err();
    assert_eq!(err, Error::ForeignBuffer);
}

// [compute::cpu::Reference::feed.2]
#[test]
fn feed_missing_size_error() {
    let g = Graph::new();
    let sid = match g.size("n", 1, 10) {
        Dim::Size(id) => id,
        _ => panic!("expected Dim::Size"),
    };
    let buf = g.input::<i32>(Shape(vec![Dim::Size(sid)]));
    let mut r = Reference::new(&g);
    let err = r.feed(&buf, &[1i32]).unwrap_err();
    assert_eq!(err, Error::MissingSize(sid));
}

// [compute::cpu::Reference::feed.2]
#[test]
fn feed_data_length_error() {
    let g = Graph::new();
    let buf = g.input::<i32>(Shape::fixed(&[3]));
    let mut r = Reference::new(&g);
    let err = r.feed(&buf, &[1i32, 2]).unwrap_err();
    assert!(matches!(
        err,
        Error::DataLength {
            expected: 3,
            found: 2
        }
    ));
}

// [compute::cpu::Reference::shape.1]
#[test]
fn shape_returns_fixed_dimensions() {
    let g = Graph::new();
    let buf = g.input::<f32>(Shape::fixed(&[2, 3]));
    let r = Reference::new(&g);
    let shape = r.shape(&buf).unwrap();
    assert_eq!(shape, vec![2usize, 3]);
}

// [compute::cpu::Reference::shape.1]
#[test]
fn shape_returns_dynamic_dimension() {
    let g = Graph::new();
    let sid = match g.size("n", 1, 10) {
        Dim::Size(id) => id,
        _ => panic!("expected Dim::Size"),
    };
    let buf = g.input::<i32>(Shape(vec![Dim::Size(sid)]));
    let mut r = Reference::new(&g);
    r.size(sid, 4).unwrap();
    let shape = r.shape(&buf).unwrap();
    assert_eq!(shape, vec![4usize]);
}

// [compute::cpu::Reference::shape.1]
#[test]
fn shape_missing_size_error() {
    let g = Graph::new();
    let sid = match g.size("n", 1, 10) {
        Dim::Size(id) => id,
        _ => panic!("expected Dim::Size"),
    };
    let buf = g.input::<i32>(Shape(vec![Dim::Size(sid)]));
    let r = Reference::new(&g);
    let err = r.shape(&buf).unwrap_err();
    assert_eq!(err, Error::MissingSize(sid));
}

// [compute::cpu::Reference::read.1]
#[test]
fn read_returns_constant_elements() {
    let g = Graph::new();
    let data = [1i32, 2, 3, 4, 5, 6];
    let buf = g.constant(&[2, 3], &data).unwrap();
    let r = Reference::new(&g);
    let result: Vec<i32> = r.read(&buf).unwrap();
    assert_eq!(result, vec![1, 2, 3, 4, 5, 6]);
}

// [compute::cpu::Reference::read.1]
#[test]
fn read_returns_fed_elements() {
    let g = Graph::new();
    let buf = g.input::<f64>(Shape::fixed(&[4]));
    let data = [1.5f64, 2.5, 3.5, 4.5];
    let mut r = Reference::new(&g);
    r.feed(&buf, &data).unwrap();
    let result: Vec<f64> = r.read(&buf).unwrap();
    assert_eq!(result, data.to_vec());
}

// [compute::cpu::Reference::read.2]
#[test]
fn read_missing_feed_error() {
    let g = Graph::new();
    let buf = g.input::<f32>(Shape::fixed(&[3]));
    let r = Reference::new(&g);
    let err = r.read(&buf).unwrap_err();
    assert!(matches!(err, Error::MissingFeed(_)));
}

// [compute::cpu::Reference::read.2]
#[test]
fn read_missing_size_error() {
    let g = Graph::new();
    let sid = match g.size("n", 1, 10) {
        Dim::Size(id) => id,
        _ => panic!("expected Dim::Size"),
    };
    let buf = g.input::<i32>(Shape(vec![Dim::Size(sid)]));
    let r = Reference::new(&g);
    // Size not set; implementation must detect missing size before missing feed.
    let err = r.read(&buf).unwrap_err();
    assert_eq!(err, Error::MissingSize(sid));
}

// [compute::cpu::Reference::read.2]
#[test]
fn read_foreign_buffer_error() {
    let g1 = Graph::new();
    let g2 = Graph::new();
    let buf1 = g1.input::<f32>(Shape::fixed(&[3]));
    let r2 = Reference::new(&g2);
    let err = r2.read(&buf1).unwrap_err();
    assert_eq!(err, Error::ForeignBuffer);
}

// [compute::cpu::Reference.1]
#[test]
fn reference_ignores_reorderable_licence() {
    let g = Graph::new();
    let data = [1.0f32, 2.0, 3.0];
    let buf = g.region("approx", Licence::Reorderable, || {
        g.constant(&[3], &data).unwrap()
    });
    let r = Reference::new(&g);
    let result: Vec<f32> = r.read(&buf).unwrap();
    assert_eq!(result, data.to_vec());
}

// [compute::cpu::Reference.1]
#[test]
fn reference_ignores_quant_licence() {
    let g = Graph::new();
    let data = [100i32, 200, 300];
    let buf = g.region(
        "quant",
        Licence::Quant {
            calibration: "test".to_string(),
        },
        || g.constant(&[3], &data).unwrap(),
    );
    let r = Reference::new(&g);
    let result: Vec<i32> = r.read(&buf).unwrap();
    assert_eq!(result, data.to_vec());
}
