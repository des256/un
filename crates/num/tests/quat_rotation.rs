use num::{Quat, Vec3};

// ── from_axis_angle ───────────────────────────────────────────────────────────

// [num::Quat::from_axis_angle.1]
// At angle 0: sin(0)=0 and cos(0)=1 exactly ([num::Float.8]).
#[test]
fn from_axis_angle_zero_angle_exact() {
    let q = Quat::<f64>::from_axis_angle(Vec3::X, 0.0_f64);
    assert_eq!(q.x, 0.0_f64, "x");
    assert_eq!(q.y, 0.0_f64, "y");
    assert_eq!(q.z, 0.0_f64, "z");
    assert_eq!(q.w, 1.0_f64, "w");
}

// [num::Quat::from_axis_angle.1]
// x = axis.x * s, y = axis.y * s, z = axis.z * s, w = cos(radians/2);
// zero components are exact (0 * s = 0), non-zero within transcendental tolerance.
#[test]
fn from_axis_angle_components_x_axis_f32() {
    let angle = std::f32::consts::FRAC_PI_4;
    let h = angle / 2.0_f32;
    let s = h.sin();
    let c = h.cos();
    let q = Quat::<f32>::from_axis_angle(Vec3::X, angle);
    // axis.x = 1
    assert!(
        (q.x - s).abs() <= 4.0_f32 * f32::EPSILON * s.abs(),
        "x: {} vs {}",
        q.x,
        s
    );
    // axis.y = 0
    assert_eq!(q.y, 0.0_f32, "y");
    // axis.z = 0
    assert_eq!(q.z, 0.0_f32, "z");
    assert!(
        (q.w - c).abs() <= 4.0_f32 * f32::EPSILON * c.abs(),
        "w: {} vs {}",
        q.w,
        c
    );
}

// [num::Quat::from_axis_angle.1]
// All three axis components non-zero.
#[test]
fn from_axis_angle_all_components_nonzero_f64() {
    let angle = std::f64::consts::PI / 3.0;
    let axis = Vec3 {
        x: 1.0_f64,
        y: 2.0_f64,
        z: 3.0_f64,
    };
    let h = angle / 2.0;
    let s = h.sin();
    let c = h.cos();
    let q = Quat::from_axis_angle(axis, angle);
    let ex = axis.x * s;
    let ey = axis.y * s;
    let ez = axis.z * s;
    assert!(
        (q.x - ex).abs() <= 4.0 * f64::EPSILON * ex.abs(),
        "x: {} vs {}",
        q.x,
        ex
    );
    assert!(
        (q.y - ey).abs() <= 4.0 * f64::EPSILON * ey.abs(),
        "y: {} vs {}",
        q.y,
        ey
    );
    assert!(
        (q.z - ez).abs() <= 4.0 * f64::EPSILON * ez.abs(),
        "z: {} vs {}",
        q.z,
        ez
    );
    assert!(
        (q.w - c).abs() <= 4.0 * f64::EPSILON * c.abs(),
        "w: {} vs {}",
        q.w,
        c
    );
}

// [num::Quat::from_axis_angle.2]
// Axis is used as given: doubling axis.x doubles result.x while w is unchanged.
#[test]
fn from_axis_angle_unnormalized_axis_is_used_as_given() {
    let angle = std::f64::consts::FRAC_PI_4;
    let q_unit = Quat::<f64>::from_axis_angle(
        Vec3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
        angle,
    );
    let q_double = Quat::<f64>::from_axis_angle(
        Vec3 {
            x: 2.0,
            y: 0.0,
            z: 0.0,
        },
        angle,
    );
    // w does not depend on the axis
    let tol_w = 4.0 * f64::EPSILON * q_unit.w.abs();
    assert!(
        (q_double.w - q_unit.w).abs() <= tol_w,
        "w: {} vs {}",
        q_double.w,
        q_unit.w
    );
    // x should be scaled by 2, not clamped to the unit-axis result
    assert_ne!(
        q_double.x, q_unit.x,
        "axis was normalized when it should not be"
    );
    let tol_x = 4.0 * f64::EPSILON * (2.0 * q_unit.x).abs();
    assert!(
        (q_double.x - 2.0 * q_unit.x).abs() <= tol_x,
        "x: {} vs 2*{}",
        q_double.x,
        q_unit.x
    );
}

// ── to_axis_angle ─────────────────────────────────────────────────────────────

// [num::Quat::to_axis_angle.1]
// s = sqrt(0) = 0 → returns (Vec3::X, 0).
#[test]
fn to_axis_angle_zero_s_returns_x_axis_zero_angle() {
    let q = Quat::<f32>::IDENTITY;
    let (axis, angle) = q.to_axis_angle();
    assert_eq!(axis, Vec3::<f32>::X, "axis");
    assert_eq!(angle, 0.0_f32, "angle");
}

// [num::Quat::to_axis_angle.1]
// Zero path triggered by s=0 regardless of w.
#[test]
fn to_axis_angle_zero_s_negative_w() {
    let q = Quat::<f64> {
        x: 0.0,
        y: 0.0,
        z: 0.0,
        w: -1.0,
    };
    let (axis, angle) = q.to_axis_angle();
    assert_eq!(axis, Vec3::<f64>::X, "axis");
    assert_eq!(angle, 0.0_f64, "angle");
}

// [num::Quat::to_axis_angle.1]
// z=1, w=0: s=1 exactly, axis=(0,0,1), angle=2*atan2(1,0).
#[test]
fn to_axis_angle_z1_w0() {
    let q = Quat::<f64> {
        x: 0.0,
        y: 0.0,
        z: 1.0,
        w: 0.0,
    };
    let (axis, angle) = q.to_axis_angle();
    // Division by s=1 is exact; axis components are exact
    assert_eq!(axis.x, 0.0_f64, "axis.x");
    assert_eq!(axis.y, 0.0_f64, "axis.y");
    assert_eq!(axis.z, 1.0_f64, "axis.z");
    // angle = 2 * atan2(1.0, 0.0); both sides compute the same atan2 call
    let expected_angle = 2.0_f64 * 1.0_f64.atan2(0.0_f64);
    assert_eq!(angle, expected_angle, "angle");
}

// [num::Quat::to_axis_angle.1]
// General case: axis = (x/s, y/s, z/s), angle = 2 * s.atan2(w).
#[test]
fn to_axis_angle_components_match_formula() {
    let q = Quat::<f64> {
        x: 2.0,
        y: 1.0,
        z: 2.0,
        w: 0.5,
    };
    let s = (q.x * q.x + q.y * q.y + q.z * q.z).sqrt();
    let (axis, angle) = q.to_axis_angle();
    // axis components are ratios (one sqrt, then division — no additional transcendental)
    // allow 2 ULP of rounding
    let tol = 8.0 * f64::EPSILON;
    assert!(
        (axis.x - q.x / s).abs() <= tol * (q.x / s).abs(),
        "axis.x: {} vs {}",
        axis.x,
        q.x / s
    );
    assert!(
        (axis.y - q.y / s).abs() <= tol * (q.y / s).abs(),
        "axis.y: {} vs {}",
        axis.y,
        q.y / s
    );
    assert!(
        (axis.z - q.z / s).abs() <= tol * (q.z / s).abs(),
        "axis.z: {} vs {}",
        axis.z,
        q.z / s
    );
    // angle = 2 * s.atan2(w)
    let expected_angle = 2.0 * s.atan2(q.w);
    let tol_angle = 4.0 * f64::EPSILON * expected_angle.abs();
    assert!(
        (angle - expected_angle).abs() <= tol_angle,
        "angle: {} vs {}",
        angle,
        expected_angle
    );
}

// ── from_rotation_x ──────────────────────────────────────────────────────────

// [num::Quat::from_rotation_x.1]
#[test]
fn from_rotation_x_equals_from_axis_angle_x() {
    for angle in [
        0.0_f32,
        std::f32::consts::FRAC_PI_4,
        std::f32::consts::FRAC_PI_2,
        1.0_f32,
    ] {
        let expected = Quat::from_axis_angle(Vec3::<f32>::X, angle);
        let got = Quat::from_rotation_x(angle);
        assert_eq!(got.x, expected.x, "x at {angle}");
        assert_eq!(got.y, expected.y, "y at {angle}");
        assert_eq!(got.z, expected.z, "z at {angle}");
        assert_eq!(got.w, expected.w, "w at {angle}");
    }
}

// ── from_rotation_y ──────────────────────────────────────────────────────────

// [num::Quat::from_rotation_y.1]
#[test]
fn from_rotation_y_equals_from_axis_angle_y() {
    for angle in [
        0.0_f32,
        std::f32::consts::FRAC_PI_4,
        std::f32::consts::FRAC_PI_2,
        1.0_f32,
    ] {
        let expected = Quat::from_axis_angle(Vec3::<f32>::Y, angle);
        let got = Quat::from_rotation_y(angle);
        assert_eq!(got.x, expected.x, "x at {angle}");
        assert_eq!(got.y, expected.y, "y at {angle}");
        assert_eq!(got.z, expected.z, "z at {angle}");
        assert_eq!(got.w, expected.w, "w at {angle}");
    }
}

// ── from_rotation_z ──────────────────────────────────────────────────────────

// [num::Quat::from_rotation_z.1]
#[test]
fn from_rotation_z_equals_from_axis_angle_z() {
    for angle in [
        0.0_f32,
        std::f32::consts::FRAC_PI_4,
        std::f32::consts::FRAC_PI_2,
        1.0_f32,
    ] {
        let expected = Quat::from_axis_angle(Vec3::<f32>::Z, angle);
        let got = Quat::from_rotation_z(angle);
        assert_eq!(got.x, expected.x, "x at {angle}");
        assert_eq!(got.y, expected.y, "y at {angle}");
        assert_eq!(got.z, expected.z, "z at {angle}");
        assert_eq!(got.w, expected.w, "w at {angle}");
    }
}

// ── lerp ──────────────────────────────────────────────────────────────────────

// [num::Quat::lerp.1]
// Each component equals self_c * (1 - t) + other_c * t (pure arithmetic, exact).
#[test]
fn lerp_formula_exact() {
    let a = Quat::<f64> {
        x: 1.0,
        y: -2.0,
        z: 3.0,
        w: -4.0,
    };
    let b = Quat::<f64> {
        x: 5.0,
        y: 6.0,
        z: -7.0,
        w: 8.0,
    };
    for t in [0.0_f64, 0.25, 0.5, 0.75, 1.0] {
        let r = a.lerp(b, t);
        assert_eq!(r.x, a.x * (1.0 - t) + b.x * t, "x at t={t}");
        assert_eq!(r.y, a.y * (1.0 - t) + b.y * t, "y at t={t}");
        assert_eq!(r.z, a.z * (1.0 - t) + b.z * t, "z at t={t}");
        assert_eq!(r.w, a.w * (1.0 - t) + b.w * t, "w at t={t}");
    }
}

// [num::Quat::lerp.2]
// lerp does not normalize: the result length matches the un-normalized formula.
#[test]
fn lerp_does_not_normalize() {
    // Two orthogonal unit quaternions; their lerp midpoint has length^2 = 0.5, not 1.
    let a = Quat::<f64> {
        x: 0.0,
        y: 0.0,
        z: 0.0,
        w: 1.0,
    };
    let b = Quat::<f64> {
        x: 1.0,
        y: 0.0,
        z: 0.0,
        w: 0.0,
    };
    let r = a.lerp(b, 0.5_f64);
    // Formula: (0.5, 0, 0, 0.5) — length = sqrt(0.5), not 1
    assert_eq!(r.x, a.x * 0.5 + b.x * 0.5, "x");
    assert_eq!(r.y, a.y * 0.5 + b.y * 0.5, "y");
    assert_eq!(r.z, a.z * 0.5 + b.z * 0.5, "z");
    assert_eq!(r.w, a.w * 0.5 + b.w * 0.5, "w");
    let len_sq = r.x * r.x + r.y * r.y + r.z * r.z + r.w * r.w;
    // 0.5 ≠ 1.0: confirms the result was not normalized
    assert!(
        (len_sq - 0.5_f64).abs() < 1e-14,
        "length_squared {} should be 0.5 (not 1.0)",
        len_sq
    );
}

// ── slerp ─────────────────────────────────────────────────────────────────────

// [num::Quat::slerp.1]
// When sin(a) = 0 (d = 1 after clamp → a = 0 → s = 0), returns self.
#[test]
fn slerp_identical_quaternions_returns_self() {
    let q = Quat::<f64> {
        x: 0.0,
        y: 0.0,
        z: 0.0,
        w: 1.0,
    };
    // dot(q, q) = 1 → d = 1 → a = acos(1) = 0 → s = sin(0) = 0 → return self
    let r = q.slerp(q, 0.4_f64);
    assert_eq!(r.x, q.x, "x");
    assert_eq!(r.y, q.y, "y");
    assert_eq!(r.z, q.z, "z");
    assert_eq!(r.w, q.w, "w");
}

// [num::Quat::slerp.1]
// Sign correction: dot < 0 → negate d and other before computing.
// q and -q: after correction, d = 1, a = 0, s = 0, returns self.
#[test]
fn slerp_sign_correction_negative_dot() {
    let q = Quat::<f64> {
        x: 0.0,
        y: 0.0,
        z: 0.0,
        w: 1.0,
    };
    let neg_q = Quat::<f64> {
        x: 0.0,
        y: 0.0,
        z: 0.0,
        w: -1.0,
    };
    // dot(q, neg_q) = -1 < 0 → d = 1, b = -neg_q = q → a = 0, s = 0 → return self
    let r = q.slerp(neg_q, 0.5_f64);
    assert_eq!(r.x, q.x, "x");
    assert_eq!(r.y, q.y, "y");
    assert_eq!(r.z, q.z, "z");
    assert_eq!(r.w, q.w, "w");
}

// [num::Quat::slerp.1]
// General case: formula self*(sin((1-t)*a)/s) + b*(sin(t*a)/s).
#[test]
fn slerp_general_formula_f64() {
    // IDENTITY and a 90-degree rotation around Z
    let q1 = Quat::<f64> {
        x: 0.0,
        y: 0.0,
        z: 0.0,
        w: 1.0,
    };
    let h = std::f64::consts::FRAC_PI_2 / 2.0;
    let q2 = Quat::<f64> {
        x: 0.0,
        y: 0.0,
        z: h.sin(),
        w: h.cos(),
    };
    let t = 0.25_f64;
    let r = q1.slerp(q2, t);

    // Reference via spec formula
    let mut d = q1.x * q2.x + q1.y * q2.y + q1.z * q2.z + q1.w * q2.w;
    let b;
    if d < 0.0 {
        d = -d;
        b = Quat {
            x: -q2.x,
            y: -q2.y,
            z: -q2.z,
            w: -q2.w,
        };
    } else {
        b = q2;
    }
    let a = d.clamp(-1.0, 1.0).acos();
    let s = a.sin();
    let expected = if s == 0.0 {
        q1
    } else {
        let c1 = ((1.0 - t) * a).sin() / s;
        let c2 = (t * a).sin() / s;
        Quat {
            x: q1.x * c1 + b.x * c2,
            y: q1.y * c1 + b.y * c2,
            z: q1.z * c1 + b.z * c2,
            w: q1.w * c1 + b.w * c2,
        }
    };

    // Multiple transcendentals accumulate; use a tolerance larger than single 4*EPSILON
    let tol = 1e-12_f64;
    assert!(
        (r.x - expected.x).abs() <= tol,
        "x: {} vs {}",
        r.x,
        expected.x
    );
    assert!(
        (r.y - expected.y).abs() <= tol,
        "y: {} vs {}",
        r.y,
        expected.y
    );
    assert!(
        (r.z - expected.z).abs() <= tol,
        "z: {} vs {}",
        r.z,
        expected.z
    );
    assert!(
        (r.w - expected.w).abs() <= tol,
        "w: {} vs {}",
        r.w,
        expected.w
    );
}

// [num::Quat::slerp.1]
// Sign correction causes the shorter-arc path: slerp(q1, pos_q2, t) equals
// slerp(q1, neg_q2, t) because neg_q2 has negative dot and is negated first.
#[test]
fn slerp_sign_correction_shorter_arc() {
    let q1 = Quat::<f64> {
        x: 0.0,
        y: 0.0,
        z: 0.0,
        w: 1.0,
    };
    let h = std::f64::consts::FRAC_PI_2 / 2.0;
    let pos_q2 = Quat::<f64> {
        x: 0.0,
        y: 0.0,
        z: h.sin(),
        w: h.cos(),
    };
    // neg_q2 is the antipodal quaternion; dot(q1, neg_q2) < 0
    let neg_q2 = Quat::<f64> {
        x: 0.0,
        y: 0.0,
        z: -h.sin(),
        w: -h.cos(),
    };
    let t = 0.5_f64;
    let r_pos = q1.slerp(pos_q2, t);
    let r_neg = q1.slerp(neg_q2, t);
    // After sign correction, slerp towards neg_q2 is the same path as towards pos_q2
    let tol = 1e-12_f64;
    assert!(
        (r_pos.x - r_neg.x).abs() <= tol,
        "x: {} vs {}",
        r_pos.x,
        r_neg.x
    );
    assert!(
        (r_pos.y - r_neg.y).abs() <= tol,
        "y: {} vs {}",
        r_pos.y,
        r_neg.y
    );
    assert!(
        (r_pos.z - r_neg.z).abs() <= tol,
        "z: {} vs {}",
        r_pos.z,
        r_neg.z
    );
    assert!(
        (r_pos.w - r_neg.w).abs() <= tol,
        "w: {} vs {}",
        r_pos.w,
        r_neg.w
    );
}
