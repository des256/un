use num::{Mat2x2, Matrix, Scalar, Vec2, Vector};

fn assert_matrix<M: Matrix>() {}

// [num::Mat2x2.1]
#[test]
fn mat2x2_implements_matrix_for_scalar() {
    assert_matrix::<Mat2x2<f32>>();
    assert_matrix::<Mat2x2<f64>>();
    assert_matrix::<Mat2x2<i32>>();
    assert_matrix::<Mat2x2<u8>>();
    assert_matrix::<Mat2x2<i64>>();
    assert_matrix::<Mat2x2<usize>>();
}

// [num::Mat2x2.1] — Scalar and Vector associated types
#[test]
fn mat2x2_associated_types() {
    fn check<T: Scalar>()
    where
        Mat2x2<T>: Matrix<Scalar = T, Vector = Vec2<T>>,
    {
    }
    check::<f32>();
    check::<f64>();
    check::<i32>();
}

// [num::Mat2x2.2] — x is column 0, y is column 1
#[test]
fn mat2x2_field_x_is_column_0() {
    let col0 = Vec2 { x: 1.0_f32, y: 2.0 };
    let col1 = Vec2 { x: 3.0_f32, y: 4.0 };
    let m = Mat2x2 { x: col0, y: col1 };
    assert_eq!(m.column(0), m.x);
}

// [num::Mat2x2.2]
#[test]
fn mat2x2_field_y_is_column_1() {
    let col0 = Vec2 { x: 1.0_f32, y: 2.0 };
    let col1 = Vec2 { x: 3.0_f32, y: 4.0 };
    let m = Mat2x2 { x: col0, y: col1 };
    assert_eq!(m.column(1), m.y);
}

// [num::Matrix.1] — square: number of columns equals number of rows
#[test]
fn matrix_columns_equal_rows() {
    let mut n_cols = 0usize;
    let _m = Mat2x2::<f32>::from_fn(|_| {
        n_cols += 1;
        Vec2 { x: 0.0, y: 0.0 }
    });
    let n_rows = <Mat2x2<f32> as Matrix>::Vector::DIM;
    assert_eq!(n_cols, n_rows);
}

// [num::Matrix::IDENTITY.1] — ONE on diagonal, ZERO elsewhere (f32)
#[test]
fn identity_diagonal_one_rest_zero_f32() {
    let id = <Mat2x2<f32> as Matrix>::IDENTITY;
    assert_eq!(id.column(0)[0], f32::ONE);
    assert_eq!(id.column(0)[1], f32::ZERO);
    assert_eq!(id.column(1)[0], f32::ZERO);
    assert_eq!(id.column(1)[1], f32::ONE);
}

// [num::Matrix::IDENTITY.1] — integer scalar
#[test]
fn identity_diagonal_one_rest_zero_i32() {
    let id = <Mat2x2<i32> as Matrix>::IDENTITY;
    assert_eq!(id.column(0)[0], i32::ONE);
    assert_eq!(id.column(0)[1], i32::ZERO);
    assert_eq!(id.column(1)[0], i32::ZERO);
    assert_eq!(id.column(1)[1], i32::ONE);
}

// [num::Matrix::from_fn.1] — column i equals f(i)
#[test]
fn from_fn_column_i_is_f_of_i() {
    let cols = [Vec2 { x: 1.0_f32, y: 2.0 }, Vec2 { x: 3.0_f32, y: 4.0 }];
    let m = Mat2x2::<f32>::from_fn(|i| cols[i]);
    assert_eq!(m.column(0), cols[0]);
    assert_eq!(m.column(1), cols[1]);
}

// [num::Matrix::from_fn.2] — f called once per column, in increasing order
#[test]
fn from_fn_calls_in_order() {
    let mut calls: Vec<usize> = Vec::new();
    let _m = Mat2x2::<f32>::from_fn(|i| {
        calls.push(i);
        Vec2 { x: 0.0, y: 0.0 }
    });
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[0], 0);
    assert_eq!(calls[1], 1);
}

// [num::Matrix::column.1] — returns the correct column
#[test]
fn column_returns_correct_column() {
    let col0 = Vec2 {
        x: 10.0_f32,
        y: 20.0,
    };
    let col1 = Vec2 {
        x: 30.0_f32,
        y: 40.0,
    };
    let m = Mat2x2::<f32>::from_fn(|i| if i == 0 { col0 } else { col1 });
    assert_eq!(m.column(0), col0);
    assert_eq!(m.column(1), col1);
}

// [num::Matrix::column.2] — panics when n >= number of columns
#[test]
#[should_panic]
fn column_panics_out_of_bounds() {
    let m = <Mat2x2<f32> as Matrix>::IDENTITY;
    let _ = m.column(2);
}

// [num::Matrix::transpose.1] — rows and columns exchanged
// Column-major: transposed.column(c)[r] == original.column(r)[c]
#[test]
fn transpose_swaps_rows_and_columns() {
    let m = Mat2x2::<f32> {
        x: Vec2 { x: 1.0, y: 2.0 },
        y: Vec2 { x: 3.0, y: 4.0 },
    };
    let t = m.transpose();
    // t.column(c)[r] == m.column(r)[c]
    assert_eq!(t.column(0)[0], m.column(0)[0]);
    assert_eq!(t.column(0)[1], m.column(1)[0]);
    assert_eq!(t.column(1)[0], m.column(0)[1]);
    assert_eq!(t.column(1)[1], m.column(1)[1]);
}

// [num::Matrix::transpose.1] — transposing twice gives original
#[test]
fn transpose_twice_is_identity() {
    let m = Mat2x2::<f32> {
        x: Vec2 { x: 1.0, y: 2.0 },
        y: Vec2 { x: 3.0, y: 4.0 },
    };
    assert_eq!(m.transpose().transpose(), m);
}

// [num::Matrix::determinant.1] — identity has determinant 1
#[test]
fn determinant_identity_is_one() {
    let det = <Mat2x2<f32> as Matrix>::IDENTITY.determinant();
    assert_eq!(det, 1.0_f32);
}

// [num::Matrix::determinant.1] — known 2x2 determinant: ad - bc
#[test]
fn determinant_known_value() {
    // col0 = (1, 3), col1 = (2, 4)  →  matrix [[1,2],[3,4]]  →  det = 1*4 - 2*3 = -2
    let m = Mat2x2::<f32> {
        x: Vec2 { x: 1.0, y: 3.0 },
        y: Vec2 { x: 2.0, y: 4.0 },
    };
    assert_eq!(m.determinant(), -2.0_f32);
}

// [num::Matrix::determinant.1] — singular matrix has zero determinant
#[test]
fn determinant_singular_is_zero() {
    // col0 = (1, 2), col1 = (2, 4)  →  det = 1*4 - 2*2 = 0
    let m = Mat2x2::<f32> {
        x: Vec2 { x: 1.0, y: 2.0 },
        y: Vec2 { x: 2.0, y: 4.0 },
    };
    assert_eq!(m.determinant(), 0.0_f32);
}

// [num::Matrix::inverse.1] — Some for an invertible matrix
#[test]
fn inverse_some_for_invertible() {
    let m = Mat2x2::<f32> {
        x: Vec2 { x: 1.0, y: 3.0 },
        y: Vec2 { x: 2.0, y: 4.0 },
    };
    assert!(m.inverse().is_some());
}

// [num::Matrix::inverse.1] — inverse is correct (M * M^-1 ≈ I)
#[test]
fn inverse_product_is_identity() {
    let m = Mat2x2::<f32> {
        x: Vec2 { x: 1.0, y: 3.0 },
        y: Vec2 { x: 2.0, y: 4.0 },
    };
    let inv = m.inverse().unwrap();
    let product = m * inv;
    let id = <Mat2x2<f32> as Matrix>::IDENTITY;
    for c in 0..2 {
        for r in 0..2 {
            let diff = (product.column(c)[r] - id.column(c)[r]).abs();
            assert!(diff < 1e-5_f32, "product[{c}][{r}] diff {diff} too large");
        }
    }
}

// [num::Matrix::inverse.1] — None for a singular matrix (det = 0)
#[test]
fn inverse_none_for_zero_determinant() {
    let m = Mat2x2::<f32> {
        x: Vec2 { x: 1.0, y: 2.0 },
        y: Vec2 { x: 2.0, y: 4.0 },
    };
    assert_eq!(m.determinant(), 0.0_f32);
    assert!(m.inverse().is_none());
}

// [num::Matrix::inverse.1] — None when determinant is NaN
#[test]
fn inverse_none_for_nan_determinant() {
    let m = Mat2x2::<f32> {
        x: Vec2 {
            x: f32::NAN,
            y: 0.0,
        },
        y: Vec2 { x: 0.0, y: 1.0 },
    };
    assert!(!m.determinant().is_finite() || m.determinant() == 0.0);
    assert!(m.inverse().is_none());
}

// [num::Matrix::inverse.1] — None when determinant is infinite
#[test]
fn inverse_none_for_infinite_determinant() {
    let m = Mat2x2::<f32> {
        x: Vec2 {
            x: f32::INFINITY,
            y: 0.0,
        },
        y: Vec2 {
            x: 0.0,
            y: f32::INFINITY,
        },
    };
    assert!(!m.determinant().is_finite());
    assert!(m.inverse().is_none());
}

// [num::Matrix::inverse.2] — exact zero comparison: det == 0.0 exactly returns None
#[test]
fn inverse_exact_zero_returns_none() {
    // det = 1*0 - 0*0 = 0 exactly
    let m = Mat2x2::<f32> {
        x: Vec2 { x: 1.0, y: 0.0 },
        y: Vec2 { x: 0.0, y: 0.0 },
    };
    assert_eq!(m.determinant(), 0.0_f32);
    assert!(m.inverse().is_none());
}

// [num::Matrix::inverse.3] — near-zero but nonzero determinant is not rejected
#[test]
fn inverse_near_zero_det_not_rejected() {
    // det = 1e-30, very small but nonzero; must return Some
    let m = Mat2x2::<f32> {
        x: Vec2 {
            x: 1e-15_f32,
            y: 0.0,
        },
        y: Vec2 {
            x: 0.0,
            y: 1e-15_f32,
        },
    };
    let det = m.determinant();
    assert!(det != 0.0_f32, "determinant must be nonzero for this test");
    assert!(m.inverse().is_some());
}

// [num::Mat2x2::from_angle.1] — column 0 = (cos, sin), column 1 = (-sin, cos) at angle 0
#[test]
fn from_angle_zero() {
    let m = Mat2x2::<f32>::from_angle(0.0);
    let col0 = m.column(0);
    let col1 = m.column(1);
    assert!(
        (col0[0] - 1.0_f32).abs() < 1e-6,
        "col0.x should be cos(0)=1"
    );
    assert!(
        (col0[1] - 0.0_f32).abs() < 1e-6,
        "col0.y should be sin(0)=0"
    );
    assert!(
        (col1[0] - 0.0_f32).abs() < 1e-6,
        "col1.x should be -sin(0)=0"
    );
    assert!(
        (col1[1] - 1.0_f32).abs() < 1e-6,
        "col1.y should be cos(0)=1"
    );
}

// [num::Mat2x2::from_angle.1] — at pi/2
#[test]
fn from_angle_pi_over_2() {
    let angle = std::f32::consts::FRAC_PI_2;
    let m = Mat2x2::<f32>::from_angle(angle);
    let col0 = m.column(0);
    let col1 = m.column(1);
    // cos(pi/2)≈0, sin(pi/2)=1
    assert!(
        (col0[0] - 0.0_f32).abs() < 1e-6,
        "col0.x should be cos(pi/2)≈0"
    );
    assert!(
        (col0[1] - 1.0_f32).abs() < 1e-6,
        "col0.y should be sin(pi/2)=1"
    );
    assert!(
        (col1[0] - (-1.0_f32)).abs() < 1e-6,
        "col1.x should be -sin(pi/2)=-1"
    );
    assert!(
        (col1[1] - 0.0_f32).abs() < 1e-6,
        "col1.y should be cos(pi/2)≈0"
    );
}

// [num::Mat2x2::from_angle.1] — at pi/4, verifies sign assignment
#[test]
fn from_angle_pi_over_4() {
    let angle = std::f32::consts::FRAC_PI_4;
    let c = angle.cos();
    let s = angle.sin();
    let m = Mat2x2::<f32>::from_angle(angle);
    let col0 = m.column(0);
    let col1 = m.column(1);
    assert!((col0[0] - c).abs() < 1e-6, "col0.x = cos");
    assert!((col0[1] - s).abs() < 1e-6, "col0.y = sin");
    assert!((col1[0] - (-s)).abs() < 1e-6, "col1.x = -sin");
    assert!((col1[1] - c).abs() < 1e-6, "col1.y = cos");
}

// [num.8]
#[test]
fn from_angle_transcendental_tolerance_f32() {
    // Each cos/sin call may return any value r where |r - p| <= 4*EPSILON*|p| [num::Float.7].
    // The negation in col1.x is the "rest of the expression" and must be exact [num.7/num.8].
    let angle = std::f32::consts::FRAC_PI_4;
    let pc = angle.cos();
    let ps = angle.sin();
    let m = Mat2x2::<f32>::from_angle(angle);
    let tol_c = 4.0_f32 * f32::EPSILON * pc.abs();
    let tol_s = 4.0_f32 * f32::EPSILON * ps.abs();
    assert!(
        (m.x.x - pc).abs() <= tol_c,
        "col0.x outside tolerance: {} vs {pc}",
        m.x.x
    );
    assert!(
        (m.x.y - ps).abs() <= tol_s,
        "col0.y outside tolerance: {} vs {ps}",
        m.x.y
    );
    assert!(
        (m.y.x - (-ps)).abs() <= tol_s,
        "col1.x outside tolerance: {} vs {}",
        m.y.x,
        -ps
    );
    assert!(
        (m.y.y - pc).abs() <= tol_c,
        "col1.y outside tolerance: {} vs {pc}",
        m.y.y
    );
}

// [num.8]
#[test]
fn from_angle_sin_zero_exact_f32() {
    // sin(0) = 0 exactly: num::Float.8 requires zero → same value returned.
    let m = Mat2x2::<f32>::from_angle(0.0_f32);
    // col0.y = sin(0) must be exactly 0
    assert_eq!(m.x.y, 0.0_f32, "col0.y = sin(0) must be 0");
    // col1.x = -sin(0) must also be exactly 0 (or -0, which == 0 under ==)
    assert_eq!(m.y.x, -0.0_f32, "col1.x = -sin(0) must be -0 or 0");
}
