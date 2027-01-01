use num::Vec4;

// [num::Vector.1]
#[test]
fn index_zero_is_x() {
    let v = Vec4 {
        x: 3_i32,
        y: 7_i32,
        z: 11_i32,
        w: 13_i32,
    };
    assert_eq!(v[0], v.x);
}

// [num::Vector.1]
#[test]
fn index_one_is_y() {
    let v = Vec4 {
        x: 3_i32,
        y: 7_i32,
        z: 11_i32,
        w: 13_i32,
    };
    assert_eq!(v[1], v.y);
}

// [num::Vector.1]
#[test]
fn index_two_is_z() {
    let v = Vec4 {
        x: 3_i32,
        y: 7_i32,
        z: 11_i32,
        w: 13_i32,
    };
    assert_eq!(v[2], v.z);
}

// [num::Vector.1]
#[test]
fn index_three_is_w() {
    let v = Vec4 {
        x: 3_i32,
        y: 7_i32,
        z: 11_i32,
        w: 13_i32,
    };
    assert_eq!(v[3], v.w);
}

// [num::Vector.1]
#[test]
fn index_mut_zero_modifies_x() {
    let mut v = Vec4 {
        x: 1_i32,
        y: 2_i32,
        z: 3_i32,
        w: 4_i32,
    };
    v[0] = 42;
    assert_eq!(v.x, 42);
    assert_eq!(v.y, 2);
    assert_eq!(v.z, 3);
    assert_eq!(v.w, 4);
}

// [num::Vector.1]
#[test]
fn index_mut_one_modifies_y() {
    let mut v = Vec4 {
        x: 1_i32,
        y: 2_i32,
        z: 3_i32,
        w: 4_i32,
    };
    v[1] = 42;
    assert_eq!(v.x, 1);
    assert_eq!(v.y, 42);
    assert_eq!(v.z, 3);
    assert_eq!(v.w, 4);
}

// [num::Vector.1]
#[test]
fn index_mut_two_modifies_z() {
    let mut v = Vec4 {
        x: 1_i32,
        y: 2_i32,
        z: 3_i32,
        w: 4_i32,
    };
    v[2] = 42;
    assert_eq!(v.x, 1);
    assert_eq!(v.y, 2);
    assert_eq!(v.z, 42);
    assert_eq!(v.w, 4);
}

// [num::Vector.1]
#[test]
fn index_mut_three_modifies_w() {
    let mut v = Vec4 {
        x: 1_i32,
        y: 2_i32,
        z: 3_i32,
        w: 4_i32,
    };
    v[3] = 42;
    assert_eq!(v.x, 1);
    assert_eq!(v.y, 2);
    assert_eq!(v.z, 3);
    assert_eq!(v.w, 42);
}

// [num::Vector.2]
#[test]
#[should_panic]
fn index_at_dim_panics() {
    let v = Vec4 {
        x: 1_i32,
        y: 2_i32,
        z: 3_i32,
        w: 4_i32,
    };
    let _ = v[4]; // DIM = 4, so index 4 is out of bounds
}

// [num::Vector.2]
#[test]
#[should_panic]
fn index_beyond_dim_panics() {
    let v = Vec4 {
        x: 1_i32,
        y: 2_i32,
        z: 3_i32,
        w: 4_i32,
    };
    let _ = v[100];
}

// [num::Vector.3]
#[test]
fn add_is_component_wise() {
    let a = Vec4 {
        x: 1_i32,
        y: 2_i32,
        z: 3_i32,
        w: 4_i32,
    };
    let b = Vec4 {
        x: 5_i32,
        y: 6_i32,
        z: 7_i32,
        w: 8_i32,
    };
    let c = a + b;
    assert_eq!(c.x, a.x + b.x);
    assert_eq!(c.y, a.y + b.y);
    assert_eq!(c.z, a.z + b.z);
    assert_eq!(c.w, a.w + b.w);
}

// [num::Vector.3]
#[test]
fn sub_is_component_wise() {
    let a = Vec4 {
        x: 10_i32,
        y: 20_i32,
        z: 30_i32,
        w: 40_i32,
    };
    let b = Vec4 {
        x: 3_i32,
        y: 5_i32,
        z: 7_i32,
        w: 9_i32,
    };
    let c = a - b;
    assert_eq!(c.x, a.x - b.x);
    assert_eq!(c.y, a.y - b.y);
    assert_eq!(c.z, a.z - b.z);
    assert_eq!(c.w, a.w - b.w);
}

// [num::Vector.3]
#[test]
fn mul_vec_is_component_wise() {
    let a = Vec4 {
        x: 2_i32,
        y: 3_i32,
        z: 4_i32,
        w: 5_i32,
    };
    let b = Vec4 {
        x: 6_i32,
        y: 7_i32,
        z: 8_i32,
        w: 9_i32,
    };
    let c = a * b;
    assert_eq!(c.x, a.x * b.x);
    assert_eq!(c.y, a.y * b.y);
    assert_eq!(c.z, a.z * b.z);
    assert_eq!(c.w, a.w * b.w);
}

// [num::Vector.3]
#[test]
fn div_vec_is_component_wise() {
    let a = Vec4 {
        x: 10_i32,
        y: 21_i32,
        z: 36_i32,
        w: 50_i32,
    };
    let b = Vec4 {
        x: 2_i32,
        y: 3_i32,
        z: 4_i32,
        w: 5_i32,
    };
    let c = a / b;
    assert_eq!(c.x, a.x / b.x);
    assert_eq!(c.y, a.y / b.y);
    assert_eq!(c.z, a.z / b.z);
    assert_eq!(c.w, a.w / b.w);
}

// [num::Vector.3]
#[test]
fn rem_vec_is_component_wise() {
    let a = Vec4 {
        x: 10_i32,
        y: 21_i32,
        z: 37_i32,
        w: 53_i32,
    };
    let b = Vec4 {
        x: 3_i32,
        y: 4_i32,
        z: 5_i32,
        w: 7_i32,
    };
    let c = a % b;
    assert_eq!(c.x, a.x % b.x);
    assert_eq!(c.y, a.y % b.y);
    assert_eq!(c.z, a.z % b.z);
    assert_eq!(c.w, a.w % b.w);
}

// [num::Vector.4]
#[test]
fn mul_scalar_applies_to_each_component() {
    let v = Vec4 {
        x: 3_i32,
        y: 5_i32,
        z: 7_i32,
        w: 9_i32,
    };
    let s = 4_i32;
    let result = v * s;
    assert_eq!(result.x, v.x * s);
    assert_eq!(result.y, v.y * s);
    assert_eq!(result.z, v.z * s);
    assert_eq!(result.w, v.w * s);
}

// [num::Vector.4]
#[test]
fn div_scalar_right_operand() {
    // 10/3 = 3; if scalar were on the left, 3/10 = 0 — different values confirm order
    let v = Vec4 {
        x: 10_i32,
        y: 21_i32,
        z: 36_i32,
        w: 50_i32,
    };
    let s = 3_i32;
    let result = v / s;
    assert_eq!(result.x, v.x / s); // 10/3 = 3
    assert_eq!(result.y, v.y / s); // 21/3 = 7
    assert_eq!(result.z, v.z / s); // 36/3 = 12
    assert_eq!(result.w, v.w / s); // 50/3 = 16
}

// [num::Vector.4]
#[test]
fn rem_scalar_right_operand() {
    // 10%3 = 1; if scalar were on the left, 3%10 = 3 — different values confirm order
    let v = Vec4 {
        x: 10_i32,
        y: 21_i32,
        z: 37_i32,
        w: 53_i32,
    };
    let s = 3_i32;
    let result = v % s;
    assert_eq!(result.x, v.x % s); // 10%3 = 1
    assert_eq!(result.y, v.y % s); // 21%3 = 0
    assert_eq!(result.z, v.z % s); // 37%3 = 1
    assert_eq!(result.w, v.w % s); // 53%3 = 2
}

// [num::Vector.5]
#[test]
fn add_assign_matches_add() {
    let a = Vec4 {
        x: 1_i32,
        y: 2_i32,
        z: 3_i32,
        w: 4_i32,
    };
    let b = Vec4 {
        x: 5_i32,
        y: 6_i32,
        z: 7_i32,
        w: 8_i32,
    };
    let expected = a + b;
    let mut lhs = a;
    lhs += b;
    assert_eq!(lhs, expected);
}

// [num::Vector.5]
#[test]
fn sub_assign_matches_sub() {
    let a = Vec4 {
        x: 10_i32,
        y: 20_i32,
        z: 30_i32,
        w: 40_i32,
    };
    let b = Vec4 {
        x: 3_i32,
        y: 5_i32,
        z: 7_i32,
        w: 9_i32,
    };
    let expected = a - b;
    let mut lhs = a;
    lhs -= b;
    assert_eq!(lhs, expected);
}

// [num::Vector.5]
#[test]
fn mul_assign_vec_matches_mul() {
    let a = Vec4 {
        x: 2_i32,
        y: 3_i32,
        z: 4_i32,
        w: 5_i32,
    };
    let b = Vec4 {
        x: 6_i32,
        y: 7_i32,
        z: 8_i32,
        w: 9_i32,
    };
    let expected = a * b;
    let mut lhs = a;
    lhs *= b;
    assert_eq!(lhs, expected);
}

// [num::Vector.5]
#[test]
fn div_assign_vec_matches_div() {
    let a = Vec4 {
        x: 10_i32,
        y: 21_i32,
        z: 36_i32,
        w: 50_i32,
    };
    let b = Vec4 {
        x: 2_i32,
        y: 3_i32,
        z: 4_i32,
        w: 5_i32,
    };
    let expected = a / b;
    let mut lhs = a;
    lhs /= b;
    assert_eq!(lhs, expected);
}

// [num::Vector.5]
#[test]
fn rem_assign_vec_matches_rem() {
    let a = Vec4 {
        x: 10_i32,
        y: 21_i32,
        z: 37_i32,
        w: 53_i32,
    };
    let b = Vec4 {
        x: 3_i32,
        y: 4_i32,
        z: 5_i32,
        w: 7_i32,
    };
    let expected = a % b;
    let mut lhs = a;
    lhs %= b;
    assert_eq!(lhs, expected);
}

// [num::Vector.5]
#[test]
fn mul_assign_scalar_matches_mul_scalar() {
    let v = Vec4 {
        x: 3_i32,
        y: 5_i32,
        z: 7_i32,
        w: 9_i32,
    };
    let s = 4_i32;
    let expected = v * s;
    let mut lhs = v;
    lhs *= s;
    assert_eq!(lhs, expected);
}

// [num::Vector.5]
#[test]
fn div_assign_scalar_matches_div_scalar() {
    let v = Vec4 {
        x: 10_i32,
        y: 21_i32,
        z: 36_i32,
        w: 50_i32,
    };
    let s = 3_i32;
    let expected = v / s;
    let mut lhs = v;
    lhs /= s;
    assert_eq!(lhs, expected);
}

// [num::Vector.5]
#[test]
fn rem_assign_scalar_matches_rem_scalar() {
    let v = Vec4 {
        x: 10_i32,
        y: 21_i32,
        z: 37_i32,
        w: 53_i32,
    };
    let s = 3_i32;
    let expected = v % s;
    let mut lhs = v;
    lhs %= s;
    assert_eq!(lhs, expected);
}

// [num::Vec4.3]
#[test]
fn mul_assign_scalar_exists_and_works() {
    let v = Vec4 {
        x: 3_i32,
        y: 5_i32,
        z: 7_i32,
        w: 9_i32,
    };
    let s = 4_i32;
    let expected = v * s;
    let mut lhs = v;
    lhs *= s;
    assert_eq!(lhs, expected);
}

// [num::Vec4.3]
#[test]
fn div_assign_scalar_exists_and_works() {
    let v = Vec4 {
        x: 10_i32,
        y: 20_i32,
        z: 30_i32,
        w: 40_i32,
    };
    let s = 2_i32;
    let expected = v / s;
    let mut lhs = v;
    lhs /= s;
    assert_eq!(lhs, expected);
}

// [num::Vec4.3]
#[test]
fn rem_assign_scalar_exists_and_works() {
    let v = Vec4 {
        x: 10_i32,
        y: 21_i32,
        z: 37_i32,
        w: 53_i32,
    };
    let s = 3_i32;
    let expected = v % s;
    let mut lhs = v;
    lhs %= s;
    assert_eq!(lhs, expected);
}

// [num::Vec4.4]
#[test]
fn neg_i32_negates_each_component() {
    let v = Vec4 {
        x: 3_i32,
        y: -5_i32,
        z: 0_i32,
        w: 7_i32,
    };
    let neg = -v;
    assert_eq!(neg.x, -3_i32);
    assert_eq!(neg.y, 5_i32);
    assert_eq!(neg.z, 0_i32);
    assert_eq!(neg.w, -7_i32);
}

// [num::Vec4.4]
#[test]
fn neg_f64_negates_each_component() {
    let v = Vec4 {
        x: 1.5_f64,
        y: -2.5_f64,
        z: 3.0_f64,
        w: -4.0_f64,
    };
    let neg = -v;
    assert_eq!(neg.x, -1.5_f64);
    assert_eq!(neg.y, 2.5_f64);
    assert_eq!(neg.z, -3.0_f64);
    assert_eq!(neg.w, 4.0_f64);
}

// [num::Vec4.4]
#[test]
fn neg_f32_negates_each_component() {
    let v = Vec4 {
        x: 3.0_f32,
        y: -4.0_f32,
        z: 5.0_f32,
        w: -6.0_f32,
    };
    let neg = -v;
    assert_eq!(neg.x, -3.0_f32);
    assert_eq!(neg.y, 4.0_f32);
    assert_eq!(neg.z, -5.0_f32);
    assert_eq!(neg.w, 6.0_f32);
}

// [num::Vec4.4]
#[test]
fn neg_i64_negates_each_component() {
    let v = Vec4 {
        x: 100_i64,
        y: 200_i64,
        z: -300_i64,
        w: 400_i64,
    };
    let neg = -v;
    assert_eq!(neg.x, -100_i64);
    assert_eq!(neg.y, -200_i64);
    assert_eq!(neg.z, 300_i64);
    assert_eq!(neg.w, -400_i64);
}
