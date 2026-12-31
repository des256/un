use num::{Mat2x2, Matrix, Vec2};

// [num::Matrix::row.1]
#[test]
fn row_returns_correct_vector() {
    // column 0: (1, 2), column 1: (3, 4)
    let m = Mat2x2 {
        x: Vec2 { x: 1_i32, y: 2 },
        y: Vec2 { x: 3_i32, y: 4 },
    };
    // row(0): component i = column[i][0]  →  (column[0][0], column[1][0]) = (1, 3)
    let r0 = m.row(0);
    assert_eq!(r0[0], 1);
    assert_eq!(r0[1], 3);
    // row(1): component i = column[i][1]  →  (column[0][1], column[1][1]) = (2, 4)
    let r1 = m.row(1);
    assert_eq!(r1[0], 2);
    assert_eq!(r1[1], 4);
}

// [num::Matrix::row.1] — different values, verify cross-column extraction
#[test]
fn row_extracts_across_columns() {
    let m = Mat2x2 {
        x: Vec2 { x: 10_i32, y: 20 },
        y: Vec2 { x: 30_i32, y: 40 },
    };
    let r0 = m.row(0);
    assert_eq!(r0[0], 10);
    assert_eq!(r0[1], 30);
    let r1 = m.row(1);
    assert_eq!(r1[0], 20);
    assert_eq!(r1[1], 40);
}

// [num::Matrix::row.2]
#[test]
#[should_panic]
fn row_panics_on_index_equal_to_column_count() {
    let m = Mat2x2::<i32>::IDENTITY;
    let _ = m.row(2);
}

// [num::Matrix::row.2] — larger out-of-bounds index also panics
#[test]
#[should_panic]
fn row_panics_on_large_index() {
    let m = Mat2x2::<i32>::IDENTITY;
    let _ = m.row(usize::MAX);
}

// [num::Matrix::from_diagonal.1]
#[test]
fn from_diagonal_places_components_on_diagonal_and_zeros_elsewhere() {
    let d = Vec2 { x: 3_i32, y: 7 };
    let m = Mat2x2::from_diagonal(d);
    // column 0: component 0 = d[0] = 3, component 1 = ZERO = 0
    assert_eq!(m[0][0], 3);
    assert_eq!(m[0][1], 0);
    // column 1: component 0 = ZERO = 0, component 1 = d[1] = 7
    assert_eq!(m[1][0], 0);
    assert_eq!(m[1][1], 7);
}

// [num::Matrix::from_diagonal.1] — zero diagonal
#[test]
fn from_diagonal_with_zeros_gives_zero_matrix() {
    let d = Vec2 { x: 0_i32, y: 0 };
    let m = Mat2x2::from_diagonal(d);
    assert_eq!(m[0][0], 0);
    assert_eq!(m[0][1], 0);
    assert_eq!(m[1][0], 0);
    assert_eq!(m[1][1], 0);
}

// [num::Matrix::diagonal.1]
#[test]
fn diagonal_returns_component_i_of_column_i() {
    let m = Mat2x2 {
        x: Vec2 { x: 9_i32, y: 2 },
        y: Vec2 { x: 3_i32, y: 5 },
    };
    let diag = m.diagonal();
    // component 0 = column[0][0] = 9
    assert_eq!(diag[0], 9);
    // component 1 = column[1][1] = 5
    assert_eq!(diag[1], 5);
}

// [num::Matrix::diagonal.1] — off-diagonal elements are not included
#[test]
fn diagonal_ignores_off_diagonal_elements() {
    let m = Mat2x2 {
        x: Vec2 { x: 1_i32, y: 100 },
        y: Vec2 { x: 200_i32, y: 2 },
    };
    let diag = m.diagonal();
    assert_eq!(diag[0], 1);
    assert_eq!(diag[1], 2);
}

// [num::Matrix::trace.1]
#[test]
fn trace_is_sum_of_diagonal_components() {
    let m = Mat2x2 {
        x: Vec2 { x: 7_i32, y: 2 },
        y: Vec2 { x: 3_i32, y: 9 },
    };
    // diagonal = (7, 9), trace = 16
    assert_eq!(m.trace(), 16);
}

// [num::Matrix::trace.1] — trace of zero matrix
#[test]
fn trace_of_zero_matrix_is_zero() {
    let m = Mat2x2 {
        x: Vec2 { x: 0_i32, y: 0 },
        y: Vec2 { x: 0_i32, y: 0 },
    };
    assert_eq!(m.trace(), 0);
}

// [num::Matrix::trace.1] — trace equals diagonal sum for identity
#[test]
fn trace_of_identity_equals_dimension() {
    let m = Mat2x2::<i32>::IDENTITY;
    assert_eq!(m.trace(), 2);
}

// [num::Matrix::mul_elements.1]
#[test]
fn mul_elements_produces_component_wise_product() {
    let a = Mat2x2 {
        x: Vec2 { x: 2_i32, y: 3 },
        y: Vec2 { x: 4_i32, y: 5 },
    };
    let b = Mat2x2 {
        x: Vec2 { x: 6_i32, y: 7 },
        y: Vec2 { x: 8_i32, y: 9 },
    };
    let c = a.mul_elements(b);
    assert_eq!(c[0][0], 12); // 2 * 6
    assert_eq!(c[0][1], 21); // 3 * 7
    assert_eq!(c[1][0], 32); // 4 * 8
    assert_eq!(c[1][1], 45); // 5 * 9
}

// [num::Matrix::mul_elements.1] — multiplying by identity of elements (all ones)
#[test]
fn mul_elements_by_all_ones_returns_self() {
    let a = Mat2x2 {
        x: Vec2 { x: 3_i32, y: 7 },
        y: Vec2 { x: 11_i32, y: 13 },
    };
    let ones = Mat2x2 {
        x: Vec2 { x: 1_i32, y: 1 },
        y: Vec2 { x: 1_i32, y: 1 },
    };
    let c = a.mul_elements(ones);
    assert_eq!(c[0][0], 3);
    assert_eq!(c[0][1], 7);
    assert_eq!(c[1][0], 11);
    assert_eq!(c[1][1], 13);
}

// [num::Matrix::outer.1]
#[test]
fn outer_column_i_is_column_vec_scaled_by_row_component_i() {
    let col = Vec2 { x: 2_i32, y: 3 };
    let row = Vec2 { x: 4_i32, y: 5 };
    let m = Mat2x2::outer(col, row);
    // column 0 = col * row[0] = (2*4, 3*4) = (8, 12)
    assert_eq!(m[0][0], 8);
    assert_eq!(m[0][1], 12);
    // column 1 = col * row[1] = (2*5, 3*5) = (10, 15)
    assert_eq!(m[1][0], 10);
    assert_eq!(m[1][1], 15);
}

// [num::Matrix::outer.1] — column vector scaled by zero produces zero column
#[test]
fn outer_with_zero_row_component_gives_zero_column() {
    let col = Vec2 { x: 5_i32, y: 6 };
    let row = Vec2 { x: 0_i32, y: 3 };
    let m = Mat2x2::outer(col, row);
    // column 0 = col * row[0] = col * 0 = (0, 0)
    assert_eq!(m[0][0], 0);
    assert_eq!(m[0][1], 0);
    // column 1 = col * row[1] = (5*3, 6*3) = (15, 18)
    assert_eq!(m[1][0], 15);
    assert_eq!(m[1][1], 18);
}
