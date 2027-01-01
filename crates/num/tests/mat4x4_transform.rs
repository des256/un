use num::{Mat3x3, Mat4x4, Matrix, Vec3, Vec4};

// ── from_translation ─────────────────────────────────────────────────────────

// [num::Mat4x4::from_translation.1]
// Columns 0, 1, 2 are the first three columns of IDENTITY; column 3 = translation.extend(1).
#[test]
fn from_translation_full_matrix_f32() {
    let translation = Vec3 {
        x: 2.0_f32,
        y: 3.0,
        z: 5.0,
    };
    let m = Mat4x4::from_translation(translation);
    // Columns 0, 1, 2 must equal identity columns exactly.
    let id = <Mat4x4<f32> as Matrix>::IDENTITY;
    assert_eq!(m.column(0), id.column(0), "col 0 must equal identity col 0");
    assert_eq!(m.column(1), id.column(1), "col 1 must equal identity col 1");
    assert_eq!(m.column(2), id.column(2), "col 2 must equal identity col 2");
    // Column 3 = translation.extend(1).
    assert_eq!(
        m.column(3),
        Vec4 {
            x: 2.0_f32,
            y: 3.0,
            z: 5.0,
            w: 1.0
        },
        "col 3 must be (tx, ty, tz, 1)"
    );
}

// [num::Mat4x4::from_translation.1]
// Zero translation must produce the identity matrix.
#[test]
fn from_translation_zero_is_identity_f32() {
    let m = Mat4x4::from_translation(Vec3 {
        x: 0.0_f32,
        y: 0.0,
        z: 0.0,
    });
    let id = <Mat4x4<f32> as Matrix>::IDENTITY;
    for c in 0..4 {
        assert_eq!(m.column(c), id.column(c), "col {c}");
    }
}

// [num::Mat4x4::from_translation.1]
// Integer scalar: from_translation is available for any Scalar, not just Float.
#[test]
fn from_translation_full_matrix_i32() {
    let translation = Vec3 {
        x: 7_i32,
        y: -3,
        z: 11,
    };
    let m = Mat4x4::from_translation(translation);
    let id = <Mat4x4<i32> as Matrix>::IDENTITY;
    assert_eq!(m.column(0), id.column(0), "col 0");
    assert_eq!(m.column(1), id.column(1), "col 1");
    assert_eq!(m.column(2), id.column(2), "col 2");
    assert_eq!(
        m.column(3),
        Vec4 {
            x: 7,
            y: -3,
            z: 11,
            w: 1
        },
        "col 3"
    );
}

// [num::Mat4x4::from_translation.1]
// Columns 0, 1, 2 equal the explicit identity column values (not just equality with
// IDENTITY — pin the actual component values to catch a wrong IDENTITY definition).
#[test]
fn from_translation_identity_columns_have_correct_components_f32() {
    let m = Mat4x4::<f32>::from_translation(Vec3 {
        x: 10.0,
        y: 20.0,
        z: 30.0,
    });
    // col 0 = (1, 0, 0, 0)
    assert_eq!(m.column(0)[0], 1.0_f32);
    assert_eq!(m.column(0)[1], 0.0_f32);
    assert_eq!(m.column(0)[2], 0.0_f32);
    assert_eq!(m.column(0)[3], 0.0_f32);
    // col 1 = (0, 1, 0, 0)
    assert_eq!(m.column(1)[0], 0.0_f32);
    assert_eq!(m.column(1)[1], 1.0_f32);
    assert_eq!(m.column(1)[2], 0.0_f32);
    assert_eq!(m.column(1)[3], 0.0_f32);
    // col 2 = (0, 0, 1, 0)
    assert_eq!(m.column(2)[0], 0.0_f32);
    assert_eq!(m.column(2)[1], 0.0_f32);
    assert_eq!(m.column(2)[2], 1.0_f32);
    assert_eq!(m.column(2)[3], 0.0_f32);
}

// ── from_scale ───────────────────────────────────────────────────────────────

// [num::Mat4x4::from_scale.1]
// from_scale(s) == from_diagonal(s.extend(1)):
// diagonal matrix with (sx, sy, sz, 1) on the diagonal.
#[test]
fn from_scale_produces_diagonal_matrix_f32() {
    let scale = Vec3 {
        x: 2.0_f32,
        y: 3.0,
        z: 4.0,
    };
    let m = Mat4x4::from_scale(scale);
    // Expected: col i has scale component i at row i, 0 everywhere else; w=1 in col 3.
    let expected = Mat4x4 {
        x: Vec4 {
            x: 2.0_f32,
            y: 0.0,
            z: 0.0,
            w: 0.0,
        },
        y: Vec4 {
            x: 0.0_f32,
            y: 3.0,
            z: 0.0,
            w: 0.0,
        },
        z: Vec4 {
            x: 0.0_f32,
            y: 0.0,
            z: 4.0,
            w: 0.0,
        },
        w: Vec4 {
            x: 0.0_f32,
            y: 0.0,
            z: 0.0,
            w: 1.0,
        },
    };
    assert_eq!(m, expected);
}

// [num::Mat4x4::from_scale.1]
// from_scale equals from_diagonal(scale.extend(1)) exactly.
#[test]
fn from_scale_equals_from_diagonal_extend_one_f32() {
    let scale = Vec3 {
        x: 5.0_f32,
        y: 0.5,
        z: 2.0,
    };
    let m = Mat4x4::from_scale(scale);
    let expected = Mat4x4::<f32>::from_diagonal(Vec4 {
        x: 5.0,
        y: 0.5,
        z: 2.0,
        w: 1.0,
    });
    assert_eq!(m, expected);
}

// [num::Mat4x4::from_scale.1]
// Integer scalar: from_scale is available for any Scalar.
#[test]
fn from_scale_produces_diagonal_matrix_i32() {
    let scale = Vec3 {
        x: 3_i32,
        y: 5,
        z: 7,
    };
    let m = Mat4x4::from_scale(scale);
    let expected = Mat4x4 {
        x: Vec4 {
            x: 3,
            y: 0,
            z: 0,
            w: 0,
        },
        y: Vec4 {
            x: 0,
            y: 5,
            z: 0,
            w: 0,
        },
        z: Vec4 {
            x: 0,
            y: 0,
            z: 7,
            w: 0,
        },
        w: Vec4 {
            x: 0,
            y: 0,
            z: 0,
            w: 1,
        },
    };
    assert_eq!(m, expected);
}

// [num::Mat4x4::from_scale.1]
// Unit scale (1,1,1) must yield the identity matrix.
#[test]
fn from_scale_unit_is_identity_f32() {
    let m = Mat4x4::from_scale(Vec3 {
        x: 1.0_f32,
        y: 1.0,
        z: 1.0,
    });
    let id = <Mat4x4<f32> as Matrix>::IDENTITY;
    assert_eq!(m, id);
}

// ── from_rotation_x ──────────────────────────────────────────────────────────

// [num::Mat4x4::from_rotation_x.1]
// Result equals Mat4x4::from_mat3x3(Mat3x3::from_rotation_x(radians)).
#[test]
fn from_rotation_x_equals_from_mat3x3_rotation_x_f32() {
    let angle = std::f32::consts::FRAC_PI_4;
    let expected = Mat4x4::from_mat3x3(Mat3x3::<f32>::from_rotation_x(angle));
    let actual = Mat4x4::<f32>::from_rotation_x(angle);
    assert_eq!(actual, expected);
}

// [num::Mat4x4::from_rotation_x.1]
// At angle 0, from_mat3x3(from_rotation_x(0)) = identity.
#[test]
fn from_rotation_x_zero_angle_is_identity_f32() {
    let m = Mat4x4::<f32>::from_rotation_x(0.0_f32);
    let id = <Mat4x4<f32> as Matrix>::IDENTITY;
    for c in 0..4 {
        for r in 0..4 {
            assert_eq!(m.column(c)[r], id.column(c)[r], "col{c}[{r}]");
        }
    }
}

// [num::Mat4x4::from_rotation_x.1]
// Column 3 must always be (0, 0, 0, 1) because from_mat3x3 always sets it.
#[test]
fn from_rotation_x_col3_is_w_unit_f32() {
    let m = Mat4x4::<f32>::from_rotation_x(std::f32::consts::FRAC_PI_3);
    assert_eq!(
        m.column(3),
        Vec4 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 1.0
        }
    );
}

// [num::Mat4x4::from_rotation_x.1]
// f64 variant.
#[test]
fn from_rotation_x_equals_from_mat3x3_rotation_x_f64() {
    let angle = std::f64::consts::FRAC_PI_4;
    let expected = Mat4x4::from_mat3x3(Mat3x3::<f64>::from_rotation_x(angle));
    let actual = Mat4x4::<f64>::from_rotation_x(angle);
    assert_eq!(actual, expected);
}

// ── from_rotation_y ──────────────────────────────────────────────────────────

// [num::Mat4x4::from_rotation_y.1]
// Result equals Mat4x4::from_mat3x3(Mat3x3::from_rotation_y(radians)).
#[test]
fn from_rotation_y_equals_from_mat3x3_rotation_y_f32() {
    let angle = std::f32::consts::FRAC_PI_4;
    let expected = Mat4x4::from_mat3x3(Mat3x3::<f32>::from_rotation_y(angle));
    let actual = Mat4x4::<f32>::from_rotation_y(angle);
    assert_eq!(actual, expected);
}

// [num::Mat4x4::from_rotation_y.1]
// At angle 0, from_mat3x3(from_rotation_y(0)) = identity.
#[test]
fn from_rotation_y_zero_angle_is_identity_f32() {
    let m = Mat4x4::<f32>::from_rotation_y(0.0_f32);
    let id = <Mat4x4<f32> as Matrix>::IDENTITY;
    for c in 0..4 {
        for r in 0..4 {
            assert_eq!(m.column(c)[r], id.column(c)[r], "col{c}[{r}]");
        }
    }
}

// [num::Mat4x4::from_rotation_y.1]
// Column 3 must always be (0, 0, 0, 1).
#[test]
fn from_rotation_y_col3_is_w_unit_f32() {
    let m = Mat4x4::<f32>::from_rotation_y(std::f32::consts::FRAC_PI_3);
    assert_eq!(
        m.column(3),
        Vec4 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 1.0
        }
    );
}

// [num::Mat4x4::from_rotation_y.1]
// f64 variant.
#[test]
fn from_rotation_y_equals_from_mat3x3_rotation_y_f64() {
    let angle = std::f64::consts::FRAC_PI_4;
    let expected = Mat4x4::from_mat3x3(Mat3x3::<f64>::from_rotation_y(angle));
    let actual = Mat4x4::<f64>::from_rotation_y(angle);
    assert_eq!(actual, expected);
}

// ── from_rotation_z ──────────────────────────────────────────────────────────

// [num::Mat4x4::from_rotation_z.1]
// Result equals Mat4x4::from_mat3x3(Mat3x3::from_rotation_z(radians)).
#[test]
fn from_rotation_z_equals_from_mat3x3_rotation_z_f32() {
    let angle = std::f32::consts::FRAC_PI_4;
    let expected = Mat4x4::from_mat3x3(Mat3x3::<f32>::from_rotation_z(angle));
    let actual = Mat4x4::<f32>::from_rotation_z(angle);
    assert_eq!(actual, expected);
}

// [num::Mat4x4::from_rotation_z.1]
// At angle 0, from_mat3x3(from_rotation_z(0)) = identity.
#[test]
fn from_rotation_z_zero_angle_is_identity_f32() {
    let m = Mat4x4::<f32>::from_rotation_z(0.0_f32);
    let id = <Mat4x4<f32> as Matrix>::IDENTITY;
    for c in 0..4 {
        for r in 0..4 {
            assert_eq!(m.column(c)[r], id.column(c)[r], "col{c}[{r}]");
        }
    }
}

// [num::Mat4x4::from_rotation_z.1]
// Column 3 must always be (0, 0, 0, 1).
#[test]
fn from_rotation_z_col3_is_w_unit_f32() {
    let m = Mat4x4::<f32>::from_rotation_z(std::f32::consts::FRAC_PI_3);
    assert_eq!(
        m.column(3),
        Vec4 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 1.0
        }
    );
}

// [num::Mat4x4::from_rotation_z.1]
// f64 variant.
#[test]
fn from_rotation_z_equals_from_mat3x3_rotation_z_f64() {
    let angle = std::f64::consts::FRAC_PI_4;
    let expected = Mat4x4::from_mat3x3(Mat3x3::<f64>::from_rotation_z(angle));
    let actual = Mat4x4::<f64>::from_rotation_z(angle);
    assert_eq!(actual, expected);
}

// ── from_axis_angle ───────────────────────────────────────────────────────────

// [num::Mat4x4::from_axis_angle.1]
// Result equals Mat4x4::from_mat3x3(Mat3x3::from_axis_angle(axis, radians)).
#[test]
fn from_axis_angle_equals_from_mat3x3_axis_angle_f32() {
    let axis = Vec3 {
        x: 0.0_f32,
        y: 1.0,
        z: 0.0,
    };
    let angle = std::f32::consts::FRAC_PI_4;
    let expected = Mat4x4::from_mat3x3(Mat3x3::<f32>::from_axis_angle(axis, angle));
    let actual = Mat4x4::<f32>::from_axis_angle(axis, angle);
    assert_eq!(actual, expected);
}

// [num::Mat4x4::from_axis_angle.1]
// Column 3 must always be (0, 0, 0, 1).
#[test]
fn from_axis_angle_col3_is_w_unit_f32() {
    let axis = Vec3 {
        x: 1.0_f32,
        y: 0.0,
        z: 0.0,
    };
    let m = Mat4x4::<f32>::from_axis_angle(axis, std::f32::consts::FRAC_PI_3);
    assert_eq!(
        m.column(3),
        Vec4 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 1.0
        }
    );
}

// [num::Mat4x4::from_axis_angle.1]
// General axis: verify against from_mat3x3(from_axis_angle(...)).
#[test]
fn from_axis_angle_equals_from_mat3x3_axis_angle_general_f32() {
    let inv_sqrt2 = std::f32::consts::FRAC_1_SQRT_2;
    let axis = Vec3 {
        x: inv_sqrt2,
        y: inv_sqrt2,
        z: 0.0_f32,
    };
    let angle = std::f32::consts::FRAC_PI_3;
    let expected = Mat4x4::from_mat3x3(Mat3x3::<f32>::from_axis_angle(axis, angle));
    let actual = Mat4x4::<f32>::from_axis_angle(axis, angle);
    assert_eq!(actual, expected);
}

// [num::Mat4x4::from_axis_angle.1]
// f64 variant.
#[test]
fn from_axis_angle_equals_from_mat3x3_axis_angle_f64() {
    let axis = Vec3 {
        x: 0.0_f64,
        y: 0.0,
        z: 1.0,
    };
    let angle = std::f64::consts::FRAC_PI_4;
    let expected = Mat4x4::from_mat3x3(Mat3x3::<f64>::from_axis_angle(axis, angle));
    let actual = Mat4x4::<f64>::from_axis_angle(axis, angle);
    assert_eq!(actual, expected);
}
