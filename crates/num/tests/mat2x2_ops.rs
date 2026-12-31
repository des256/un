use num::{Mat2x2, Matrix, Vec2};

fn mk(c0x: i32, c0y: i32, c1x: i32, c1y: i32) -> Mat2x2<i32> {
    Mat2x2 {
        x: Vec2 { x: c0x, y: c0y },
        y: Vec2 { x: c1x, y: c1y },
    }
}

// [num::Matrix.2]
#[test]
fn matrix_mul_is_matrix_product() {
    // col-major: A.col0=(1,3), A.col1=(2,4); B.col0=(5,7), B.col1=(6,8)
    // (A*B).col0 = A*(5,7) = (1*5+2*7, 3*5+4*7) = (19,43)
    // (A*B).col1 = A*(6,8) = (1*6+2*8, 3*6+4*8) = (22,50)
    let a = mk(1, 3, 2, 4);
    let b = mk(5, 7, 6, 8);
    let c = a * b;
    assert_eq!(c.column(0), Vec2 { x: 19, y: 43 });
    assert_eq!(c.column(1), Vec2 { x: 22, y: 50 });
}

// [num::Matrix.2]
#[test]
fn matrix_mul_identity_right() {
    let a = mk(1, 3, 2, 4);
    let id = Mat2x2::<i32>::IDENTITY;
    assert_eq!(a * id, a);
}

// [num::Matrix.2]
#[test]
fn matrix_mul_identity_left() {
    let a = mk(1, 3, 2, 4);
    let id = Mat2x2::<i32>::IDENTITY;
    assert_eq!(id * a, a);
}

// [num::Matrix.3]
#[test]
fn matrix_mul_vector_column_product() {
    // A.col0=(1,3), A.col1=(2,4), v=(5,6)
    // A*v = (1*5+2*6, 3*5+4*6) = (17,39)
    let a = mk(1, 3, 2, 4);
    let v = Vec2 { x: 5_i32, y: 6 };
    assert_eq!(a * v, Vec2 { x: 17, y: 39 });
}

// [num::Matrix.3]
#[test]
fn matrix_mul_vector_identity() {
    let v = Vec2 { x: 3_i32, y: 7 };
    let id = Mat2x2::<i32>::IDENTITY;
    assert_eq!(id * v, v);
}

// [num::Matrix.4]
#[test]
fn matrix_add_per_column() {
    let a = mk(1, 3, 2, 4);
    let b = mk(5, 7, 6, 8);
    let c = a + b;
    assert_eq!(c.column(0), Vec2 { x: 6, y: 10 });
    assert_eq!(c.column(1), Vec2 { x: 8, y: 12 });
}

// [num::Matrix.4]
#[test]
fn matrix_sub_per_column() {
    let a = mk(10, 20, 30, 40);
    let b = mk(1, 2, 3, 4);
    let c = a - b;
    assert_eq!(c.column(0), Vec2 { x: 9, y: 18 });
    assert_eq!(c.column(1), Vec2 { x: 27, y: 36 });
}

// [num::Matrix.5]
#[test]
fn matrix_mul_scalar_per_column() {
    let a = mk(2, 4, 6, 8);
    let c = a * 3_i32;
    assert_eq!(c.column(0), Vec2 { x: 6, y: 12 });
    assert_eq!(c.column(1), Vec2 { x: 18, y: 24 });
}

// [num::Matrix.5]
#[test]
fn matrix_div_scalar_per_column() {
    let a = mk(6, 12, 9, 15);
    let c = a / 3_i32;
    assert_eq!(c.column(0), Vec2 { x: 2, y: 4 });
    assert_eq!(c.column(1), Vec2 { x: 3, y: 5 });
}

// [num::Matrix.5]
#[test]
fn matrix_rem_scalar_per_column() {
    // 7%5=2, 13%5=3, 10%5=0, 11%5=1
    let a = mk(7, 13, 10, 11);
    let c = a % 5_i32;
    assert_eq!(c.column(0), Vec2 { x: 2, y: 3 });
    assert_eq!(c.column(1), Vec2 { x: 0, y: 1 });
}

// [num::Matrix.6]
#[test]
fn add_assign_matches_add() {
    let a = mk(1, 3, 2, 4);
    let b = mk(5, 7, 6, 8);
    let expected = a + b;
    let mut lhs = a;
    lhs += b;
    assert_eq!(lhs, expected);
}

// [num::Matrix.6]
#[test]
fn sub_assign_matches_sub() {
    let a = mk(10, 20, 30, 40);
    let b = mk(1, 2, 3, 4);
    let expected = a - b;
    let mut lhs = a;
    lhs -= b;
    assert_eq!(lhs, expected);
}

// [num::Matrix.6]
#[test]
fn mul_assign_matrix_matches_mul() {
    let a = mk(1, 3, 2, 4);
    let b = mk(5, 7, 6, 8);
    let expected = a * b;
    let mut lhs = a;
    lhs *= b;
    assert_eq!(lhs, expected);
}

// [num::Matrix.6]
#[test]
fn mul_assign_scalar_matches_mul() {
    let a = mk(2, 4, 6, 8);
    let expected = a * 3_i32;
    let mut lhs = a;
    lhs *= 3_i32;
    assert_eq!(lhs, expected);
}

// [num::Matrix.6]
#[test]
fn div_assign_scalar_matches_div() {
    let a = mk(6, 12, 9, 15);
    let expected = a / 3_i32;
    let mut lhs = a;
    lhs /= 3_i32;
    assert_eq!(lhs, expected);
}

// [num::Matrix.6]
#[test]
fn rem_assign_scalar_matches_rem() {
    let a = mk(7, 13, 10, 11);
    let expected = a % 5_i32;
    let mut lhs = a;
    lhs %= 5_i32;
    assert_eq!(lhs, expected);
}

// [num::Matrix.7]
#[test]
fn index_gives_column() {
    let a = mk(1, 3, 2, 4);
    assert_eq!(a[0], a.column(0));
    assert_eq!(a[1], a.column(1));
}

// [num::Matrix.7]
#[test]
fn index_mut_gives_column() {
    let new_col = Vec2 { x: 99_i32, y: 88 };
    let mut a = mk(1, 3, 2, 4);
    a[0] = new_col;
    assert_eq!(a.column(0), new_col);
}

// [num::Matrix.8]
#[test]
#[should_panic]
fn index_panics_out_of_bounds() {
    let a = Mat2x2::<i32>::IDENTITY;
    let _ = a[2];
}

// [num::Matrix.8]
#[test]
#[should_panic]
fn index_mut_panics_out_of_bounds() {
    let mut a = Mat2x2::<i32>::IDENTITY;
    a[2] = Vec2 { x: 0, y: 0 };
}

// [num::Mat2x2.3]
#[test]
fn mat2x2_neg_negates_each_column_i32() {
    let m = Mat2x2::<i32> {
        x: Vec2 { x: 1, y: -3 },
        y: Vec2 { x: -2, y: 4 },
    };
    let neg = -m;
    assert_eq!(neg.column(0), Vec2 { x: -1, y: 3 });
    assert_eq!(neg.column(1), Vec2 { x: 2, y: -4 });
}

// [num::Mat2x2.3]
#[test]
fn mat2x2_neg_negates_each_column_f32() {
    let m = Mat2x2::<f32> {
        x: Vec2 {
            x: 1.5_f32,
            y: -3.0,
        },
        y: Vec2 {
            x: -2.5_f32,
            y: 4.0,
        },
    };
    let neg = -m;
    assert_eq!(
        neg.column(0),
        Vec2 {
            x: -1.5_f32,
            y: 3.0
        }
    );
    assert_eq!(
        neg.column(1),
        Vec2 {
            x: 2.5_f32,
            y: -4.0
        }
    );
}
