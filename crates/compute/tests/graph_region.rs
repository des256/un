use compute::{
    Graph, Shape,
    ir::{Function, Licence, Op, RegionId},
    kernel::{Builder, Kernel, Sym},
};

// A kernel that adds an Op::Intrinsic(Abs) step so the owned function has steps.
struct AbsKernel;

impl Kernel for AbsKernel {
    type In = f32;
    type Out = f32;
    const NAME: &'static str = "abs_test";
    fn call(&self, x: f32) -> f32 {
        x.abs()
    }
    fn build<'k>(&self, b: &'k Builder, x: Sym<'k, f32>) -> Sym<'k, f32> {
        b.intrinsic::<f32>(compute::ir::Intrinsic::Abs, &[x.value()])
    }
}

// [compute::Graph::region.1]
#[test]
fn region_calls_build_once_and_returns_result() {
    let g = Graph::new();
    let count = std::cell::Cell::new(0u32);
    let result = g.region("r", Licence::Exact, || {
        count.set(count.get() + 1);
        42u32
    });
    assert_eq!(count.get(), 1, "build should be called exactly once");
    assert_eq!(result, 42u32, "region() should return what build returns");
}

// [compute::Graph::region.1]
#[test]
fn region_added_with_correct_name_and_licence() {
    let g = Graph::new();
    g.region("fast", Licence::Reorderable, || ());
    let region = g.region_info(RegionId(1)).expect("region 1 should exist");
    assert_eq!(region.name, "fast");
    assert_eq!(region.licence, Licence::Reorderable);
}

// [compute::Graph::region.1]
#[test]
fn region_parent_is_the_region_that_was_current() {
    let g = Graph::new();
    g.region("outer", Licence::Exact, || ());
    let outer = g
        .region_info(RegionId(1))
        .expect("outer region should exist");
    // Parent of a top-level region is ROOT (which is current at start)
    assert_eq!(outer.parent, Some(Function::ROOT));
}

// [compute::Graph::region.1]
#[test]
fn region_nested_parent_is_enclosing_region() {
    let g = Graph::new();
    g.region("outer", Licence::Exact, || {
        g.region("inner", Licence::Reorderable, || ());
    });
    // outer is region 1, inner is region 2
    let inner = g
        .region_info(RegionId(2))
        .expect("inner region should exist");
    assert_eq!(
        inner.parent,
        Some(RegionId(1)),
        "inner region's parent should be the outer region"
    );
}

// [compute::Graph::region.2]
#[test]
fn step_before_any_region_belongs_to_root() {
    let g = Graph::new();
    let c = g.constant::<f32>(&[], &[1.0f32]).unwrap();
    let f = g.finish("test", &[c.value()]);
    assert_eq!(
        f.steps[0].region,
        Function::ROOT,
        "step added with no active region should belong to ROOT"
    );
}

// [compute::Graph::region.2]
#[test]
fn step_inside_region_belongs_to_that_region() {
    let g = Graph::new();
    let v = g.region("r", Licence::Exact, || {
        g.constant::<f32>(&[], &[1.0f32]).unwrap().value()
    });
    let f = g.finish("test", &[v]);
    assert_eq!(
        f.steps[0].region,
        RegionId(1),
        "step added inside region should belong to that region"
    );
}

// [compute::Graph::region.3]
#[test]
fn region_is_current_inside_and_root_restored_outside() {
    let g = Graph::new();
    let inside_v = g.region("r", Licence::Exact, || {
        g.constant::<f32>(&[], &[1.0f32]).unwrap().value()
    });
    // After region() returns, ROOT should be current again
    let outside_c = g.constant::<f32>(&[], &[2.0f32]).unwrap();
    let f = g.finish("test", &[inside_v, outside_c.value()]);
    // Steps were added in order: inside first, outside second
    assert_eq!(
        f.steps[0].region,
        RegionId(1),
        "step inside region should have the region's id"
    );
    assert_eq!(
        f.steps[1].region,
        Function::ROOT,
        "step after region() should be back to ROOT"
    );
}

// [compute::Graph::region.3]
#[test]
fn previous_region_restored_after_nested() {
    let g = Graph::new();
    // After inner region closes, outer region should be current again
    g.region("outer", Licence::Exact, || {
        g.region("inner", Licence::Reorderable, || ());
        // After inner closes, outer (1) should be current
        let c = g.constant::<f32>(&[], &[1.0f32]).unwrap();
        c.value()
    });
    let f = g.finish("test", &[]);
    // The constant was added after inner closed but inside outer, so it has region 1
    let constant_step = f
        .steps
        .iter()
        .find(|s| matches!(s.op, Op::Constant(_)))
        .expect("should have a constant step");
    assert_eq!(
        constant_step.region,
        RegionId(1),
        "step added after nested region closes should belong to the outer region"
    );
}

// [compute::Graph::region_info.1]
#[test]
fn region_info_returns_some_with_correct_data() {
    let g = Graph::new();
    g.region(
        "myregion",
        Licence::Quant {
            calibration: "data.bin".to_string(),
        },
        || (),
    );
    let info = g.region_info(RegionId(1)).expect("region 1 should exist");
    assert_eq!(info.name, "myregion");
    assert_eq!(
        info.licence,
        Licence::Quant {
            calibration: "data.bin".to_string()
        }
    );
}

// [compute::Graph::region_info.1]
#[test]
fn region_info_returns_none_for_nonexistent_region() {
    let g = Graph::new();
    assert!(
        g.region_info(RegionId(999)).is_none(),
        "region_info should return None for non-existent id"
    );
}

// [compute::Graph::region_info.1]
#[test]
fn region_info_returns_none_before_any_added_for_id_1() {
    let g = Graph::new();
    // Only ROOT (0) exists; 1 is not yet added
    assert!(g.region_info(RegionId(1)).is_none());
}

// [compute::Graph::region.4]
#[test]
fn root_is_region_zero() {
    let g = Graph::new();
    // ROOT must exist as region 0 from the start
    let root = g
        .region_info(RegionId(0))
        .expect("ROOT region must exist as id 0");
    assert_eq!(root.name, "root");
    assert_eq!(root.licence, Licence::Exact);
    assert!(root.parent.is_none());
}

// [compute::Graph::region.4]
#[test]
fn added_regions_numbered_sequentially_after_root() {
    let g = Graph::new();
    g.region("a", Licence::Exact, || ());
    g.region("b", Licence::Reorderable, || ());
    // ROOT is 0, first added is 1, second is 2
    assert!(g.region_info(RegionId(0)).is_some());
    let r1 = g
        .region_info(RegionId(1))
        .expect("first added region should be 1");
    assert_eq!(r1.name, "a");
    let r2 = g
        .region_info(RegionId(2))
        .expect("second added region should be 2");
    assert_eq!(r2.name, "b");
    assert!(
        g.region_info(RegionId(3)).is_none(),
        "no third region was added"
    );
}

// [compute::ir::Function.1]
#[test]
fn owned_function_has_empty_regions_and_sizes() {
    let g = Graph::new();
    // Add a size and a region to the outer function so a wrong impl might copy them
    let _ = g.size("n", 1, 10);
    g.region("r", Licence::Exact, || ());
    let buf = g.input::<f32>(Shape::fixed(&[4]));
    // Map adds an owned function (the kernel)
    let mapped = buf.map(&AbsKernel);
    let f = g.finish("test", &[mapped.value()]);
    let map_step = f
        .steps
        .iter()
        .find(|s| matches!(s.op, Op::Map))
        .expect("should have a Map step");
    assert!(!map_step.functions.is_empty());
    let owned = &map_step.functions[0];
    assert!(
        owned.regions.is_empty(),
        "owned function must have no regions of its own"
    );
    assert!(
        owned.sizes.is_empty(),
        "owned function must have no sizes of its own"
    );
}

// [compute::ir::Function.1] - also check for Op::If owned functions
#[test]
fn owned_if_functions_have_empty_regions_and_sizes() {
    let g = Graph::new();
    let _ = g.size("n", 1, 10);
    g.region("r", Licence::Exact, || ());
    let cond = g.constant::<bool>(&[], &[true]).unwrap();
    let result = g
        .branch(
            &cond,
            || g.constant::<f32>(&[], &[1.0f32]).unwrap(),
            || g.constant::<f32>(&[], &[2.0f32]).unwrap(),
        )
        .unwrap();
    let f = g.finish("test", &[result.value()]);
    let if_step = f
        .steps
        .iter()
        .find(|s| matches!(s.op, Op::If))
        .expect("should have an If step");
    for owned in &if_step.functions {
        assert!(
            owned.regions.is_empty(),
            "owned If function must have no regions of its own"
        );
        assert!(
            owned.sizes.is_empty(),
            "owned If function must have no sizes of its own"
        );
    }
}

// [compute::ir::Step.1]
#[test]
fn owned_function_steps_have_root_region() {
    let g = Graph::new();
    let buf = g.input::<f32>(Shape::fixed(&[4]));
    // Map inside a non-ROOT region: the Map step belongs to region 1,
    // but the steps INSIDE the kernel function must have region ROOT.
    let mapped = g.region("r", Licence::Exact, || buf.map(&AbsKernel));
    let f = g.finish("test", &[mapped.value()]);
    let map_step = f
        .steps
        .iter()
        .find(|s| matches!(s.op, Op::Map))
        .expect("should have a Map step");
    // The Map step itself belongs to the "r" region
    assert_eq!(
        map_step.region,
        RegionId(1),
        "Map step should belong to region 1 (inside 'r')"
    );
    // But every step inside the owned kernel function must have region ROOT
    let owned = &map_step.functions[0];
    assert!(
        !owned.steps.is_empty(),
        "kernel function should have at least one step (the Abs intrinsic)"
    );
    for step in &owned.steps {
        assert_eq!(
            step.region,
            Function::ROOT,
            "steps in an owned function must have region ROOT (not the owner's region)"
        );
    }
}

// [compute::ir::Step.1] - verify for Op::If owned functions as well
#[test]
fn owned_if_function_steps_have_root_region() {
    let g = Graph::new();
    let cond = g.constant::<bool>(&[], &[true]).unwrap();
    // Add the If step inside a non-ROOT region
    let result = g.region("r", Licence::Exact, || {
        g.branch(
            &cond,
            // Add a constant inside the then-closure so there is a step in the owned function
            || g.constant::<f32>(&[], &[1.0f32]).unwrap(),
            || g.constant::<f32>(&[], &[2.0f32]).unwrap(),
        )
        .unwrap()
    });
    let f = g.finish("test", &[result.value()]);
    let if_step = f
        .steps
        .iter()
        .find(|s| matches!(s.op, Op::If))
        .expect("should have an If step");
    assert_eq!(
        if_step.region,
        RegionId(1),
        "If step should belong to region 1 (inside 'r')"
    );
    for owned in &if_step.functions {
        for step in &owned.steps {
            assert_eq!(
                step.region,
                Function::ROOT,
                "steps in an owned If function must have region ROOT"
            );
        }
    }
}
