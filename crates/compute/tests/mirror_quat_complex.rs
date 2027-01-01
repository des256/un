use compute::{
    ir::{Intrinsic, Op, ValueId},
    kernel::{Builder, Sym},
};
use num::{Complex, Mat3x3, Quat, Vec3, Vec4};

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
// Quaternion field accessors
// [compute::kernel::Sym.12]
// ─────────────────────────────────────────────────────────────

// [compute::kernel::Sym.12]
#[test]
fn quat_field_x_adds_field_0() {
    let b = Builder::new();
    let q = b.param::<Quat<f32>>();
    let f = b.finish("t", q.x());
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Field(0));
    assert_eq!(s.inputs, vec![ValueId(0)]);
}

// [compute::kernel::Sym.12]
#[test]
fn quat_field_y_adds_field_1() {
    let b = Builder::new();
    let q = b.param::<Quat<f32>>();
    let f = b.finish("t", q.y());
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Field(1));
    assert_eq!(s.inputs, vec![ValueId(0)]);
}

// [compute::kernel::Sym.12]
#[test]
fn quat_field_z_adds_field_2() {
    let b = Builder::new();
    let q = b.param::<Quat<f32>>();
    let f = b.finish("t", q.z());
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Field(2));
    assert_eq!(s.inputs, vec![ValueId(0)]);
}

// [compute::kernel::Sym.12]
#[test]
fn quat_field_w_adds_field_3() {
    let b = Builder::new();
    let q = b.param::<Quat<f32>>();
    let f = b.finish("t", q.w());
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Field(3));
    assert_eq!(s.inputs, vec![ValueId(0)]);
}

// [compute::kernel::Sym.12]
#[test]
fn quat_fields_xyzw_have_distinct_indices() {
    let bx = Builder::new();
    let qx = bx.param::<Quat<f32>>();
    let fx = bx.finish("tx", qx.x());
    let ix = match fx.steps[0].op {
        Op::Field(i) => i,
        _ => panic!("expected Op::Field for x"),
    };

    let by = Builder::new();
    let qy = by.param::<Quat<f32>>();
    let fy = by.finish("ty", qy.y());
    let iy = match fy.steps[0].op {
        Op::Field(i) => i,
        _ => panic!("expected Op::Field for y"),
    };

    let bz = Builder::new();
    let qz = bz.param::<Quat<f32>>();
    let fz = bz.finish("tz", qz.z());
    let iz = match fz.steps[0].op {
        Op::Field(i) => i,
        _ => panic!("expected Op::Field for z"),
    };

    let bw = Builder::new();
    let qw = bw.param::<Quat<f32>>();
    let fw = bw.finish("tw", qw.w());
    let iw = match fw.steps[0].op {
        Op::Field(i) => i,
        _ => panic!("expected Op::Field for w"),
    };

    // All four indices must be distinct
    let indices = [ix, iy, iz, iw];
    for i in 0..4 {
        for j in (i + 1)..4 {
            assert_ne!(
                indices[i], indices[j],
                "field indices {i} and {j} must differ"
            );
        }
    }
}

// ─────────────────────────────────────────────────────────────
// Quaternion associated functions (constructors)
// [compute::ir::Intrinsic.1] + [compute::kernel::Sym.6]
// ─────────────────────────────────────────────────────────────

// [compute::ir::Intrinsic.1]
#[test]
fn quat_from_vec4_adds_intrinsic_from_vec4() {
    let b = Builder::new();
    let v = b.param::<Vec4<f32>>(); // ValueId(0)
    let q: Sym<Quat<f32>> = Sym::from_vec4(v);
    let f = b.finish("t", q);
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Intrinsic(Intrinsic::FromVec4));
    assert_eq!(s.inputs, vec![ValueId(0)]);
    assert_eq!(Intrinsic::FromVec4.name(), "from_vec4");
}

// [compute::ir::Intrinsic.1]
#[test]
fn quat_from_axis_angle_adds_intrinsic_from_axis_angle() {
    let b = Builder::new();
    let axis = b.param::<Vec3<f32>>(); // ValueId(0)
    let radians = b.param::<f32>(); // ValueId(1)
    let q = <Sym<Quat<f32>>>::from_axis_angle(axis, radians);
    let f = b.finish("t", q);
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Intrinsic(Intrinsic::FromAxisAngle));
    assert_eq!(s.inputs, vec![ValueId(0), ValueId(1)]);
    assert_eq!(Intrinsic::FromAxisAngle.name(), "from_axis_angle");
}

// [compute::ir::Intrinsic.1]
#[test]
fn quat_from_rotation_x_adds_intrinsic_from_rotation_x() {
    let b = Builder::new();
    let r = b.param::<f32>(); // ValueId(0)
    let q = <Sym<Quat<f32>>>::from_rotation_x(r);
    let f = b.finish("t", q);
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Intrinsic(Intrinsic::FromRotationX));
    assert_eq!(s.inputs, vec![ValueId(0)]);
    assert_eq!(Intrinsic::FromRotationX.name(), "from_rotation_x");
}

// [compute::ir::Intrinsic.1]
#[test]
fn quat_from_rotation_y_adds_intrinsic_from_rotation_y() {
    let b = Builder::new();
    let r = b.param::<f32>(); // ValueId(0)
    let q = <Sym<Quat<f32>>>::from_rotation_y(r);
    let f = b.finish("t", q);
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Intrinsic(Intrinsic::FromRotationY));
    assert_eq!(s.inputs, vec![ValueId(0)]);
    assert_eq!(Intrinsic::FromRotationY.name(), "from_rotation_y");
}

// [compute::ir::Intrinsic.1]
#[test]
fn quat_from_rotation_z_adds_intrinsic_from_rotation_z() {
    let b = Builder::new();
    let r = b.param::<f32>(); // ValueId(0)
    let q = <Sym<Quat<f32>>>::from_rotation_z(r);
    let f = b.finish("t", q);
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Intrinsic(Intrinsic::FromRotationZ));
    assert_eq!(s.inputs, vec![ValueId(0)]);
    assert_eq!(Intrinsic::FromRotationZ.name(), "from_rotation_z");
}

// [compute::ir::Intrinsic.1]
#[test]
fn quat_from_mat3x3_adds_intrinsic_from_mat3x3() {
    let b = Builder::new();
    let m = b.param::<Mat3x3<f32>>(); // ValueId(0)
    let q = <Sym<Quat<f32>>>::from_mat3x3(m);
    let f = b.finish("t", q);
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Intrinsic(Intrinsic::FromMat3x3));
    assert_eq!(s.inputs, vec![ValueId(0)]);
    assert_eq!(Intrinsic::FromMat3x3.name(), "from_mat3x3");
}

// ─────────────────────────────────────────────────────────────
// Quaternion methods
// [compute::ir::Intrinsic.1] + [compute::kernel::Sym.5]
// ─────────────────────────────────────────────────────────────

// [compute::ir::Intrinsic.1]
#[test]
fn quat_to_vec4_adds_intrinsic_to_vec4() {
    let b = Builder::new();
    let q = b.param::<Quat<f32>>(); // ValueId(0)
    let v = q.to_vec4();
    let f = b.finish("t", v);
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Intrinsic(Intrinsic::ToVec4));
    assert_eq!(s.inputs, vec![ValueId(0)]);
    assert_eq!(Intrinsic::ToVec4.name(), "to_vec4");
}

// [compute::ir::Intrinsic.1]
#[test]
fn quat_to_mat3x3_adds_intrinsic_to_mat3x3() {
    let b = Builder::new();
    let q = b.param::<Quat<f32>>(); // ValueId(0)
    let m = q.to_mat3x3();
    let f = b.finish("t", m);
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Intrinsic(Intrinsic::ToMat3x3));
    assert_eq!(s.inputs, vec![ValueId(0)]);
    assert_eq!(Intrinsic::ToMat3x3.name(), "to_mat3x3");
}

// [compute::ir::Intrinsic.1]
#[test]
fn quat_to_mat4x4_adds_intrinsic_to_mat4x4() {
    let b = Builder::new();
    let q = b.param::<Quat<f32>>(); // ValueId(0)
    let m = q.to_mat4x4();
    let f = b.finish("t", m);
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Intrinsic(Intrinsic::ToMat4x4));
    assert_eq!(s.inputs, vec![ValueId(0)]);
    assert_eq!(Intrinsic::ToMat4x4.name(), "to_mat4x4");
}

// [compute::ir::Intrinsic.1]
#[test]
fn quat_dot_adds_intrinsic_dot() {
    let b = Builder::new();
    let a = b.param::<Quat<f32>>(); // ValueId(0)
    let c = b.param::<Quat<f32>>(); // ValueId(1)
    let d = a.dot(c);
    let f = b.finish("t", d);
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Intrinsic(Intrinsic::Dot));
    assert_eq!(s.inputs, vec![ValueId(0), ValueId(1)]);
    assert_eq!(Intrinsic::Dot.name(), "dot");
}

// [compute::ir::Intrinsic.1]
#[test]
fn quat_length_adds_intrinsic_length() {
    let b = Builder::new();
    let q = b.param::<Quat<f32>>(); // ValueId(0)
    let l = q.length();
    let f = b.finish("t", l);
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Intrinsic(Intrinsic::Length));
    assert_eq!(s.inputs, vec![ValueId(0)]);
    assert_eq!(Intrinsic::Length.name(), "length");
}

// [compute::ir::Intrinsic.1]
#[test]
fn quat_length_squared_adds_intrinsic_length_squared() {
    let b = Builder::new();
    let q = b.param::<Quat<f32>>(); // ValueId(0)
    let ls = q.length_squared();
    let f = b.finish("t", ls);
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Intrinsic(Intrinsic::LengthSquared));
    assert_eq!(s.inputs, vec![ValueId(0)]);
    assert_eq!(Intrinsic::LengthSquared.name(), "length_squared");
}

// [compute::ir::Intrinsic.1]
#[test]
fn quat_normalize_adds_intrinsic_normalize() {
    let b = Builder::new();
    let q = b.param::<Quat<f32>>(); // ValueId(0)
    let n = q.normalize();
    let f = b.finish("t", n);
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Intrinsic(Intrinsic::Normalize));
    assert_eq!(s.inputs, vec![ValueId(0)]);
    assert_eq!(Intrinsic::Normalize.name(), "normalize");
}

// [compute::ir::Intrinsic.1]
#[test]
fn quat_conj_adds_intrinsic_conj() {
    let b = Builder::new();
    let q = b.param::<Quat<f32>>(); // ValueId(0)
    let c = q.conj();
    let f = b.finish("t", c);
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Intrinsic(Intrinsic::Conj));
    assert_eq!(s.inputs, vec![ValueId(0)]);
    assert_eq!(Intrinsic::Conj.name(), "conj");
}

// [compute::ir::Intrinsic.1]
#[test]
fn quat_inverse_adds_intrinsic_inverse() {
    let b = Builder::new();
    let q = b.param::<Quat<f32>>(); // ValueId(0)
    let inv = q.inverse();
    let f = b.finish("t", inv);
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Intrinsic(Intrinsic::Inverse));
    assert_eq!(s.inputs, vec![ValueId(0)]);
    assert_eq!(Intrinsic::Inverse.name(), "inverse");
}

// [compute::ir::Intrinsic.1]
#[test]
fn quat_lerp_adds_intrinsic_lerp() {
    let b = Builder::new();
    let a = b.param::<Quat<f32>>(); // ValueId(0)
    let other = b.param::<Quat<f32>>(); // ValueId(1)
    let t = b.param::<f32>(); // ValueId(2)
    let l = a.lerp(other, t);
    let f = b.finish("t", l);
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Intrinsic(Intrinsic::Lerp));
    assert_eq!(s.inputs, vec![ValueId(0), ValueId(1), ValueId(2)]);
    assert_eq!(Intrinsic::Lerp.name(), "lerp");
}

// [compute::ir::Intrinsic.1]
#[test]
fn quat_slerp_adds_intrinsic_slerp() {
    let b = Builder::new();
    let a = b.param::<Quat<f32>>(); // ValueId(0)
    let other = b.param::<Quat<f32>>(); // ValueId(1)
    let t = b.param::<f32>(); // ValueId(2)
    let sl = a.slerp(other, t);
    let f = b.finish("t", sl);
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Intrinsic(Intrinsic::Slerp));
    assert_eq!(s.inputs, vec![ValueId(0), ValueId(1), ValueId(2)]);
    assert_eq!(Intrinsic::Slerp.name(), "slerp");
}

// [compute::ir::Intrinsic.1]
#[test]
fn quat_is_nan_adds_intrinsic_is_nan() {
    let b = Builder::new();
    let q = b.param::<Quat<f32>>(); // ValueId(0)
    let result = q.is_nan();
    let f = b.finish("t", result);
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Intrinsic(Intrinsic::IsNan));
    assert_eq!(s.inputs, vec![ValueId(0)]);
    assert_eq!(Intrinsic::IsNan.name(), "is_nan");
}

// [compute::ir::Intrinsic.1]
#[test]
fn quat_is_finite_adds_intrinsic_is_finite() {
    let b = Builder::new();
    let q = b.param::<Quat<f32>>(); // ValueId(0)
    let result = q.is_finite();
    let f = b.finish("t", result);
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Intrinsic(Intrinsic::IsFinite));
    assert_eq!(s.inputs, vec![ValueId(0)]);
    assert_eq!(Intrinsic::IsFinite.name(), "is_finite");
}

// [compute::ir::Intrinsic.1]
#[test]
fn quat_to_axis_angle_adds_intrinsic_to_axis_angle_with_two_outputs() {
    let b = Builder::new();
    let q = b.param::<Quat<f32>>(); // ValueId(0)
    let (axis, _angle) = q.to_axis_angle();
    let f = b.finish("t", axis);
    // exactly one step
    assert_eq!(f.steps.len(), 1);
    let s = &f.steps[0];
    assert_eq!(s.op, Op::Intrinsic(Intrinsic::ToAxisAngle));
    assert_eq!(s.outputs.len(), 2);
    assert_eq!(s.inputs, vec![ValueId(0)]);
    assert_eq!(Intrinsic::ToAxisAngle.name(), "to_axis_angle");
}

// Finish with the angle half of the pair — both syms belong to the same step.
// [compute::ir::Intrinsic.1]
#[test]
fn quat_to_axis_angle_pair_both_outputs_are_accessible() {
    let b = Builder::new();
    let q = b.param::<Quat<f32>>();
    let (axis, angle) = q.to_axis_angle();
    // angle is the scalar; we can finish with it as well
    let f = b.finish("t", angle);
    assert_eq!(f.steps.len(), 1);
    assert_eq!(f.steps[0].op, Op::Intrinsic(Intrinsic::ToAxisAngle));
    // axis and angle are distinct values
    assert_ne!(axis.value(), angle.value());
}

// ─────────────────────────────────────────────────────────────
// Complex field accessors
// [compute::kernel::Sym.12]
// ─────────────────────────────────────────────────────────────

// [compute::kernel::Sym.12]
#[test]
fn complex_field_re_adds_field_0() {
    let b = Builder::new();
    let c = b.param::<Complex<f32>>();
    let f = b.finish("t", c.re());
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Field(0));
    assert_eq!(s.inputs, vec![ValueId(0)]);
}

// [compute::kernel::Sym.12]
#[test]
fn complex_field_im_adds_field_1() {
    let b = Builder::new();
    let c = b.param::<Complex<f32>>();
    let f = b.finish("t", c.im());
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Field(1));
    assert_eq!(s.inputs, vec![ValueId(0)]);
}

// [compute::kernel::Sym.12]
#[test]
fn complex_fields_re_im_have_distinct_indices() {
    let bre = Builder::new();
    let cre = bre.param::<Complex<f32>>();
    let fre = bre.finish("tre", cre.re());
    let ire = match fre.steps[0].op {
        Op::Field(i) => i,
        _ => panic!("expected Op::Field for re"),
    };

    let bim = Builder::new();
    let cim = bim.param::<Complex<f32>>();
    let fim = bim.finish("tim", cim.im());
    let iim = match fim.steps[0].op {
        Op::Field(i) => i,
        _ => panic!("expected Op::Field for im"),
    };

    assert_ne!(ire, iim);
}

// ─────────────────────────────────────────────────────────────
// Complex associated functions (constructors)
// [compute::ir::Intrinsic.1] + [compute::kernel::Sym.6]
// ─────────────────────────────────────────────────────────────

// [compute::ir::Intrinsic.1]
#[test]
fn complex_from_polar_adds_intrinsic_from_polar() {
    let b = Builder::new();
    let abs_s = b.param::<f32>(); // ValueId(0)
    let arg_s = b.param::<f32>(); // ValueId(1)
    let c: Sym<Complex<f32>> = Sym::from_polar(abs_s, arg_s);
    let f = b.finish("t", c);
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Intrinsic(Intrinsic::FromPolar));
    assert_eq!(s.inputs, vec![ValueId(0), ValueId(1)]);
    assert_eq!(Intrinsic::FromPolar.name(), "from_polar");
}

// ─────────────────────────────────────────────────────────────
// Complex methods
// [compute::ir::Intrinsic.1] + [compute::kernel::Sym.5]
// ─────────────────────────────────────────────────────────────

// [compute::ir::Intrinsic.1]
#[test]
fn complex_abs_adds_intrinsic_abs() {
    let b = Builder::new();
    let c = b.param::<Complex<f32>>(); // ValueId(0)
    let a = c.abs();
    let f = b.finish("t", a);
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Intrinsic(Intrinsic::Abs));
    assert_eq!(s.inputs, vec![ValueId(0)]);
    assert_eq!(Intrinsic::Abs.name(), "abs");
}

// [compute::ir::Intrinsic.1]
#[test]
fn complex_abs_squared_adds_intrinsic_abs_squared() {
    let b = Builder::new();
    let c = b.param::<Complex<f32>>(); // ValueId(0)
    let a = c.abs_squared();
    let f = b.finish("t", a);
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Intrinsic(Intrinsic::AbsSquared));
    assert_eq!(s.inputs, vec![ValueId(0)]);
    assert_eq!(Intrinsic::AbsSquared.name(), "abs_squared");
}

// [compute::ir::Intrinsic.1]
#[test]
fn complex_arg_adds_intrinsic_arg() {
    let b = Builder::new();
    let c = b.param::<Complex<f32>>(); // ValueId(0)
    let a = c.arg();
    let f = b.finish("t", a);
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Intrinsic(Intrinsic::Arg));
    assert_eq!(s.inputs, vec![ValueId(0)]);
    assert_eq!(Intrinsic::Arg.name(), "arg");
}

// [compute::ir::Intrinsic.1]
#[test]
fn complex_conj_adds_intrinsic_conj() {
    let b = Builder::new();
    let c = b.param::<Complex<f32>>(); // ValueId(0)
    let conj = c.conj();
    let f = b.finish("t", conj);
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Intrinsic(Intrinsic::Conj));
    assert_eq!(s.inputs, vec![ValueId(0)]);
    assert_eq!(Intrinsic::Conj.name(), "conj");
}

// [compute::ir::Intrinsic.1]
#[test]
fn complex_recip_adds_intrinsic_recip() {
    let b = Builder::new();
    let c = b.param::<Complex<f32>>(); // ValueId(0)
    let r = c.recip();
    let f = b.finish("t", r);
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Intrinsic(Intrinsic::Recip));
    assert_eq!(s.inputs, vec![ValueId(0)]);
    assert_eq!(Intrinsic::Recip.name(), "recip");
}

// [compute::ir::Intrinsic.1]
#[test]
fn complex_exp_adds_intrinsic_exp() {
    let b = Builder::new();
    let c = b.param::<Complex<f32>>(); // ValueId(0)
    let e = c.exp();
    let f = b.finish("t", e);
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Intrinsic(Intrinsic::Exp));
    assert_eq!(s.inputs, vec![ValueId(0)]);
    assert_eq!(Intrinsic::Exp.name(), "exp");
}

// [compute::ir::Intrinsic.1]
#[test]
fn complex_ln_adds_intrinsic_ln() {
    let b = Builder::new();
    let c = b.param::<Complex<f32>>(); // ValueId(0)
    let l = c.ln();
    let f = b.finish("t", l);
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Intrinsic(Intrinsic::Ln));
    assert_eq!(s.inputs, vec![ValueId(0)]);
    assert_eq!(Intrinsic::Ln.name(), "ln");
}

// [compute::ir::Intrinsic.1]
#[test]
fn complex_sqrt_adds_intrinsic_sqrt() {
    let b = Builder::new();
    let c = b.param::<Complex<f32>>(); // ValueId(0)
    let sq = c.sqrt();
    let f = b.finish("t", sq);
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Intrinsic(Intrinsic::Sqrt));
    assert_eq!(s.inputs, vec![ValueId(0)]);
    assert_eq!(Intrinsic::Sqrt.name(), "sqrt");
}

// [compute::ir::Intrinsic.1]
#[test]
fn complex_powf_adds_intrinsic_powf() {
    let b = Builder::new();
    let c = b.param::<Complex<f32>>(); // ValueId(0)
    let n = b.param::<f32>(); // ValueId(1)
    let p = c.powf(n);
    let f = b.finish("t", p);
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Intrinsic(Intrinsic::Powf));
    assert_eq!(s.inputs, vec![ValueId(0), ValueId(1)]);
    assert_eq!(Intrinsic::Powf.name(), "powf");
}

// [compute::ir::Intrinsic.1]
#[test]
fn complex_is_nan_adds_intrinsic_is_nan() {
    let b = Builder::new();
    let c = b.param::<Complex<f32>>(); // ValueId(0)
    let result = c.is_nan();
    let f = b.finish("t", result);
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Intrinsic(Intrinsic::IsNan));
    assert_eq!(s.inputs, vec![ValueId(0)]);
    assert_eq!(Intrinsic::IsNan.name(), "is_nan");
}

// [compute::ir::Intrinsic.1]
#[test]
fn complex_is_finite_adds_intrinsic_is_finite() {
    let b = Builder::new();
    let c = b.param::<Complex<f32>>(); // ValueId(0)
    let result = c.is_finite();
    let f = b.finish("t", result);
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Intrinsic(Intrinsic::IsFinite));
    assert_eq!(s.inputs, vec![ValueId(0)]);
    assert_eq!(Intrinsic::IsFinite.name(), "is_finite");
}

// [compute::ir::Intrinsic.1]
#[test]
fn complex_to_polar_adds_intrinsic_to_polar_with_two_outputs() {
    let b = Builder::new();
    let c = b.param::<Complex<f32>>(); // ValueId(0)
    let (abs_out, arg_out) = c.to_polar();
    let f = b.finish("t", abs_out);
    // exactly one step
    assert_eq!(f.steps.len(), 1);
    let s = &f.steps[0];
    assert_eq!(s.op, Op::Intrinsic(Intrinsic::ToPolar));
    assert_eq!(s.outputs.len(), 2);
    assert_eq!(s.inputs, vec![ValueId(0)]);
    assert_eq!(Intrinsic::ToPolar.name(), "to_polar");
    // both halves of the pair are different values
    assert_ne!(abs_out.value(), arg_out.value());
}

// ─────────────────────────────────────────────────────────────
// Intrinsic::name() for Quat/Complex-exclusive variants
// Directly verify the snake_case mapping per
// [compute::ir::Intrinsic::name.1] and [compute::ir::Intrinsic.1]
// ─────────────────────────────────────────────────────────────

// [compute::ir::Intrinsic.1]
#[test]
fn intrinsic_name_quat_exclusive_variants() {
    assert_eq!(Intrinsic::FromVec4.name(), "from_vec4");
    assert_eq!(Intrinsic::ToVec4.name(), "to_vec4");
    assert_eq!(Intrinsic::ToAxisAngle.name(), "to_axis_angle");
    assert_eq!(Intrinsic::ToMat4x4.name(), "to_mat4x4");
    assert_eq!(Intrinsic::Lerp.name(), "lerp");
    assert_eq!(Intrinsic::Slerp.name(), "slerp");
    assert_eq!(Intrinsic::Conj.name(), "conj");
}

// [compute::ir::Intrinsic.1]
#[test]
fn intrinsic_name_complex_exclusive_variants() {
    assert_eq!(Intrinsic::FromPolar.name(), "from_polar");
    assert_eq!(Intrinsic::ToPolar.name(), "to_polar");
    assert_eq!(Intrinsic::AbsSquared.name(), "abs_squared");
    assert_eq!(Intrinsic::Arg.name(), "arg");
}
