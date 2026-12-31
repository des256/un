use num::{Vec2, Vector};

// [num::Vector::splat.1]
#[test]
fn splat_all_components_equal_n() {
    let v: Vec2<i32> = Vec2::splat(7);
    assert_eq!(v.x, 7);
    assert_eq!(v.y, 7);
}

// [num::Vector::splat.1]
#[test]
fn splat_zero_f32() {
    let v: Vec2<f32> = Vec2::splat(0.0_f32);
    assert_eq!(v.x, 0.0_f32);
    assert_eq!(v.y, 0.0_f32);
}

// [num::Vector::splat.1]
#[test]
fn splat_negative_i32() {
    let v: Vec2<i32> = Vec2::splat(-3);
    assert_eq!(v.x, -3);
    assert_eq!(v.y, -3);
}

// [num::Vector::dot.1]
#[test]
fn dot_sum_of_products() {
    let a = Vec2 { x: 2_i32, y: 3_i32 };
    let b = Vec2 { x: 4_i32, y: 5_i32 };
    // 2*4 + 3*5 = 8 + 15 = 23
    assert_eq!(a.dot(b), 23);
}

// [num::Vector::dot.1]
#[test]
fn dot_with_zero_vector() {
    let a = Vec2 { x: 3_i32, y: 7_i32 };
    assert_eq!(a.dot(Vec2::<i32>::ZERO), 0);
}

// [num::Vector::dot.1]
#[test]
fn dot_f32() {
    let a = Vec2 {
        x: 1.0_f32,
        y: 2.0_f32,
    };
    let b = Vec2 {
        x: 3.0_f32,
        y: 4.0_f32,
    };
    // 1.0*3.0 + 2.0*4.0 = 3.0 + 8.0 = 11.0
    assert_eq!(a.dot(b), 11.0_f32);
}

// [num::Vector::dot.1]
#[test]
fn dot_is_commutative() {
    let a = Vec2 { x: 5_i32, y: 2_i32 };
    let b = Vec2 { x: 1_i32, y: 6_i32 };
    assert_eq!(a.dot(b), b.dot(a));
}

// [num::Vector::length_squared.1]
#[test]
fn length_squared_equals_dot_self() {
    let v = Vec2 { x: 3_i32, y: 4_i32 };
    assert_eq!(v.length_squared(), v.dot(v));
}

// [num::Vector::length_squared.1]
#[test]
fn length_squared_value() {
    let v = Vec2 { x: 3_i32, y: 4_i32 };
    // 3*3 + 4*4 = 9 + 16 = 25
    assert_eq!(v.length_squared(), 25);
}

// [num::Vector::length_squared.1]
#[test]
fn length_squared_zero_vector() {
    assert_eq!(Vec2::<i32>::ZERO.length_squared(), 0);
}

// [num::Vector::distance_squared.1]
#[test]
fn distance_squared_equals_diff_length_squared() {
    let a = Vec2 { x: 1_i32, y: 2_i32 };
    let b = Vec2 { x: 4_i32, y: 6_i32 };
    assert_eq!(a.distance_squared(b), (a - b).length_squared());
}

// [num::Vector::distance_squared.1]
#[test]
fn distance_squared_value() {
    let a = Vec2 { x: 1_i32, y: 2_i32 };
    let b = Vec2 { x: 4_i32, y: 6_i32 };
    // diff = (-3, -4), length_squared = 9 + 16 = 25
    assert_eq!(a.distance_squared(b), 25);
}

// [num::Vector::distance_squared.1]
#[test]
fn distance_squared_same_point_is_zero() {
    let a = Vec2 { x: 5_i32, y: 3_i32 };
    assert_eq!(a.distance_squared(a), 0);
}

// [num::Vector::min_element.1]
#[test]
fn min_element_first_smaller() {
    let v = Vec2 { x: 3_i32, y: 7_i32 };
    assert_eq!(v.min_element(), 3);
}

// [num::Vector::min_element.1]
#[test]
fn min_element_second_smaller() {
    let v = Vec2 { x: 9_i32, y: 2_i32 };
    assert_eq!(v.min_element(), 2);
}

// [num::Vector::min_element.1]
#[test]
fn min_element_equal_components() {
    let v = Vec2 { x: 5_i32, y: 5_i32 };
    assert_eq!(v.min_element(), 5);
}

// [num::Vector::max_element.1]
#[test]
fn max_element_first_larger() {
    let v = Vec2 { x: 9_i32, y: 2_i32 };
    assert_eq!(v.max_element(), 9);
}

// [num::Vector::max_element.1]
#[test]
fn max_element_second_larger() {
    let v = Vec2 { x: 3_i32, y: 7_i32 };
    assert_eq!(v.max_element(), 7);
}

// [num::Vector::max_element.1]
#[test]
fn max_element_equal_components() {
    let v = Vec2 { x: 5_i32, y: 5_i32 };
    assert_eq!(v.max_element(), 5);
}

// [num::Vector::element_sum.1]
#[test]
fn element_sum_adds_all_components() {
    let v = Vec2 { x: 3_i32, y: 7_i32 };
    assert_eq!(v.element_sum(), 10);
}

// [num::Vector::element_sum.1]
#[test]
fn element_sum_zero_vector() {
    assert_eq!(Vec2::<i32>::ZERO.element_sum(), 0);
}

// [num::Vector::element_sum.1]
#[test]
fn element_sum_f32() {
    let v = Vec2 {
        x: 1.5_f32,
        y: 2.5_f32,
    };
    assert_eq!(v.element_sum(), 4.0_f32);
}

// [num::Vector::element_product.1]
#[test]
fn element_product_multiplies_all_components() {
    let v = Vec2 { x: 3_i32, y: 4_i32 };
    assert_eq!(v.element_product(), 12);
}

// [num::Vector::element_product.1]
#[test]
fn element_product_with_zero() {
    let v = Vec2 { x: 5_i32, y: 0_i32 };
    assert_eq!(v.element_product(), 0);
}

// [num::Vector::element_product.1]
#[test]
fn element_product_one_vector() {
    let v = Vec2 { x: 1_i32, y: 1_i32 };
    assert_eq!(v.element_product(), 1);
}

// [num::Vector.6]
#[test]
fn eq_mask_matches_compare_eq() {
    let a = Vec2 { x: 3_i32, y: 5_i32 };
    let b = Vec2 { x: 3_i32, y: 6_i32 };
    // (3==3, 5==6) = (true, false)
    let expected = a.compare(b, |x, y| x == y);
    let got = a.eq_mask(b);
    assert_eq!(got, expected);
    assert_eq!(got.x, true);
    assert_eq!(got.y, false);
}

// [num::Vector.6]
#[test]
fn ne_mask_matches_compare_ne() {
    let a = Vec2 { x: 3_i32, y: 5_i32 };
    let b = Vec2 { x: 3_i32, y: 6_i32 };
    // (3!=3, 5!=6) = (false, true)
    let expected = a.compare(b, |x, y| x != y);
    let got = a.ne_mask(b);
    assert_eq!(got, expected);
    assert_eq!(got.x, false);
    assert_eq!(got.y, true);
}

// [num::Vector.6]
#[test]
fn lt_mask_matches_compare_lt() {
    let a = Vec2 { x: 2_i32, y: 5_i32 };
    let b = Vec2 { x: 3_i32, y: 4_i32 };
    // (2<3, 5<4) = (true, false)
    let expected = a.compare(b, |x, y| x < y);
    let got = a.lt_mask(b);
    assert_eq!(got, expected);
    assert_eq!(got.x, true);
    assert_eq!(got.y, false);
}

// [num::Vector.6]
#[test]
fn le_mask_matches_compare_le() {
    let a = Vec2 { x: 3_i32, y: 5_i32 };
    let b = Vec2 { x: 3_i32, y: 4_i32 };
    // (3<=3, 5<=4) = (true, false)
    let expected = a.compare(b, |x, y| x <= y);
    let got = a.le_mask(b);
    assert_eq!(got, expected);
    assert_eq!(got.x, true);
    assert_eq!(got.y, false);
}

// [num::Vector.6]
#[test]
fn gt_mask_matches_compare_gt() {
    let a = Vec2 { x: 5_i32, y: 2_i32 };
    let b = Vec2 { x: 3_i32, y: 4_i32 };
    // (5>3, 2>4) = (true, false)
    let expected = a.compare(b, |x, y| x > y);
    let got = a.gt_mask(b);
    assert_eq!(got, expected);
    assert_eq!(got.x, true);
    assert_eq!(got.y, false);
}

// [num::Vector.6]
#[test]
fn ge_mask_matches_compare_ge() {
    let a = Vec2 { x: 3_i32, y: 2_i32 };
    let b = Vec2 { x: 3_i32, y: 4_i32 };
    // (3>=3, 2>=4) = (true, false)
    let expected = a.compare(b, |x, y| x >= y);
    let got = a.ge_mask(b);
    assert_eq!(got, expected);
    assert_eq!(got.x, true);
    assert_eq!(got.y, false);
}
