//! Tests for `#[region]` of `compute_macros`.
//! Statements: `compute_macros::region.1`, `region.2`, `region.3`.

use compute::{
    Buffer, Graph, Shape,
    ir::{Licence, Op, RegionId},
    region,
};

// ─── Annotated helper functions ───────────────────────────────────────────────

// region.2: no licence argument → Licence::Exact
#[region]
fn no_licence_region(buf: &Buffer<f32>) -> Buffer<f32> {
    buf.clone()
}

// region.2: explicit `exact` → Licence::Exact
#[region(exact)]
fn exact_region(buf: &Buffer<f32>) -> Buffer<f32> {
    buf.clone()
}

// region.2: `reorderable` → Licence::Reorderable
#[region(reorderable)]
fn reorderable_region(buf: &Buffer<f32>) -> Buffer<f32> {
    buf.clone()
}

// region.2: `quant(calib = "...")` → Licence::Quant
#[region(quant(calib = "my/calibration.bin"))]
fn quant_region(buf: &Buffer<f32>) -> Buffer<f32> {
    buf.clone()
}

// region.1: body adds an Op::Constant step so we can verify it lands in the region
#[region]
fn region_that_adds_step(buf: &Buffer<f32>) {
    let _ = buf.graph().constant::<f32>(&[], &[3.14f32]);
}

// region.1: body returns a primitive so we can verify the value is propagated
#[region]
fn region_returning_u32(_buf: &Buffer<f32>) -> u32 {
    77u32
}

// region.3: extra parameters beyond the first handle parameter
#[region]
fn region_with_extra_params(buf: &Buffer<f32>, n: u32, tag: &str) -> u32 {
    let _ = (buf, tag);
    n
}

// region.3: by-value handle (first parameter is Buffer<T>, not &Buffer<T>)
#[region]
fn region_by_value(buf: Buffer<f32>, n: u32) -> u32 {
    let _ = &buf;
    n
}

// ─── Tests for compute_macros::region.1 ──────────────────────────────────────

// [compute_macros::region.1]
#[test]
fn macro_region_creates_region_named_after_function() {
    let g = Graph::new();
    let x = g.input::<f32>(Shape::fixed(&[]));
    let _ = no_licence_region(&x);
    let info = g
        .region_info(RegionId(1))
        .expect("region should have been created by the macro");
    assert_eq!(
        info.name, "no_licence_region",
        "region name must match the decorated function name"
    );
}

// [compute_macros::region.1]
#[test]
fn macro_region_called_on_graph_of_first_parameter() {
    // Two distinct graphs: the region must appear only on the one whose handle
    // was passed to the annotated function.
    let g1 = Graph::new();
    let g2 = Graph::new();
    let x1 = g1.input::<f32>(Shape::fixed(&[]));
    let _ = no_licence_region(&x1);
    assert!(
        g1.region_info(RegionId(1)).is_some(),
        "region should appear on the graph the handle belongs to"
    );
    assert!(
        g2.region_info(RegionId(1)).is_none(),
        "region must not appear on a different graph"
    );
}

// [compute_macros::region.1]
#[test]
fn macro_region_body_runs_inside_the_region() {
    // A step added inside the body must belong to the region that the macro creates.
    let g = Graph::new();
    let x = g.input::<f32>(Shape::fixed(&[]));
    region_that_adds_step(&x);
    let f = g.finish("test", &[]);
    let constant_step = f
        .steps
        .iter()
        .find(|s| matches!(s.op, Op::Constant(_)))
        .expect("Op::Constant step added by the body must be present");
    assert_eq!(
        constant_step.region,
        RegionId(1),
        "step added inside the body must belong to the region the macro created (id 1)"
    );
}

// [compute_macros::region.1]
#[test]
fn macro_region_body_return_value_is_propagated() {
    // Graph::region() returns what the build closure returns; the annotated
    // function must return that same value.
    let g = Graph::new();
    let x = g.input::<f32>(Shape::fixed(&[]));
    let result = region_returning_u32(&x);
    assert_eq!(
        result, 77u32,
        "return value from the body must come through unchanged"
    );
}

// ─── Tests for compute_macros::region.2 ──────────────────────────────────────

// [compute_macros::region.2]
#[test]
fn no_licence_arg_gives_exact() {
    let g = Graph::new();
    let x = g.input::<f32>(Shape::fixed(&[]));
    let _ = no_licence_region(&x);
    let info = g.region_info(RegionId(1)).expect("region should exist");
    assert_eq!(
        info.licence,
        Licence::Exact,
        "missing licence argument must map to Licence::Exact"
    );
}

// [compute_macros::region.2]
#[test]
fn exact_arg_gives_exact() {
    let g = Graph::new();
    let x = g.input::<f32>(Shape::fixed(&[]));
    let _ = exact_region(&x);
    let info = g.region_info(RegionId(1)).expect("region should exist");
    assert_eq!(
        info.licence,
        Licence::Exact,
        "`exact` argument must map to Licence::Exact"
    );
}

// [compute_macros::region.2]
#[test]
fn reorderable_arg_gives_reorderable() {
    let g = Graph::new();
    let x = g.input::<f32>(Shape::fixed(&[]));
    let _ = reorderable_region(&x);
    let info = g.region_info(RegionId(1)).expect("region should exist");
    assert_eq!(
        info.licence,
        Licence::Reorderable,
        "`reorderable` argument must map to Licence::Reorderable"
    );
}

// [compute_macros::region.2]
#[test]
fn quant_arg_gives_quant_with_calibration_string() {
    let g = Graph::new();
    let x = g.input::<f32>(Shape::fixed(&[]));
    let _ = quant_region(&x);
    let info = g.region_info(RegionId(1)).expect("region should exist");
    assert_eq!(
        info.licence,
        Licence::Quant {
            calibration: "my/calibration.bin".to_string(),
        },
        "`quant(calib = ...)` must map to Licence::Quant with the given string"
    );
}

// ─── Tests for compute_macros::region.3 ──────────────────────────────────────

// [compute_macros::region.3]
#[test]
fn extra_parameters_are_passed_through_unchanged() {
    // The annotated function must still accept all its original parameters and
    // return the original type — the signature is not modified by the macro.
    let g = Graph::new();
    let x = g.input::<f32>(Shape::fixed(&[]));
    let n = region_with_extra_params(&x, 5, "marker");
    assert_eq!(
        n, 5,
        "extra parameters are accessible and the return value is passed through"
    );
}

// [compute_macros::region.3]
#[test]
fn by_value_handle_signature_is_callable() {
    // A by-value handle in the first position must still compile and run correctly.
    let g = Graph::new();
    let x = g.input::<f32>(Shape::fixed(&[]));
    let result = region_by_value(x, 42);
    assert_eq!(
        result, 42u32,
        "return value must match the original body result"
    );
}
