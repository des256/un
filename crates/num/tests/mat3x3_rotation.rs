use num::{Mat3x3, Matrix, Vec3};

// ── from_rotation_x ──────────────────────────────────────────────────────────

// [num::Mat3x3::from_rotation_x.1]
// At angle 0: sin(0)=0 and cos(0)=1 exactly ([num::Float.8]); all components exact.
#[test]
fn from_rotation_x_angle_zero_exact() {
    let m = Mat3x3::<f32>::from_rotation_x(0.0_f32);
    // col0 = (1, 0, 0)
    assert_eq!(m.column(0)[0], 1.0_f32, "col0.x");
    assert_eq!(m.column(0)[1], 0.0_f32, "col0.y");
    assert_eq!(m.column(0)[2], 0.0_f32, "col0.z");
    // col1 = (0, c, s) with c=1, s=0
    assert_eq!(m.column(1)[0], 0.0_f32, "col1.x");
    assert_eq!(m.column(1)[1], 1.0_f32, "col1.y = c");
    assert_eq!(m.column(1)[2], 0.0_f32, "col1.z = s");
    // col2 = (0, -s, c) with s=0, c=1
    assert_eq!(m.column(2)[0], 0.0_f32, "col2.x");
    assert_eq!(m.column(2)[1], 0.0_f32, "col2.y = -s");
    assert_eq!(m.column(2)[2], 1.0_f32, "col2.z = c");
}

// [num::Mat3x3::from_rotation_x.1]
// Structural literal zeros (col0, col1.x, col2.x) are exact for any angle.
// Angle-dependent components (c, s, -s) match the spec formula within transcendental tolerance.
#[test]
fn from_rotation_x_general_components_f32() {
    let angle = std::f32::consts::FRAC_PI_4;
    let c = angle.cos();
    let s = angle.sin();
    let tol_c = 4.0_f32 * f32::EPSILON * c.abs();
    let tol_s = 4.0_f32 * f32::EPSILON * s.abs();
    let m = Mat3x3::<f32>::from_rotation_x(angle);
    // col0 = (1, 0, 0) — literal constants
    assert_eq!(m.column(0)[0], 1.0_f32, "col0.x = 1");
    assert_eq!(m.column(0)[1], 0.0_f32, "col0.y = 0");
    assert_eq!(m.column(0)[2], 0.0_f32, "col0.z = 0");
    // col1 = (0, c, s)
    assert_eq!(m.column(1)[0], 0.0_f32, "col1.x = 0");
    assert!(
        (m.column(1)[1] - c).abs() <= tol_c,
        "col1.y = c: {} vs {c}",
        m.column(1)[1]
    );
    assert!(
        (m.column(1)[2] - s).abs() <= tol_s,
        "col1.z = s: {} vs {s}",
        m.column(1)[2]
    );
    // col2 = (0, -s, c)
    assert_eq!(m.column(2)[0], 0.0_f32, "col2.x = 0");
    assert!(
        (m.column(2)[1] - (-s)).abs() <= tol_s,
        "col2.y = -s: {} vs {}",
        m.column(2)[1],
        -s
    );
    assert!(
        (m.column(2)[2] - c).abs() <= tol_c,
        "col2.z = c: {} vs {c}",
        m.column(2)[2]
    );
}

// [num::Mat3x3::from_rotation_x.1]
// Signs: at PI/2, s≈+1 in col1.z and -s≈-1 in col2.y — distinguishes sign permutations.
#[test]
fn from_rotation_x_signs_at_pi_over_2() {
    let angle = std::f32::consts::FRAC_PI_2;
    let m = Mat3x3::<f32>::from_rotation_x(angle);
    let tol = 1e-6_f32;
    // col1.z = s ≈ +1 (positive)
    assert!(
        (m.column(1)[2] - 1.0).abs() < tol,
        "col1.z = s ≈ +1, got {}",
        m.column(1)[2]
    );
    // col2.y = -s ≈ -1 (negative)
    assert!(
        (m.column(2)[1] - (-1.0)).abs() < tol,
        "col2.y = -s ≈ -1, got {}",
        m.column(2)[1]
    );
    // col2.z = c ≈ 0
    assert!(
        m.column(2)[2].abs() < tol,
        "col2.z = c ≈ 0, got {}",
        m.column(2)[2]
    );
}

// [num::Mat3x3::from_rotation_x.1]
// f64 variant: formula holds at a general angle.
#[test]
fn from_rotation_x_general_components_f64() {
    let angle = std::f64::consts::FRAC_PI_4;
    let c = angle.cos();
    let s = angle.sin();
    let tol_c = 4.0_f64 * f64::EPSILON * c.abs();
    let tol_s = 4.0_f64 * f64::EPSILON * s.abs();
    let m = Mat3x3::<f64>::from_rotation_x(angle);
    assert_eq!(m.column(0)[0], 1.0_f64);
    assert_eq!(m.column(0)[1], 0.0_f64);
    assert_eq!(m.column(0)[2], 0.0_f64);
    assert_eq!(m.column(1)[0], 0.0_f64);
    assert!((m.column(1)[1] - c).abs() <= tol_c);
    assert!((m.column(1)[2] - s).abs() <= tol_s);
    assert_eq!(m.column(2)[0], 0.0_f64);
    assert!((m.column(2)[1] - (-s)).abs() <= tol_s);
    assert!((m.column(2)[2] - c).abs() <= tol_c);
}

// ── from_rotation_y ──────────────────────────────────────────────────────────

// [num::Mat3x3::from_rotation_y.1]
// At angle 0: all components exact.
#[test]
fn from_rotation_y_angle_zero_exact() {
    let m = Mat3x3::<f32>::from_rotation_y(0.0_f32);
    // col0 = (c, 0, -s) = (1, 0, 0)
    assert_eq!(m.column(0)[0], 1.0_f32, "col0.x = c");
    assert_eq!(m.column(0)[1], 0.0_f32, "col0.y = 0");
    assert_eq!(m.column(0)[2], 0.0_f32, "col0.z = -s");
    // col1 = (0, 1, 0)
    assert_eq!(m.column(1)[0], 0.0_f32, "col1.x");
    assert_eq!(m.column(1)[1], 1.0_f32, "col1.y");
    assert_eq!(m.column(1)[2], 0.0_f32, "col1.z");
    // col2 = (s, 0, c) = (0, 0, 1)
    assert_eq!(m.column(2)[0], 0.0_f32, "col2.x = s");
    assert_eq!(m.column(2)[1], 0.0_f32, "col2.y");
    assert_eq!(m.column(2)[2], 1.0_f32, "col2.z = c");
}

// [num::Mat3x3::from_rotation_y.1]
// Structural literal zeros (col0.y, col1.x, col1.z, col2.y) exact; others within tolerance.
#[test]
fn from_rotation_y_general_components_f32() {
    let angle = std::f32::consts::FRAC_PI_4;
    let c = angle.cos();
    let s = angle.sin();
    let tol_c = 4.0_f32 * f32::EPSILON * c.abs();
    let tol_s = 4.0_f32 * f32::EPSILON * s.abs();
    let m = Mat3x3::<f32>::from_rotation_y(angle);
    // col0 = (c, 0, -s)
    assert!(
        (m.column(0)[0] - c).abs() <= tol_c,
        "col0.x = c: {} vs {c}",
        m.column(0)[0]
    );
    assert_eq!(m.column(0)[1], 0.0_f32, "col0.y = 0");
    assert!(
        (m.column(0)[2] - (-s)).abs() <= tol_s,
        "col0.z = -s: {} vs {}",
        m.column(0)[2],
        -s
    );
    // col1 = (0, 1, 0)
    assert_eq!(m.column(1)[0], 0.0_f32, "col1.x = 0");
    assert_eq!(m.column(1)[1], 1.0_f32, "col1.y = 1");
    assert_eq!(m.column(1)[2], 0.0_f32, "col1.z = 0");
    // col2 = (s, 0, c)
    assert!(
        (m.column(2)[0] - s).abs() <= tol_s,
        "col2.x = s: {} vs {s}",
        m.column(2)[0]
    );
    assert_eq!(m.column(2)[1], 0.0_f32, "col2.y = 0");
    assert!(
        (m.column(2)[2] - c).abs() <= tol_c,
        "col2.z = c: {} vs {c}",
        m.column(2)[2]
    );
}

// [num::Mat3x3::from_rotation_y.1]
// Signs: at PI/2, s≈+1. col0.z = -s ≈ -1 and col2.x = s ≈ +1.
#[test]
fn from_rotation_y_signs_at_pi_over_2() {
    let angle = std::f32::consts::FRAC_PI_2;
    let m = Mat3x3::<f32>::from_rotation_y(angle);
    let tol = 1e-6_f32;
    // col0.z = -s ≈ -1
    assert!(
        (m.column(0)[2] - (-1.0)).abs() < tol,
        "col0.z = -s ≈ -1, got {}",
        m.column(0)[2]
    );
    // col2.x = s ≈ +1
    assert!(
        (m.column(2)[0] - 1.0).abs() < tol,
        "col2.x = s ≈ +1, got {}",
        m.column(2)[0]
    );
    // col2.z = c ≈ 0
    assert!(
        m.column(2)[2].abs() < tol,
        "col2.z = c ≈ 0, got {}",
        m.column(2)[2]
    );
}

// ── from_rotation_z ──────────────────────────────────────────────────────────

// [num::Mat3x3::from_rotation_z.1]
// At angle 0: all components exact.
#[test]
fn from_rotation_z_angle_zero_exact() {
    let m = Mat3x3::<f32>::from_rotation_z(0.0_f32);
    // col0 = (c, s, 0) = (1, 0, 0)
    assert_eq!(m.column(0)[0], 1.0_f32, "col0.x = c");
    assert_eq!(m.column(0)[1], 0.0_f32, "col0.y = s");
    assert_eq!(m.column(0)[2], 0.0_f32, "col0.z");
    // col1 = (-s, c, 0) = (0, 1, 0)
    assert_eq!(m.column(1)[0], 0.0_f32, "col1.x = -s");
    assert_eq!(m.column(1)[1], 1.0_f32, "col1.y = c");
    assert_eq!(m.column(1)[2], 0.0_f32, "col1.z");
    // col2 = (0, 0, 1)
    assert_eq!(m.column(2)[0], 0.0_f32, "col2.x");
    assert_eq!(m.column(2)[1], 0.0_f32, "col2.y");
    assert_eq!(m.column(2)[2], 1.0_f32, "col2.z");
}

// [num::Mat3x3::from_rotation_z.1]
// Structural literal zeros (col0.z, col1.z, col2) exact; others within tolerance.
#[test]
fn from_rotation_z_general_components_f32() {
    let angle = std::f32::consts::FRAC_PI_4;
    let c = angle.cos();
    let s = angle.sin();
    let tol_c = 4.0_f32 * f32::EPSILON * c.abs();
    let tol_s = 4.0_f32 * f32::EPSILON * s.abs();
    let m = Mat3x3::<f32>::from_rotation_z(angle);
    // col0 = (c, s, 0)
    assert!(
        (m.column(0)[0] - c).abs() <= tol_c,
        "col0.x = c: {} vs {c}",
        m.column(0)[0]
    );
    assert!(
        (m.column(0)[1] - s).abs() <= tol_s,
        "col0.y = s: {} vs {s}",
        m.column(0)[1]
    );
    assert_eq!(m.column(0)[2], 0.0_f32, "col0.z = 0");
    // col1 = (-s, c, 0)
    assert!(
        (m.column(1)[0] - (-s)).abs() <= tol_s,
        "col1.x = -s: {} vs {}",
        m.column(1)[0],
        -s
    );
    assert!(
        (m.column(1)[1] - c).abs() <= tol_c,
        "col1.y = c: {} vs {c}",
        m.column(1)[1]
    );
    assert_eq!(m.column(1)[2], 0.0_f32, "col1.z = 0");
    // col2 = (0, 0, 1)
    assert_eq!(m.column(2)[0], 0.0_f32, "col2.x = 0");
    assert_eq!(m.column(2)[1], 0.0_f32, "col2.y = 0");
    assert_eq!(m.column(2)[2], 1.0_f32, "col2.z = 1");
}

// [num::Mat3x3::from_rotation_z.1]
// Signs: at PI/2, s≈+1. col0.y = s ≈ +1 and col1.x = -s ≈ -1.
#[test]
fn from_rotation_z_signs_at_pi_over_2() {
    let angle = std::f32::consts::FRAC_PI_2;
    let m = Mat3x3::<f32>::from_rotation_z(angle);
    let tol = 1e-6_f32;
    // col0.y = s ≈ +1
    assert!(
        (m.column(0)[1] - 1.0).abs() < tol,
        "col0.y = s ≈ +1, got {}",
        m.column(0)[1]
    );
    // col1.x = -s ≈ -1
    assert!(
        (m.column(1)[0] - (-1.0)).abs() < tol,
        "col1.x = -s ≈ -1, got {}",
        m.column(1)[0]
    );
    // col2.z = 1 (literal)
    assert_eq!(m.column(2)[2], 1.0_f32, "col2.z = 1");
}

// ── from_axis_angle ───────────────────────────────────────────────────────────

// [num::Mat3x3::from_axis_angle.1]
// Axis = (1,0,0): formula collapses to rotation_x. Verify against from_rotation_x.
#[test]
fn from_axis_angle_x_unit_axis_matches_rotation_x() {
    let angle = std::f32::consts::FRAC_PI_3;
    let axis = Vec3 {
        x: 1.0_f32,
        y: 0.0_f32,
        z: 0.0_f32,
    };
    let m_rot = Mat3x3::<f32>::from_rotation_x(angle);
    let m_aa = Mat3x3::<f32>::from_axis_angle(axis, angle);
    let tol = 1e-5_f32;
    for col in 0..3 {
        for row in 0..3 {
            let diff = (m_aa.column(col)[row] - m_rot.column(col)[row]).abs();
            assert!(
                diff < tol,
                "axis_angle vs rotation_x: col{col}[{row}] diff {diff}"
            );
        }
    }
}

// [num::Mat3x3::from_axis_angle.1]
// Axis = (0,1,0): formula collapses to rotation_y. Verify against from_rotation_y.
#[test]
fn from_axis_angle_y_unit_axis_matches_rotation_y() {
    let angle = std::f32::consts::FRAC_PI_3;
    let axis = Vec3 {
        x: 0.0_f32,
        y: 1.0_f32,
        z: 0.0_f32,
    };
    let m_rot = Mat3x3::<f32>::from_rotation_y(angle);
    let m_aa = Mat3x3::<f32>::from_axis_angle(axis, angle);
    let tol = 1e-5_f32;
    for col in 0..3 {
        for row in 0..3 {
            let diff = (m_aa.column(col)[row] - m_rot.column(col)[row]).abs();
            assert!(
                diff < tol,
                "axis_angle vs rotation_y: col{col}[{row}] diff {diff}"
            );
        }
    }
}

// [num::Mat3x3::from_axis_angle.1]
// Axis = (0,0,1): formula collapses to rotation_z. Verify against from_rotation_z.
#[test]
fn from_axis_angle_z_unit_axis_matches_rotation_z() {
    let angle = std::f32::consts::FRAC_PI_3;
    let axis = Vec3 {
        x: 0.0_f32,
        y: 0.0_f32,
        z: 1.0_f32,
    };
    let m_rot = Mat3x3::<f32>::from_rotation_z(angle);
    let m_aa = Mat3x3::<f32>::from_axis_angle(axis, angle);
    let tol = 1e-5_f32;
    for col in 0..3 {
        for row in 0..3 {
            let diff = (m_aa.column(col)[row] - m_rot.column(col)[row]).abs();
            assert!(
                diff < tol,
                "axis_angle vs rotation_z: col{col}[{row}] diff {diff}"
            );
        }
    }
}

// [num::Mat3x3::from_axis_angle.1]
// General axis: verify each column component matches the spec formula directly.
// Axis = (1/√2, 1/√2, 0), angle = PI/3.
#[test]
fn from_axis_angle_general_formula_f32() {
    let angle = std::f32::consts::FRAC_PI_3;
    let inv_sqrt2 = std::f32::consts::FRAC_1_SQRT_2;
    let axis = Vec3 {
        x: inv_sqrt2,
        y: inv_sqrt2,
        z: 0.0_f32,
    };
    let c = angle.cos();
    let s = angle.sin();
    let t = 1.0_f32 - c;
    let (x, y, z) = (axis.x, axis.y, axis.z);
    // Compute expected columns from the spec formula
    let exp_col0 = [t * x * x + c, t * x * y + s * z, t * x * z - s * y];
    let exp_col1 = [t * x * y - s * z, t * y * y + c, t * y * z + s * x];
    let exp_col2 = [t * x * z + s * y, t * y * z - s * x, t * z * z + c];
    let m = Mat3x3::<f32>::from_axis_angle(axis, angle);
    let tol = 1e-5_f32;
    for row in 0..3 {
        assert!(
            (m.column(0)[row] - exp_col0[row]).abs() < tol,
            "col0[{row}]: {} vs {}",
            m.column(0)[row],
            exp_col0[row]
        );
        assert!(
            (m.column(1)[row] - exp_col1[row]).abs() < tol,
            "col1[{row}]: {} vs {}",
            m.column(1)[row],
            exp_col1[row]
        );
        assert!(
            (m.column(2)[row] - exp_col2[row]).abs() < tol,
            "col2[{row}]: {} vs {}",
            m.column(2)[row],
            exp_col2[row]
        );
    }
}

// [num::Mat3x3::from_axis_angle.2]
// Axis is used as given and is NOT normalized.
// With axis=(2,0,0) the formula produces col0.x = t*4+c (not t*1+c as for (1,0,0)).
// At PI/2: t≈1, c≈0, so col0.x ≈ 4 for (2,0,0) but ≈ 1 for (1,0,0).
#[test]
fn from_axis_angle_unnormalized_axis_not_normalized() {
    let angle = std::f32::consts::FRAC_PI_2;
    let m_unit = Mat3x3::<f32>::from_axis_angle(
        Vec3 {
            x: 1.0_f32,
            y: 0.0_f32,
            z: 0.0_f32,
        },
        angle,
    );
    let m_scaled = Mat3x3::<f32>::from_axis_angle(
        Vec3 {
            x: 2.0_f32,
            y: 0.0_f32,
            z: 0.0_f32,
        },
        angle,
    );
    // The two calls must produce different matrices
    assert!(
        (m_scaled.column(0)[0] - m_unit.column(0)[0]).abs() > 2.0,
        "unnormalized axis must change col0.x: scaled={} unit={}",
        m_scaled.column(0)[0],
        m_unit.column(0)[0]
    );
    // Direct check: with axis=(2,0,0) at PI/2, col0.x = t*4+c ≈ 4
    let tol = 1e-5_f32;
    let c = angle.cos();
    let t = 1.0_f32 - c;
    let expected_col0_x = t * 4.0_f32 + c;
    assert!(
        (m_scaled.column(0)[0] - expected_col0_x).abs() < tol,
        "col0.x for (2,0,0): {} vs {}",
        m_scaled.column(0)[0],
        expected_col0_x
    );
}
