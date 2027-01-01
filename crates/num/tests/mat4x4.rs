use num::{Mat3x3, Mat4x4, Matrix, Scalar, Vec3, Vec4, Vector};

fn assert_matrix<M: Matrix>() {}

// [num::Mat4x4.1]
#[test]
fn mat4x4_implements_matrix_for_scalar() {
    assert_matrix::<Mat4x4<f32>>();
    assert_matrix::<Mat4x4<f64>>();
    assert_matrix::<Mat4x4<i32>>();
    assert_matrix::<Mat4x4<u8>>();
    assert_matrix::<Mat4x4<i64>>();
    assert_matrix::<Mat4x4<usize>>();
}

// [num::Mat4x4.1] — Scalar and Vector associated types
#[test]
fn mat4x4_associated_types() {
    fn check<T: Scalar>()
    where
        Mat4x4<T>: Matrix<Scalar = T, Vector = Vec4<T>>,
    {
    }
    check::<f32>();
    check::<f64>();
    check::<i32>();
    check::<u8>();
}

// [num::Mat4x4.2] — x is column 0
#[test]
fn mat4x4_field_x_is_column_0() {
    let col0 = Vec4 {
        x: 1.0_f32,
        y: 2.0,
        z: 3.0,
        w: 4.0,
    };
    let m = Mat4x4 {
        x: col0,
        y: Vec4::Y,
        z: Vec4::Z,
        w: Vec4::W,
    };
    assert_eq!(m.column(0), m.x);
}

// [num::Mat4x4.2] — y is column 1
#[test]
fn mat4x4_field_y_is_column_1() {
    let col1 = Vec4 {
        x: 5.0_f32,
        y: 6.0,
        z: 7.0,
        w: 8.0,
    };
    let m = Mat4x4 {
        x: Vec4::X,
        y: col1,
        z: Vec4::Z,
        w: Vec4::W,
    };
    assert_eq!(m.column(1), m.y);
}

// [num::Mat4x4.2] — z is column 2
#[test]
fn mat4x4_field_z_is_column_2() {
    let col2 = Vec4 {
        x: 9.0_f32,
        y: 10.0,
        z: 11.0,
        w: 12.0,
    };
    let m = Mat4x4 {
        x: Vec4::X,
        y: Vec4::Y,
        z: col2,
        w: Vec4::W,
    };
    assert_eq!(m.column(2), m.z);
}

// [num::Mat4x4.2] — w is column 3
#[test]
fn mat4x4_field_w_is_column_3() {
    let col3 = Vec4 {
        x: 13.0_f32,
        y: 14.0,
        z: 15.0,
        w: 16.0,
    };
    let m = Mat4x4 {
        x: Vec4::X,
        y: Vec4::Y,
        z: Vec4::Z,
        w: col3,
    };
    assert_eq!(m.column(3), m.w);
}

// [num::Mat4x4.2] — C-struct layout: columns are contiguous in x, y, z, w order
#[test]
fn mat4x4_memory_layout() {
    use std::mem::offset_of;
    assert_eq!(offset_of!(Mat4x4<f32>, x), 0);
    assert_eq!(offset_of!(Mat4x4<f32>, y), std::mem::size_of::<Vec4<f32>>());
    assert_eq!(
        offset_of!(Mat4x4<f32>, z),
        2 * std::mem::size_of::<Vec4<f32>>()
    );
    assert_eq!(
        offset_of!(Mat4x4<f32>, w),
        3 * std::mem::size_of::<Vec4<f32>>()
    );
}

// [num::Mat4x4::from_mat3x3.1]
#[test]
fn from_mat3x3_columns_f32() {
    let m3 = Mat3x3::<f32> {
        x: Vec3 {
            x: 1.0,
            y: 2.0,
            z: 3.0,
        },
        y: Vec3 {
            x: 4.0,
            y: 5.0,
            z: 6.0,
        },
        z: Vec3 {
            x: 7.0,
            y: 8.0,
            z: 9.0,
        },
    };
    let m4 = Mat4x4::from_mat3x3(m3);
    assert_eq!(
        m4.column(0),
        Vec4 {
            x: 1.0,
            y: 2.0,
            z: 3.0,
            w: 0.0
        }
    );
    assert_eq!(
        m4.column(1),
        Vec4 {
            x: 4.0,
            y: 5.0,
            z: 6.0,
            w: 0.0
        }
    );
    assert_eq!(
        m4.column(2),
        Vec4 {
            x: 7.0,
            y: 8.0,
            z: 9.0,
            w: 0.0
        }
    );
    assert_eq!(
        m4.column(3),
        Vec4 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 1.0
        }
    );
}

// [num::Mat4x4::from_mat3x3.1] — integer scalar
#[test]
fn from_mat3x3_columns_i32() {
    let m3 = Mat3x3::<i32> {
        x: Vec3 { x: 1, y: 2, z: 3 },
        y: Vec3 { x: 4, y: 5, z: 6 },
        z: Vec3 { x: 7, y: 8, z: 9 },
    };
    let m4 = Mat4x4::from_mat3x3(m3);
    assert_eq!(
        m4.column(0),
        Vec4 {
            x: 1,
            y: 2,
            z: 3,
            w: 0
        }
    );
    assert_eq!(
        m4.column(1),
        Vec4 {
            x: 4,
            y: 5,
            z: 6,
            w: 0
        }
    );
    assert_eq!(
        m4.column(2),
        Vec4 {
            x: 7,
            y: 8,
            z: 9,
            w: 0
        }
    );
    assert_eq!(
        m4.column(3),
        Vec4 {
            x: 0,
            y: 0,
            z: 0,
            w: 1
        }
    );
}

// [num::Mat4x4::to_mat3x3.1]
#[test]
fn to_mat3x3_columns_f32() {
    let m4 = Mat4x4::<f32> {
        x: Vec4 {
            x: 1.0,
            y: 2.0,
            z: 3.0,
            w: 4.0,
        },
        y: Vec4 {
            x: 5.0,
            y: 6.0,
            z: 7.0,
            w: 8.0,
        },
        z: Vec4 {
            x: 9.0,
            y: 10.0,
            z: 11.0,
            w: 12.0,
        },
        w: Vec4 {
            x: 13.0,
            y: 14.0,
            z: 15.0,
            w: 16.0,
        },
    };
    let m3 = m4.to_mat3x3();
    assert_eq!(
        m3.column(0),
        Vec3 {
            x: 1.0,
            y: 2.0,
            z: 3.0
        }
    );
    assert_eq!(
        m3.column(1),
        Vec3 {
            x: 5.0,
            y: 6.0,
            z: 7.0
        }
    );
    assert_eq!(
        m3.column(2),
        Vec3 {
            x: 9.0,
            y: 10.0,
            z: 11.0
        }
    );
}

// [num::Mat4x4::to_mat3x3.1] — integer scalar
#[test]
fn to_mat3x3_columns_i32() {
    let m4 = Mat4x4::<i32> {
        x: Vec4 {
            x: 1,
            y: 2,
            z: 3,
            w: 4,
        },
        y: Vec4 {
            x: 5,
            y: 6,
            z: 7,
            w: 8,
        },
        z: Vec4 {
            x: 9,
            y: 10,
            z: 11,
            w: 12,
        },
        w: Vec4 {
            x: 13,
            y: 14,
            z: 15,
            w: 16,
        },
    };
    let m3 = m4.to_mat3x3();
    assert_eq!(m3.column(0), Vec3 { x: 1, y: 2, z: 3 });
    assert_eq!(m3.column(1), Vec3 { x: 5, y: 6, z: 7 });
    assert_eq!(m3.column(2), Vec3 { x: 9, y: 10, z: 11 });
}

// [num::Matrix.1] — 4x4 is square: number of columns equals number of rows
#[test]
fn mat4x4_is_square() {
    let mut n_cols = 0usize;
    let _m = Mat4x4::<f32>::from_fn(|_| {
        n_cols += 1;
        Vec4 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 0.0,
        }
    });
    let n_rows = <Mat4x4<f32> as Matrix>::Vector::DIM;
    assert_eq!(n_cols, n_rows);
}

// [num::Matrix::IDENTITY.1] — ONE on diagonal, ZERO elsewhere (f32)
#[test]
fn identity_diagonal_one_rest_zero_f32() {
    let id = <Mat4x4<f32> as Matrix>::IDENTITY;
    for c in 0..4 {
        for r in 0..4 {
            let expected = if c == r { f32::ONE } else { f32::ZERO };
            assert_eq!(id.column(c)[r], expected, "id[{c}][{r}]");
        }
    }
}

// [num::Matrix::IDENTITY.1] — integer scalar
#[test]
fn identity_diagonal_one_rest_zero_i32() {
    let id = <Mat4x4<i32> as Matrix>::IDENTITY;
    for c in 0..4 {
        for r in 0..4 {
            let expected = if c == r { i32::ONE } else { i32::ZERO };
            assert_eq!(id.column(c)[r], expected, "id[{c}][{r}]");
        }
    }
}

// [num::Matrix::from_fn.1] — column i equals f(i)
#[test]
fn from_fn_column_i_is_f_of_i() {
    let cols = [
        Vec4 {
            x: 1.0_f32,
            y: 2.0,
            z: 3.0,
            w: 4.0,
        },
        Vec4 {
            x: 5.0_f32,
            y: 6.0,
            z: 7.0,
            w: 8.0,
        },
        Vec4 {
            x: 9.0_f32,
            y: 10.0,
            z: 11.0,
            w: 12.0,
        },
        Vec4 {
            x: 13.0_f32,
            y: 14.0,
            z: 15.0,
            w: 16.0,
        },
    ];
    let m = Mat4x4::<f32>::from_fn(|i| cols[i]);
    assert_eq!(m.column(0), cols[0]);
    assert_eq!(m.column(1), cols[1]);
    assert_eq!(m.column(2), cols[2]);
    assert_eq!(m.column(3), cols[3]);
}

// [num::Matrix::from_fn.2] — f called once per column, in increasing order
#[test]
fn from_fn_calls_in_order() {
    let mut calls: Vec<usize> = Vec::new();
    let _m = Mat4x4::<f32>::from_fn(|i| {
        calls.push(i);
        Vec4 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 0.0,
        }
    });
    assert_eq!(calls.len(), 4);
    assert_eq!(calls[0], 0);
    assert_eq!(calls[1], 1);
    assert_eq!(calls[2], 2);
    assert_eq!(calls[3], 3);
}

// [num::Matrix::column.1] — returns the correct column
#[test]
fn column_returns_correct_column() {
    let col0 = Vec4 {
        x: 1.0_f32,
        y: 2.0,
        z: 3.0,
        w: 4.0,
    };
    let col1 = Vec4 {
        x: 5.0_f32,
        y: 6.0,
        z: 7.0,
        w: 8.0,
    };
    let col2 = Vec4 {
        x: 9.0_f32,
        y: 10.0,
        z: 11.0,
        w: 12.0,
    };
    let col3 = Vec4 {
        x: 13.0_f32,
        y: 14.0,
        z: 15.0,
        w: 16.0,
    };
    let m = Mat4x4::<f32>::from_fn(|i| [col0, col1, col2, col3][i]);
    assert_eq!(m.column(0), col0);
    assert_eq!(m.column(1), col1);
    assert_eq!(m.column(2), col2);
    assert_eq!(m.column(3), col3);
}

// [num::Matrix::column.2] — panics when n >= number of columns
#[test]
#[should_panic]
fn column_panics_out_of_bounds() {
    let m = <Mat4x4<f32> as Matrix>::IDENTITY;
    let _ = m.column(4);
}

// [num::Matrix::transpose.1] — rows and columns exchanged
#[test]
fn transpose_swaps_rows_and_columns() {
    let m = Mat4x4::<f32> {
        x: Vec4 {
            x: 1.0,
            y: 2.0,
            z: 3.0,
            w: 4.0,
        },
        y: Vec4 {
            x: 5.0,
            y: 6.0,
            z: 7.0,
            w: 8.0,
        },
        z: Vec4 {
            x: 9.0,
            y: 10.0,
            z: 11.0,
            w: 12.0,
        },
        w: Vec4 {
            x: 13.0,
            y: 14.0,
            z: 15.0,
            w: 16.0,
        },
    };
    let t = m.transpose();
    for c in 0..4 {
        for r in 0..4 {
            assert_eq!(t.column(c)[r], m.column(r)[c], "t[{c}][{r}]");
        }
    }
}

// [num::Matrix::transpose.1] — transposing twice gives the original
#[test]
fn transpose_twice_is_original() {
    let m = Mat4x4::<f32> {
        x: Vec4 {
            x: 1.0,
            y: 2.0,
            z: 3.0,
            w: 4.0,
        },
        y: Vec4 {
            x: 5.0,
            y: 6.0,
            z: 7.0,
            w: 8.0,
        },
        z: Vec4 {
            x: 9.0,
            y: 10.0,
            z: 11.0,
            w: 12.0,
        },
        w: Vec4 {
            x: 13.0,
            y: 14.0,
            z: 15.0,
            w: 16.0,
        },
    };
    assert_eq!(m.transpose().transpose(), m);
}

// [num::Matrix::determinant.1] — identity has determinant 1
#[test]
fn determinant_identity_is_one() {
    let det = <Mat4x4<f32> as Matrix>::IDENTITY.determinant();
    assert_eq!(det, 1.0_f32);
}

// [num::Matrix::determinant.1] — diagonal matrix: det = product of diagonal
// diag(1, 2, 3, 4) → det = 24
#[test]
fn determinant_diagonal_matrix() {
    let m = Mat4x4::<f32> {
        x: Vec4 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
            w: 0.0,
        },
        y: Vec4 {
            x: 0.0,
            y: 2.0,
            z: 0.0,
            w: 0.0,
        },
        z: Vec4 {
            x: 0.0,
            y: 0.0,
            z: 3.0,
            w: 0.0,
        },
        w: Vec4 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 4.0,
        },
    };
    assert_eq!(m.determinant(), 24.0_f32);
}

// [num::Matrix::determinant.1] — general 4x4: block-diagonal, det = det(A)*det(B) = (-2)*(-2) = 4
// A = [[1,3],[2,4]] (det=-2), B = [[5,7],[6,8]] (det=-2)
#[test]
fn determinant_block_diagonal() {
    let m = Mat4x4::<f32> {
        x: Vec4 {
            x: 1.0,
            y: 2.0,
            z: 0.0,
            w: 0.0,
        },
        y: Vec4 {
            x: 3.0,
            y: 4.0,
            z: 0.0,
            w: 0.0,
        },
        z: Vec4 {
            x: 0.0,
            y: 0.0,
            z: 5.0,
            w: 6.0,
        },
        w: Vec4 {
            x: 0.0,
            y: 0.0,
            z: 7.0,
            w: 8.0,
        },
    };
    assert_eq!(m.determinant(), 4.0_f32);
}

// [num::Matrix::determinant.1] — singular matrix has zero determinant (zero column)
#[test]
fn determinant_singular_is_zero() {
    let m = Mat4x4::<f32> {
        x: Vec4 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
            w: 0.0,
        },
        y: Vec4 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 0.0,
        },
        z: Vec4 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
            w: 0.0,
        },
        w: Vec4 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 1.0,
        },
    };
    assert_eq!(m.determinant(), 0.0_f32);
}

// [num::Matrix::inverse.1] — Some for an invertible matrix
#[test]
fn inverse_some_for_invertible() {
    let m = Mat4x4::<f32> {
        x: Vec4 {
            x: 1.0,
            y: 2.0,
            z: 0.0,
            w: 0.0,
        },
        y: Vec4 {
            x: 3.0,
            y: 4.0,
            z: 0.0,
            w: 0.0,
        },
        z: Vec4 {
            x: 0.0,
            y: 0.0,
            z: 5.0,
            w: 6.0,
        },
        w: Vec4 {
            x: 0.0,
            y: 0.0,
            z: 7.0,
            w: 8.0,
        },
    };
    assert!(m.inverse().is_some());
}

// [num::Matrix::inverse.1] — M * M^-1 ≈ I
#[test]
fn inverse_product_is_identity() {
    let m = Mat4x4::<f64> {
        x: Vec4 {
            x: 1.0,
            y: 2.0,
            z: 0.0,
            w: 0.0,
        },
        y: Vec4 {
            x: 3.0,
            y: 4.0,
            z: 0.0,
            w: 0.0,
        },
        z: Vec4 {
            x: 0.0,
            y: 0.0,
            z: 5.0,
            w: 6.0,
        },
        w: Vec4 {
            x: 0.0,
            y: 0.0,
            z: 7.0,
            w: 8.0,
        },
    };
    let inv = m.inverse().unwrap();
    let product = m * inv;
    let id = <Mat4x4<f64> as Matrix>::IDENTITY;
    for c in 0..4 {
        for r in 0..4 {
            let diff = (product.column(c)[r] - id.column(c)[r]).abs();
            assert!(diff < 1e-10_f64, "product[{c}][{r}] diff {diff}");
        }
    }
}

// [num::Matrix::inverse.1] — None for singular matrix (det = 0)
#[test]
fn inverse_none_for_zero_determinant() {
    let m = Mat4x4::<f32> {
        x: Vec4 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
            w: 0.0,
        },
        y: Vec4 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 0.0,
        },
        z: Vec4 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
            w: 0.0,
        },
        w: Vec4 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 1.0,
        },
    };
    assert_eq!(m.determinant(), 0.0_f32);
    assert!(m.inverse().is_none());
}

// [num::Matrix::inverse.1] — None when determinant is NaN
#[test]
fn inverse_none_for_nan_determinant() {
    let m = Mat4x4::<f32> {
        x: Vec4 {
            x: f32::NAN,
            y: 0.0,
            z: 0.0,
            w: 0.0,
        },
        y: Vec4 {
            x: 0.0,
            y: 1.0,
            z: 0.0,
            w: 0.0,
        },
        z: Vec4 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
            w: 0.0,
        },
        w: Vec4 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 1.0,
        },
    };
    let det = m.determinant();
    assert!(!det.is_finite() || det == 0.0);
    assert!(m.inverse().is_none());
}

// [num::Matrix::inverse.1] — None when determinant is infinite
#[test]
fn inverse_none_for_infinite_determinant() {
    let m = Mat4x4::<f32> {
        x: Vec4 {
            x: f32::INFINITY,
            y: 0.0,
            z: 0.0,
            w: 0.0,
        },
        y: Vec4 {
            x: 0.0,
            y: f32::INFINITY,
            z: 0.0,
            w: 0.0,
        },
        z: Vec4 {
            x: 0.0,
            y: 0.0,
            z: f32::INFINITY,
            w: 0.0,
        },
        w: Vec4 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: f32::INFINITY,
        },
    };
    assert!(!m.determinant().is_finite());
    assert!(m.inverse().is_none());
}

// [num::Matrix::inverse.2] — exact zero comparison: det == 0.0 exactly returns None
#[test]
fn inverse_exact_zero_returns_none() {
    let m = Mat4x4::<f32> {
        x: Vec4 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
            w: 0.0,
        },
        y: Vec4 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 0.0,
        },
        z: Vec4 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
            w: 0.0,
        },
        w: Vec4 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 1.0,
        },
    };
    assert_eq!(m.determinant(), 0.0_f32);
    assert!(m.inverse().is_none());
}

// [num::Matrix::inverse.3] — near-zero but nonzero determinant is not rejected
#[test]
fn inverse_near_zero_det_not_rejected() {
    // diagonal (1e-6, 1e-6, 1e-6, 1e-6): det ≈ 1e-24, small but nonzero in f32
    let m = Mat4x4::<f32> {
        x: Vec4 {
            x: 1e-6_f32,
            y: 0.0,
            z: 0.0,
            w: 0.0,
        },
        y: Vec4 {
            x: 0.0,
            y: 1e-6_f32,
            z: 0.0,
            w: 0.0,
        },
        z: Vec4 {
            x: 0.0,
            y: 0.0,
            z: 1e-6_f32,
            w: 0.0,
        },
        w: Vec4 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 1e-6_f32,
        },
    };
    let det = m.determinant();
    assert!(det != 0.0_f32, "precondition: determinant must be nonzero");
    assert!(m.inverse().is_some());
}
