use num::{Mat3x3, Matrix, Vec3};

fn mk(
    c0x: i32,
    c0y: i32,
    c0z: i32,
    c1x: i32,
    c1y: i32,
    c1z: i32,
    c2x: i32,
    c2y: i32,
    c2z: i32,
) -> Mat3x3<i32> {
    Mat3x3 {
        x: Vec3 {
            x: c0x,
            y: c0y,
            z: c0z,
        },
        y: Vec3 {
            x: c1x,
            y: c1y,
            z: c1z,
        },
        z: Vec3 {
            x: c2x,
            y: c2y,
            z: c2z,
        },
    }
}

fn vi(x: i32, y: i32, z: i32) -> Vec3<i32> {
    Vec3 { x, y, z }
}

// [num::Matrix.2]
#[test]
fn matrix_mul_is_matrix_product() {
    // A: col0=(1,2,3), col1=(4,5,6), col2=(7,8,9)
    // B: col0=(9,8,7), col1=(6,5,4), col2=(3,2,1)
    // (A*B).col0 = A*(9,8,7): row0=1*9+4*8+7*7=90, row1=2*9+5*8+8*7=114, row2=3*9+6*8+9*7=138
    // (A*B).col1 = A*(6,5,4): row0=1*6+4*5+7*4=54, row1=2*6+5*5+8*4=69,  row2=3*6+6*5+9*4=84
    // (A*B).col2 = A*(3,2,1): row0=1*3+4*2+7*1=18, row1=2*3+5*2+8*1=24,  row2=3*3+6*2+9*1=30
    let a = mk(1, 2, 3, 4, 5, 6, 7, 8, 9);
    let b = mk(9, 8, 7, 6, 5, 4, 3, 2, 1);
    let c = a * b;
    assert_eq!(c.column(0), vi(90, 114, 138));
    assert_eq!(c.column(1), vi(54, 69, 84));
    assert_eq!(c.column(2), vi(18, 24, 30));
}

// [num::Matrix.2]
#[test]
fn matrix_mul_identity_right() {
    let a = mk(1, 2, 3, 4, 5, 6, 7, 8, 9);
    let id = Mat3x3::<i32>::IDENTITY;
    assert_eq!(a * id, a);
}

// [num::Matrix.2]
#[test]
fn matrix_mul_identity_left() {
    let a = mk(1, 2, 3, 4, 5, 6, 7, 8, 9);
    let id = Mat3x3::<i32>::IDENTITY;
    assert_eq!(id * a, a);
}

// [num::Matrix.3]
#[test]
fn matrix_mul_vector_column_product() {
    // A: col0=(1,2,3), col1=(4,5,6), col2=(7,8,9), v=(1,2,3)
    // A*v: row0=1*1+4*2+7*3=30, row1=2*1+5*2+8*3=36, row2=3*1+6*2+9*3=42
    let a = mk(1, 2, 3, 4, 5, 6, 7, 8, 9);
    let vec = vi(1, 2, 3);
    assert_eq!(a * vec, vi(30, 36, 42));
}

// [num::Matrix.3]
#[test]
fn matrix_mul_vector_identity() {
    let vec = vi(3, 7, 11);
    let id = Mat3x3::<i32>::IDENTITY;
    assert_eq!(id * vec, vec);
}

// [num::Matrix.3]
#[test]
fn matrix_mul_vector_col_extraction() {
    // Multiplying by a basis vector extracts the matching column.
    let a = mk(1, 2, 3, 4, 5, 6, 7, 8, 9);
    assert_eq!(a * vi(1, 0, 0), a.column(0));
    assert_eq!(a * vi(0, 1, 0), a.column(1));
    assert_eq!(a * vi(0, 0, 1), a.column(2));
}

// [num::Matrix.4]
#[test]
fn matrix_add_per_column() {
    let a = mk(1, 2, 3, 4, 5, 6, 7, 8, 9);
    let b = mk(9, 8, 7, 6, 5, 4, 3, 2, 1);
    let c = a + b;
    assert_eq!(c.column(0), vi(10, 10, 10));
    assert_eq!(c.column(1), vi(10, 10, 10));
    assert_eq!(c.column(2), vi(10, 10, 10));
}

// [num::Matrix.4]
#[test]
fn matrix_sub_per_column() {
    let a = mk(10, 20, 30, 40, 50, 60, 70, 80, 90);
    let b = mk(1, 2, 3, 4, 5, 6, 7, 8, 9);
    let c = a - b;
    assert_eq!(c.column(0), vi(9, 18, 27));
    assert_eq!(c.column(1), vi(36, 45, 54));
    assert_eq!(c.column(2), vi(63, 72, 81));
}

// [num::Matrix.5]
#[test]
fn matrix_mul_scalar_per_column() {
    let a = mk(1, 2, 3, 4, 5, 6, 7, 8, 9);
    let c = a * 3_i32;
    assert_eq!(c.column(0), vi(3, 6, 9));
    assert_eq!(c.column(1), vi(12, 15, 18));
    assert_eq!(c.column(2), vi(21, 24, 27));
}

// [num::Matrix.5]
#[test]
fn matrix_div_scalar_per_column() {
    let a = mk(6, 12, 18, 24, 30, 36, 42, 48, 54);
    let c = a / 6_i32;
    assert_eq!(c.column(0), vi(1, 2, 3));
    assert_eq!(c.column(1), vi(4, 5, 6));
    assert_eq!(c.column(2), vi(7, 8, 9));
}

// [num::Matrix.5]
#[test]
fn matrix_rem_scalar_per_column() {
    // 7%5=2, 13%5=3, 11%5=1 | 10%5=0, 3%5=3, 9%5=4 | 14%5=4, 6%5=1, 8%5=3
    let a = mk(7, 13, 11, 10, 3, 9, 14, 6, 8);
    let c = a % 5_i32;
    assert_eq!(c.column(0), vi(2, 3, 1));
    assert_eq!(c.column(1), vi(0, 3, 4));
    assert_eq!(c.column(2), vi(4, 1, 3));
}

// [num::Matrix.6]
#[test]
fn add_assign_matches_add() {
    let a = mk(1, 2, 3, 4, 5, 6, 7, 8, 9);
    let b = mk(9, 8, 7, 6, 5, 4, 3, 2, 1);
    let expected = a + b;
    let mut lhs = a;
    lhs += b;
    assert_eq!(lhs, expected);
}

// [num::Matrix.6]
#[test]
fn sub_assign_matches_sub() {
    let a = mk(10, 20, 30, 40, 50, 60, 70, 80, 90);
    let b = mk(1, 2, 3, 4, 5, 6, 7, 8, 9);
    let expected = a - b;
    let mut lhs = a;
    lhs -= b;
    assert_eq!(lhs, expected);
}

// [num::Matrix.6]
#[test]
fn mul_assign_matrix_matches_mul() {
    let a = mk(1, 2, 3, 4, 5, 6, 7, 8, 9);
    let b = mk(9, 8, 7, 6, 5, 4, 3, 2, 1);
    let expected = a * b;
    let mut lhs = a;
    lhs *= b;
    assert_eq!(lhs, expected);
}

// [num::Matrix.6]
#[test]
fn mul_assign_scalar_matches_mul() {
    let a = mk(1, 2, 3, 4, 5, 6, 7, 8, 9);
    let expected = a * 3_i32;
    let mut lhs = a;
    lhs *= 3_i32;
    assert_eq!(lhs, expected);
}

// [num::Matrix.6]
#[test]
fn div_assign_scalar_matches_div() {
    let a = mk(6, 12, 18, 24, 30, 36, 42, 48, 54);
    let expected = a / 6_i32;
    let mut lhs = a;
    lhs /= 6_i32;
    assert_eq!(lhs, expected);
}

// [num::Matrix.6]
#[test]
fn rem_assign_scalar_matches_rem() {
    let a = mk(7, 13, 11, 10, 3, 9, 14, 6, 8);
    let expected = a % 5_i32;
    let mut lhs = a;
    lhs %= 5_i32;
    assert_eq!(lhs, expected);
}

// [num::Matrix.7]
#[test]
fn index_gives_column() {
    let a = mk(1, 2, 3, 4, 5, 6, 7, 8, 9);
    assert_eq!(a[0], a.column(0));
    assert_eq!(a[1], a.column(1));
    assert_eq!(a[2], a.column(2));
}

// [num::Matrix.7]
#[test]
fn index_mut_gives_column() {
    let new_col = vi(99, 88, 77);
    let mut a = mk(1, 2, 3, 4, 5, 6, 7, 8, 9);
    a[1] = new_col;
    assert_eq!(a.column(1), new_col);
}

// [num::Matrix.8]
#[test]
#[should_panic]
fn index_panics_out_of_bounds() {
    let a = Mat3x3::<i32>::IDENTITY;
    let _ = a[3];
}

// [num::Matrix.8]
#[test]
#[should_panic]
fn index_mut_panics_out_of_bounds() {
    let mut a = Mat3x3::<i32>::IDENTITY;
    a[3] = vi(0, 0, 0);
}

// [num::Mat3x3.3]
#[test]
fn mat3x3_neg_negates_each_column_i32() {
    let m = Mat3x3::<i32> {
        x: Vec3 { x: 1, y: -2, z: 3 },
        y: Vec3 { x: -4, y: 5, z: -6 },
        z: Vec3 { x: 7, y: -8, z: 9 },
    };
    let neg = -m;
    assert_eq!(neg.column(0), vi(-1, 2, -3));
    assert_eq!(neg.column(1), vi(4, -5, 6));
    assert_eq!(neg.column(2), vi(-7, 8, -9));
}

// [num::Mat3x3.3]
#[test]
fn mat3x3_neg_negates_each_column_f32() {
    let m = Mat3x3::<f32> {
        x: Vec3 {
            x: 1.5_f32,
            y: -2.0,
            z: 3.0,
        },
        y: Vec3 {
            x: -4.0_f32,
            y: 5.5,
            z: -6.0,
        },
        z: Vec3 {
            x: 7.0_f32,
            y: -8.5,
            z: 9.0,
        },
    };
    let neg = -m;
    assert_eq!(
        neg.column(0),
        Vec3 {
            x: -1.5_f32,
            y: 2.0,
            z: -3.0
        }
    );
    assert_eq!(
        neg.column(1),
        Vec3 {
            x: 4.0_f32,
            y: -5.5,
            z: 6.0
        }
    );
    assert_eq!(
        neg.column(2),
        Vec3 {
            x: -7.0_f32,
            y: 8.5,
            z: -9.0
        }
    );
}

// [num::Mat3x3.3]
#[test]
fn mat3x3_neg_negates_each_column_isize() {
    let m = Mat3x3::<isize> {
        x: Vec3 {
            x: 10,
            y: -20,
            z: 30,
        },
        y: Vec3 { x: -1, y: 2, z: -3 },
        z: Vec3 { x: 0, y: 5, z: -7 },
    };
    let neg = -m;
    assert_eq!(
        neg.column(0),
        Vec3 {
            x: -10_isize,
            y: 20,
            z: -30
        }
    );
    assert_eq!(
        neg.column(1),
        Vec3 {
            x: 1_isize,
            y: -2,
            z: 3
        }
    );
    assert_eq!(
        neg.column(2),
        Vec3 {
            x: 0_isize,
            y: -5,
            z: 7
        }
    );
}
