use compute::{
    ir::{Intrinsic, Op, ValueId},
    kernel::{Builder, Sym},
};
use num::{Vec2, Vec3, Vec4};

fn sole_step(f: &compute::ir::Function) -> &compute::ir::Step {
    assert_eq!(
        f.steps.len(),
        1,
        "expected exactly 1 step, got {}",
        f.steps.len()
    );
    &f.steps[0]
}

// ─────────────────────────────────────────────────────────────
// [compute::kernel::Sym.6]
// Associated functions (splat / select) on symbolic vectors add
// one Op::Intrinsic step; the first argument is a Sym.
// ─────────────────────────────────────────────────────────────

// [compute::kernel::Sym.6]
#[test]
fn sym6_splat_vec2_adds_intrinsic_splat() {
    let b = Builder::new();
    let n = b.param::<f32>();
    let v = Sym::<Vec2<f32>>::splat(n);
    let f = b.finish("t", v);
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Intrinsic(Intrinsic::Splat));
    assert_eq!(s.inputs, vec![ValueId(0)]);
}

// [compute::kernel::Sym.6]
#[test]
fn sym6_splat_vec3_adds_intrinsic_splat() {
    let b = Builder::new();
    let n = b.param::<f32>();
    let v = Sym::<Vec3<f32>>::splat(n);
    let f = b.finish("t", v);
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Intrinsic(Intrinsic::Splat));
    assert_eq!(s.inputs, vec![ValueId(0)]);
}

// [compute::kernel::Sym.6]
#[test]
fn sym6_splat_vec4_adds_intrinsic_splat() {
    let b = Builder::new();
    let n = b.param::<f32>();
    let v = Sym::<Vec4<f32>>::splat(n);
    let f = b.finish("t", v);
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Intrinsic(Intrinsic::Splat));
    assert_eq!(s.inputs, vec![ValueId(0)]);
}

// [compute::kernel::Sym.6]
#[test]
fn sym6_splat_input_is_the_scalar_sym() {
    let b = Builder::new();
    let n = b.param::<f32>();
    let v = Sym::<Vec2<f32>>::splat(n);
    let f = b.finish("t", v);
    assert_eq!(f.steps[0].inputs, vec![n.value()]);
}

// [compute::kernel::Sym.6]
#[test]
fn sym6_select_vec2_adds_intrinsic_select() {
    let b = Builder::new();
    let mask = b.param::<Vec2<bool>>();
    let a = b.param::<Vec2<f32>>();
    let c = b.param::<Vec2<f32>>();
    let v = Sym::<Vec2<f32>>::select(mask, a, c);
    let f = b.finish("t", v);
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Intrinsic(Intrinsic::Select));
    assert_eq!(s.inputs, vec![ValueId(0), ValueId(1), ValueId(2)]);
}

// [compute::kernel::Sym.6]
#[test]
fn sym6_select_vec3_adds_intrinsic_select() {
    let b = Builder::new();
    let mask = b.param::<Vec3<bool>>();
    let a = b.param::<Vec3<f32>>();
    let c = b.param::<Vec3<f32>>();
    let v = Sym::<Vec3<f32>>::select(mask, a, c);
    let f = b.finish("t", v);
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Intrinsic(Intrinsic::Select));
    assert_eq!(s.inputs, vec![ValueId(0), ValueId(1), ValueId(2)]);
}

// [compute::kernel::Sym.6]
#[test]
fn sym6_select_vec4_adds_intrinsic_select() {
    let b = Builder::new();
    let mask = b.param::<Vec4<bool>>();
    let a = b.param::<Vec4<f32>>();
    let c = b.param::<Vec4<f32>>();
    let v = Sym::<Vec4<f32>>::select(mask, a, c);
    let f = b.finish("t", v);
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Intrinsic(Intrinsic::Select));
    assert_eq!(s.inputs, vec![ValueId(0), ValueId(1), ValueId(2)]);
}

// [compute::kernel::Sym.6]
#[test]
fn sym6_select_host_operands_still_exactly_one_select_step() {
    // host operands for a/b add constant steps; there must still be exactly one Select step
    let b = Builder::new();
    let mask = b.param::<Vec2<bool>>();
    let v = Sym::<Vec2<f32>>::select(
        mask,
        Vec2 {
            x: 1.0f32,
            y: 2.0f32,
        },
        Vec2 {
            x: 3.0f32,
            y: 4.0f32,
        },
    );
    let f = b.finish("t", v);
    let n_select = f
        .steps
        .iter()
        .filter(|s| s.op == Op::Intrinsic(Intrinsic::Select))
        .count();
    assert_eq!(n_select, 1);
}

// ─────────────────────────────────────────────────────────────
// [compute::kernel::Sym.12]
// Field accessor methods on symbolic vectors add Op::Field.
// ─────────────────────────────────────────────────────────────

// [compute::kernel::Sym.12]
#[test]
fn sym12_vec2_x_adds_field_0() {
    let b = Builder::new();
    let v = b.param::<Vec2<f32>>();
    let f = b.finish("t", v.x());
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Field(0));
    assert_eq!(s.inputs, vec![ValueId(0)]);
}

// [compute::kernel::Sym.12]
#[test]
fn sym12_vec2_y_adds_field_1() {
    let b = Builder::new();
    let v = b.param::<Vec2<f32>>();
    let f = b.finish("t", v.y());
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Field(1));
    assert_eq!(s.inputs, vec![ValueId(0)]);
}

// [compute::kernel::Sym.12]
#[test]
fn sym12_vec2_x_y_have_distinct_indices() {
    let bx = Builder::new();
    let vx = bx.param::<Vec2<f32>>();
    let fx = bx.finish("tx", vx.x());
    let ix = match fx.steps[0].op {
        Op::Field(i) => i,
        _ => panic!("expected Op::Field"),
    };

    let by = Builder::new();
    let vy = by.param::<Vec2<f32>>();
    let fy = by.finish("ty", vy.y());
    let iy = match fy.steps[0].op {
        Op::Field(i) => i,
        _ => panic!("expected Op::Field"),
    };

    assert_ne!(ix, iy);
}

// [compute::kernel::Sym.12]
#[test]
fn sym12_vec3_x_adds_field_0() {
    let b = Builder::new();
    let v = b.param::<Vec3<f32>>();
    let f = b.finish("t", v.x());
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Field(0));
    assert_eq!(s.inputs, vec![ValueId(0)]);
}

// [compute::kernel::Sym.12]
#[test]
fn sym12_vec3_y_adds_field_1() {
    let b = Builder::new();
    let v = b.param::<Vec3<f32>>();
    let f = b.finish("t", v.y());
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Field(1));
    assert_eq!(s.inputs, vec![ValueId(0)]);
}

// [compute::kernel::Sym.12]
#[test]
fn sym12_vec3_z_adds_field_2() {
    let b = Builder::new();
    let v = b.param::<Vec3<f32>>();
    let f = b.finish("t", v.z());
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Field(2));
    assert_eq!(s.inputs, vec![ValueId(0)]);
}

// [compute::kernel::Sym.12]
#[test]
fn sym12_vec4_x_adds_field_0() {
    let b = Builder::new();
    let v = b.param::<Vec4<f32>>();
    let f = b.finish("t", v.x());
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Field(0));
    assert_eq!(s.inputs, vec![ValueId(0)]);
}

// [compute::kernel::Sym.12]
#[test]
fn sym12_vec4_y_adds_field_1() {
    let b = Builder::new();
    let v = b.param::<Vec4<f32>>();
    let f = b.finish("t", v.y());
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Field(1));
    assert_eq!(s.inputs, vec![ValueId(0)]);
}

// [compute::kernel::Sym.12]
#[test]
fn sym12_vec4_z_adds_field_2() {
    let b = Builder::new();
    let v = b.param::<Vec4<f32>>();
    let f = b.finish("t", v.z());
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Field(2));
    assert_eq!(s.inputs, vec![ValueId(0)]);
}

// [compute::kernel::Sym.12]
#[test]
fn sym12_vec4_w_adds_field_3() {
    let b = Builder::new();
    let v = b.param::<Vec4<f32>>();
    let f = b.finish("t", v.w());
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Field(3));
    assert_eq!(s.inputs, vec![ValueId(0)]);
}

// [compute::kernel::Sym.12]
#[test]
fn sym12_field_methods_return_scalar_sym_compile_check() {
    // compile-time check: field methods return Sym<T> for Sym<Vec*<T>>
    fn check_vec2(v: Sym<Vec2<f32>>) {
        let _x: Sym<f32> = v.x();
        let _y: Sym<f32> = v.y();
    }
    fn check_vec3(v: Sym<Vec3<f32>>) {
        let _x: Sym<f32> = v.x();
        let _y: Sym<f32> = v.y();
        let _z: Sym<f32> = v.z();
    }
    fn check_vec4(v: Sym<Vec4<f32>>) {
        let _x: Sym<f32> = v.x();
        let _y: Sym<f32> = v.y();
        let _z: Sym<f32> = v.z();
        let _w: Sym<f32> = v.w();
    }
    let b2 = Builder::new();
    check_vec2(b2.param::<Vec2<f32>>());
    let b3 = Builder::new();
    check_vec3(b3.param::<Vec3<f32>>());
    let b4 = Builder::new();
    check_vec4(b4.param::<Vec4<f32>>());
}

// [compute::kernel::Sym.12]
#[test]
fn sym12_field_step_input_is_the_vector_sym() {
    let b = Builder::new();
    let v = b.param::<Vec3<f32>>();
    let f = b.finish("t", v.y());
    // input to the Field step is the vector itself
    assert_eq!(f.steps[0].inputs, vec![v.value()]);
}

// ─────────────────────────────────────────────────────────────
// [compute::kernel::Sym.16]
// try_normalize on symbolic vectors returns a SymOption and adds
// one Op::Intrinsic(TryNormalize) step with two outputs.
// ─────────────────────────────────────────────────────────────

// [compute::kernel::Sym.16]
#[test]
fn sym16_try_normalize_vec2_adds_one_step_with_two_outputs() {
    let b = Builder::new();
    let v = b.param::<Vec2<f32>>();
    let opt = v.try_normalize();
    let f = b.finish("t", opt.unchecked());
    assert_eq!(f.steps.len(), 1);
    let step = &f.steps[0];
    assert_eq!(step.op, Op::Intrinsic(Intrinsic::TryNormalize));
    assert_eq!(step.outputs.len(), 2);
    assert_eq!(step.inputs, vec![ValueId(0)]);
}

// [compute::kernel::Sym.16]
#[test]
fn sym16_try_normalize_vec3_adds_one_step_with_two_outputs() {
    let b = Builder::new();
    let v = b.param::<Vec3<f32>>();
    let opt = v.try_normalize();
    let f = b.finish("t", opt.unchecked());
    assert_eq!(f.steps.len(), 1);
    let step = &f.steps[0];
    assert_eq!(step.op, Op::Intrinsic(Intrinsic::TryNormalize));
    assert_eq!(step.outputs.len(), 2);
    assert_eq!(step.inputs, vec![ValueId(0)]);
}

// [compute::kernel::Sym.16]
#[test]
fn sym16_try_normalize_vec4_adds_one_step_with_two_outputs() {
    let b = Builder::new();
    let v = b.param::<Vec4<f32>>();
    let opt = v.try_normalize();
    let f = b.finish("t", opt.unchecked());
    assert_eq!(f.steps.len(), 1);
    let step = &f.steps[0];
    assert_eq!(step.op, Op::Intrinsic(Intrinsic::TryNormalize));
    assert_eq!(step.outputs.len(), 2);
    assert_eq!(step.inputs, vec![ValueId(0)]);
}

// [compute::kernel::Sym.16]
#[test]
fn sym16_try_normalize_returns_sym_option_compile_check() {
    // compile-time: try_normalize() -> SymOption; is_some() -> Sym<bool>; unchecked() -> Sym<Vec*>
    fn check_vec2(v: Sym<Vec2<f32>>) {
        let opt = v.try_normalize();
        let _flag: Sym<bool> = opt.is_some();
        let _val: Sym<Vec2<f32>> = opt.unchecked();
    }
    fn check_vec3(v: Sym<Vec3<f32>>) {
        let opt = v.try_normalize();
        let _flag: Sym<bool> = opt.is_some();
        let _val: Sym<Vec3<f32>> = opt.unchecked();
    }
    fn check_vec4(v: Sym<Vec4<f32>>) {
        let opt = v.try_normalize();
        let _flag: Sym<bool> = opt.is_some();
        let _val: Sym<Vec4<f32>> = opt.unchecked();
    }
    let b2 = Builder::new();
    check_vec2(b2.param::<Vec2<f32>>());
    let b3 = Builder::new();
    check_vec3(b3.param::<Vec3<f32>>());
    let b4 = Builder::new();
    check_vec4(b4.param::<Vec4<f32>>());
}

// [compute::kernel::Sym.16]
#[test]
fn sym16_is_some_is_first_output_unchecked_is_second() {
    // The first output of TryNormalize is the bool flag (ValueId(1));
    // the second is the vector value (ValueId(2)).
    let b = Builder::new();
    let v = b.param::<Vec2<f32>>(); // param -> ValueId(0)
    let opt = v.try_normalize(); // step outputs: ValueId(1) bool, ValueId(2) Vec2<f32>
    assert_eq!(opt.is_some().value(), ValueId(1));
    assert_eq!(opt.unchecked().value(), ValueId(2));
}

// [compute::kernel::Sym.16]
#[test]
fn sym16_is_some_and_unchecked_are_different_values() {
    // The bool flag and the vector are two distinct values in the function.
    let b = Builder::new();
    let v = b.param::<Vec3<f32>>();
    let opt = v.try_normalize();
    assert_ne!(opt.is_some().value(), opt.unchecked().value());
}
