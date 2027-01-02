use compute::{Buffer, Element, Graph, Layout, Shape, region};

#[derive(Element, Copy, Clone, PartialEq, Debug)]
struct Pair {
    a: f32,
    b: u32,
}

#[region]
fn plain(x: &Buffer<f32>) -> Buffer<f32> {
    x.clone()
}

#[region(exact)]
fn exact(x: &Buffer<f32>) -> Buffer<f32> {
    x.clone()
}

#[region(reorderable)]
fn reorderable(x: &Buffer<f32>) -> Buffer<f32> {
    x.clone()
}

#[region(quant(calib = "calib/set"))]
fn quant(x: Buffer<f32>, n: u32) -> u32 {
    let _ = &x;
    n
}

#[test]
fn derive_gives_a_struct_layout() {
    assert!(matches!(Pair::LAYOUT, Layout::Struct { .. }));
}

#[test]
fn region_functions_can_be_called() {
    let graph = Graph::new();
    let x = graph.input::<f32>(Shape::fixed(&[2]));
    let _ = plain(&x);
    let _ = exact(&x);
    let _ = reorderable(&x);
    assert_eq!(quant(x, 3), 3);
}
