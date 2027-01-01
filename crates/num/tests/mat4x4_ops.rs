use num::{Mat4x4, Matrix, Vec4};

fn mk(
    c0x: i32,
    c0y: i32,
    c0z: i32,
    c0w: i32,
    c1x: i32,
    c1y: i32,
    c1z: i32,
    c1w: i32,
    c2x: i32,
    c2y: i32,
    c2z: i32,
    c2w: i32,
    c3x: i32,
    c3y: i32,
    c3z: i32,
    c3w: i32,
) -> Mat4x4<i32> {
    Mat4x4 {
        x: Vec4 {
            x: c0x,
            y: c0y,
            z: c0z,
            w: c0w,
        },
        y: Vec4 {
            x: c1x,
            y: c1y,
            z: c1z,
            w: c1w,
        },
        z: Vec4 {
            x: c2x,
            y: c2y,
            z: c2z,
            w: c2w,
        },
        w: Vec4 {
            x: c3x,
            y: c3y,
            z: c3z,
            w: c3w,
        },
    }
}

fn vi(x: i32, y: i32, z: i32, w: i32) -> Vec4<i32> {
    Vec4 { x, y, z, w }
}

// A: col0=(1,2,3,4), col1=(5,6,7,8), col2=(9,10,11,12), col3=(13,14,15,16)
fn mat_a() -> Mat4x4<i32> {
    mk(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16)
}

// B: col0=(1,2,3,4), col1=(5,6,7,8), col2=(9,10,11,12), col3=(13,14,15,16)  (same as A)
fn mat_b() -> Mat4x4<i32> {
    mk(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16)
}

// [num::Matrix.2]
#[test]
fn matrix_mul_is_matrix_product() {
    // col-major A=B: col0=(1,2,3,4), col1=(5,6,7,8), col2=(9,10,11,12), col3=(13,14,15,16)
    // (A*B).col0 = A*(1,2,3,4): rows: 1+10+27+52=90, 2+12+30+56=100, 3+14+33+60=110, 4+16+36+64=120
    // (A*B).col1 = A*(5,6,7,8): rows: 5+30+63+104=202, 10+36+70+112=228, 15+42+77+120=254, 20+48+84+128=280
    // (A*B).col2 = A*(9,10,11,12): rows: 9+50+99+156=314, 18+60+110+168=356, 27+70+121+180=398, 36+80+132+192=440
    // (A*B).col3 = A*(13,14,15,16): rows: 13+70+135+208=426, 26+84+150+224=484, 39+98+165+240=542, 52+112+180+256=600
    let a = mat_a();
    let b = mat_b();
    let c = a * b;
    assert_eq!(c.column(0), vi(90, 100, 110, 120));
    assert_eq!(c.column(1), vi(202, 228, 254, 280));
    assert_eq!(c.column(2), vi(314, 356, 398, 440));
    assert_eq!(c.column(3), vi(426, 484, 542, 600));
}

// [num::Matrix.2]
#[test]
fn matrix_mul_identity_right() {
    let a = mat_a();
    let id = Mat4x4::<i32>::IDENTITY;
    assert_eq!(a * id, a);
}

// [num::Matrix.2]
#[test]
fn matrix_mul_identity_left() {
    let a = mat_a();
    let id = Mat4x4::<i32>::IDENTITY;
    assert_eq!(id * a, a);
}

// [num::Matrix.3]
#[test]
fn matrix_mul_vector_column_product() {
    // A * (1,2,3,4): row0=1+10+27+52=90, row1=2+12+30+56=100, row2=3+14+33+60=110, row3=4+16+36+64=120
    let a = mat_a();
    let v = vi(1, 2, 3, 4);
    assert_eq!(a * v, vi(90, 100, 110, 120));
}

// [num::Matrix.3]
#[test]
fn matrix_mul_vector_identity() {
    let v = vi(3, 7, 11, 13);
    let id = Mat4x4::<i32>::IDENTITY;
    assert_eq!(id * v, v);
}

// [num::Matrix.3]
#[test]
fn matrix_mul_vector_col_extraction() {
    // Multiplying by a basis vector extracts the matching column.
    let a = mat_a();
    assert_eq!(a * vi(1, 0, 0, 0), a.column(0));
    assert_eq!(a * vi(0, 1, 0, 0), a.column(1));
    assert_eq!(a * vi(0, 0, 1, 0), a.column(2));
    assert_eq!(a * vi(0, 0, 0, 1), a.column(3));
}

// [num::Matrix.4]
#[test]
fn matrix_add_per_column() {
    let a = mk(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16);
    let b = mk(16, 15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1);
    let c = a + b;
    assert_eq!(c.column(0), vi(17, 17, 17, 17));
    assert_eq!(c.column(1), vi(17, 17, 17, 17));
    assert_eq!(c.column(2), vi(17, 17, 17, 17));
    assert_eq!(c.column(3), vi(17, 17, 17, 17));
}

// [num::Matrix.4]
#[test]
fn matrix_sub_per_column() {
    let a = mk(
        10, 20, 30, 40, 50, 60, 70, 80, 90, 100, 110, 120, 130, 140, 150, 160,
    );
    let b = mk(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16);
    let c = a - b;
    assert_eq!(c.column(0), vi(9, 18, 27, 36));
    assert_eq!(c.column(1), vi(45, 54, 63, 72));
    assert_eq!(c.column(2), vi(81, 90, 99, 108));
    assert_eq!(c.column(3), vi(117, 126, 135, 144));
}

// [num::Matrix.5]
#[test]
fn matrix_mul_scalar_per_column() {
    let a = mk(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16);
    let c = a * 3_i32;
    assert_eq!(c.column(0), vi(3, 6, 9, 12));
    assert_eq!(c.column(1), vi(15, 18, 21, 24));
    assert_eq!(c.column(2), vi(27, 30, 33, 36));
    assert_eq!(c.column(3), vi(39, 42, 45, 48));
}

// [num::Matrix.5]
#[test]
fn matrix_div_scalar_per_column() {
    let a = mk(
        6, 12, 18, 24, 30, 36, 42, 48, 54, 60, 66, 72, 78, 84, 90, 96,
    );
    let c = a / 6_i32;
    assert_eq!(c.column(0), vi(1, 2, 3, 4));
    assert_eq!(c.column(1), vi(5, 6, 7, 8));
    assert_eq!(c.column(2), vi(9, 10, 11, 12));
    assert_eq!(c.column(3), vi(13, 14, 15, 16));
}

// [num::Matrix.5]
#[test]
fn matrix_rem_scalar_per_column() {
    // 7%5=2, 13%5=3, 11%5=1, 3%5=3 | 10%5=0, 8%5=3, 9%5=4, 6%5=1
    // 14%5=4, 2%5=2, 17%5=2, 22%5=2 | 1%5=1, 4%5=4, 19%5=4, 12%5=2
    let a = mk(7, 13, 11, 3, 10, 8, 9, 6, 14, 2, 17, 22, 1, 4, 19, 12);
    let c = a % 5_i32;
    assert_eq!(c.column(0), vi(2, 3, 1, 3));
    assert_eq!(c.column(1), vi(0, 3, 4, 1));
    assert_eq!(c.column(2), vi(4, 2, 2, 2));
    assert_eq!(c.column(3), vi(1, 4, 4, 2));
}

// [num::Matrix.6]
#[test]
fn add_assign_matches_add() {
    let a = mat_a();
    let b = mk(16, 15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1);
    let expected = a + b;
    let mut lhs = a;
    lhs += b;
    assert_eq!(lhs, expected);
}

// [num::Matrix.6]
#[test]
fn sub_assign_matches_sub() {
    let a = mk(
        10, 20, 30, 40, 50, 60, 70, 80, 90, 100, 110, 120, 130, 140, 150, 160,
    );
    let b = mat_a();
    let expected = a - b;
    let mut lhs = a;
    lhs -= b;
    assert_eq!(lhs, expected);
}

// [num::Matrix.6]
#[test]
fn mul_assign_matrix_matches_mul() {
    let a = mat_a();
    let b = mk(16, 15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1);
    let expected = a * b;
    let mut lhs = a;
    lhs *= b;
    assert_eq!(lhs, expected);
}

// [num::Matrix.6]
#[test]
fn mul_assign_scalar_matches_mul() {
    let a = mat_a();
    let expected = a * 3_i32;
    let mut lhs = a;
    lhs *= 3_i32;
    assert_eq!(lhs, expected);
}

// [num::Matrix.6]
#[test]
fn div_assign_scalar_matches_div() {
    let a = mk(
        6, 12, 18, 24, 30, 36, 42, 48, 54, 60, 66, 72, 78, 84, 90, 96,
    );
    let expected = a / 6_i32;
    let mut lhs = a;
    lhs /= 6_i32;
    assert_eq!(lhs, expected);
}

// [num::Matrix.6]
#[test]
fn rem_assign_scalar_matches_rem() {
    let a = mk(7, 13, 11, 3, 10, 8, 9, 6, 14, 2, 17, 22, 1, 4, 19, 12);
    let expected = a % 5_i32;
    let mut lhs = a;
    lhs %= 5_i32;
    assert_eq!(lhs, expected);
}

// [num::Matrix.7]
#[test]
fn index_gives_column() {
    let a = mat_a();
    assert_eq!(a[0], a.column(0));
    assert_eq!(a[1], a.column(1));
    assert_eq!(a[2], a.column(2));
    assert_eq!(a[3], a.column(3));
}

// [num::Matrix.7]
#[test]
fn index_mut_gives_column() {
    let new_col = vi(99, 88, 77, 66);
    let mut a = mat_a();
    a[2] = new_col;
    assert_eq!(a.column(2), new_col);
}

// [num::Matrix.8]
#[test]
#[should_panic]
fn index_panics_out_of_bounds() {
    let a = Mat4x4::<i32>::IDENTITY;
    let _ = a[4];
}

// [num::Matrix.8]
#[test]
#[should_panic]
fn index_mut_panics_out_of_bounds() {
    let mut a = Mat4x4::<i32>::IDENTITY;
    a[4] = vi(0, 0, 0, 0);
}

// [num::Mat4x4.3]
#[test]
fn mat4x4_neg_negates_each_column_i32() {
    let m = Mat4x4::<i32> {
        x: Vec4 {
            x: 1,
            y: -2,
            z: 3,
            w: -4,
        },
        y: Vec4 {
            x: -5,
            y: 6,
            z: -7,
            w: 8,
        },
        z: Vec4 {
            x: 9,
            y: -10,
            z: 11,
            w: -12,
        },
        w: Vec4 {
            x: -13,
            y: 14,
            z: -15,
            w: 16,
        },
    };
    let neg = -m;
    assert_eq!(neg.column(0), vi(-1, 2, -3, 4));
    assert_eq!(neg.column(1), vi(5, -6, 7, -8));
    assert_eq!(neg.column(2), vi(-9, 10, -11, 12));
    assert_eq!(neg.column(3), vi(13, -14, 15, -16));
}

// [num::Mat4x4.3]
#[test]
fn mat4x4_neg_negates_each_column_f32() {
    let m = Mat4x4::<f32> {
        x: Vec4 {
            x: 1.5_f32,
            y: -2.0,
            z: 3.0,
            w: -4.5,
        },
        y: Vec4 {
            x: -5.0_f32,
            y: 6.5,
            z: -7.0,
            w: 8.0,
        },
        z: Vec4 {
            x: 9.0_f32,
            y: -10.5,
            z: 11.0,
            w: -12.0,
        },
        w: Vec4 {
            x: -13.0_f32,
            y: 14.5,
            z: -15.0,
            w: 16.0,
        },
    };
    let neg = -m;
    assert_eq!(
        neg.column(0),
        Vec4 {
            x: -1.5_f32,
            y: 2.0,
            z: -3.0,
            w: 4.5
        }
    );
    assert_eq!(
        neg.column(1),
        Vec4 {
            x: 5.0_f32,
            y: -6.5,
            z: 7.0,
            w: -8.0
        }
    );
    assert_eq!(
        neg.column(2),
        Vec4 {
            x: -9.0_f32,
            y: 10.5,
            z: -11.0,
            w: 12.0
        }
    );
    assert_eq!(
        neg.column(3),
        Vec4 {
            x: 13.0_f32,
            y: -14.5,
            z: 15.0,
            w: -16.0
        }
    );
}

// [num::Mat4x4.3]
#[test]
fn mat4x4_neg_negates_each_column_isize() {
    let m = Mat4x4::<isize> {
        x: Vec4 {
            x: 10,
            y: -20,
            z: 30,
            w: -40,
        },
        y: Vec4 {
            x: -1,
            y: 2,
            z: -3,
            w: 4,
        },
        z: Vec4 {
            x: 0,
            y: 5,
            z: -7,
            w: 11,
        },
        w: Vec4 {
            x: -100,
            y: 200,
            z: -300,
            w: 400,
        },
    };
    let neg = -m;
    assert_eq!(
        neg.column(0),
        Vec4 {
            x: -10_isize,
            y: 20,
            z: -30,
            w: 40
        }
    );
    assert_eq!(
        neg.column(1),
        Vec4 {
            x: 1_isize,
            y: -2,
            z: 3,
            w: -4
        }
    );
    assert_eq!(
        neg.column(2),
        Vec4 {
            x: 0_isize,
            y: -5,
            z: 7,
            w: -11
        }
    );
    assert_eq!(
        neg.column(3),
        Vec4 {
            x: 100_isize,
            y: -200,
            z: 300,
            w: -400
        }
    );
}
