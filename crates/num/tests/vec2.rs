use num::{Scalar, Vec2, Vec3, Vector};
use std::mem;

fn assert_vector<V: Vector>() {}
fn assert_vector_scalar<V: Vector<Scalar = T>, T: Scalar>() {}
fn assert_vector_mask<V: Vector<Mask = Vec2<bool>>>() {}

// [num::Vec2.1]
#[test]
fn vec2_implements_vector_for_scalar() {
    assert_vector::<Vec2<u8>>();
    assert_vector::<Vec2<u16>>();
    assert_vector::<Vec2<u32>>();
    assert_vector::<Vec2<u64>>();
    assert_vector::<Vec2<usize>>();
    assert_vector::<Vec2<i8>>();
    assert_vector::<Vec2<i16>>();
    assert_vector::<Vec2<i32>>();
    assert_vector::<Vec2<i64>>();
    assert_vector::<Vec2<isize>>();
    assert_vector::<Vec2<f32>>();
    assert_vector::<Vec2<f64>>();
}

// [num::Vec2.1]
#[test]
fn vec2_scalar_associated_type() {
    assert_vector_scalar::<Vec2<i32>, i32>();
    assert_vector_scalar::<Vec2<f64>, f64>();
    assert_vector_scalar::<Vec2<u8>, u8>();
}

// [num::Vec2.1]
#[test]
fn vec2_mask_associated_type() {
    assert_vector_mask::<Vec2<i32>>();
    assert_vector_mask::<Vec2<f32>>();
    assert_vector_mask::<Vec2<u64>>();
}

// [num::Vec2.2]
#[test]
fn vec2_layout_x_before_y() {
    assert_eq!(mem::offset_of!(Vec2<i32>, x), 0);
    assert_eq!(mem::offset_of!(Vec2<i32>, y), mem::size_of::<i32>());

    assert_eq!(mem::offset_of!(Vec2<u8>, x), 0);
    assert_eq!(mem::offset_of!(Vec2<u8>, y), mem::size_of::<u8>());

    assert_eq!(mem::offset_of!(Vec2<f64>, x), 0);
    assert_eq!(mem::offset_of!(Vec2<f64>, y), mem::size_of::<f64>());
}

// [num::Vec2::X.1]
#[test]
fn vec2_x_constant_i32() {
    let x: Vec2<i32> = Vec2::X;
    assert_eq!(x.x, 1);
    assert_eq!(x.y, 0);
}

// [num::Vec2::X.1]
#[test]
fn vec2_x_constant_f32() {
    let x: Vec2<f32> = Vec2::X;
    assert_eq!(x.x, 1.0_f32);
    assert_eq!(x.y, 0.0_f32);
}

// [num::Vec2::Y.1]
#[test]
fn vec2_y_constant_i32() {
    let y: Vec2<i32> = Vec2::Y;
    assert_eq!(y.x, 0);
    assert_eq!(y.y, 1);
}

// [num::Vec2::Y.1]
#[test]
fn vec2_y_constant_f32() {
    let y: Vec2<f32> = Vec2::Y;
    assert_eq!(y.x, 0.0_f32);
    assert_eq!(y.y, 1.0_f32);
}

// [num::Vector::DIM.1]
#[test]
fn vec2_dim_is_2() {
    assert_eq!(<Vec2<i32> as Vector>::DIM, 2);
    assert_eq!(<Vec2<f64> as Vector>::DIM, 2);
    assert_eq!(<Vec2<u8> as Vector>::DIM, 2);
}

// [num::Vector::ZERO.1]
#[test]
fn vec2_zero_i32() {
    let z: Vec2<i32> = Vec2::ZERO;
    assert_eq!(z.x, <i32 as Scalar>::ZERO);
    assert_eq!(z.y, <i32 as Scalar>::ZERO);
}

// [num::Vector::ZERO.1]
#[test]
fn vec2_zero_f32() {
    let z: Vec2<f32> = Vec2::ZERO;
    assert_eq!(z.x, <f32 as Scalar>::ZERO);
    assert_eq!(z.y, <f32 as Scalar>::ZERO);
}

// [num::Vector::ZERO.1]
#[test]
fn vec2_zero_u64() {
    let z: Vec2<u64> = Vec2::ZERO;
    assert_eq!(z.x, <u64 as Scalar>::ZERO);
    assert_eq!(z.y, <u64 as Scalar>::ZERO);
}

// [num::Vector::Mask.1]
#[test]
fn vec2_mask_is_vec2_bool() {
    // Compile-time check that Mask = Vec2<bool> for Vec2<T>
    assert_vector_mask::<Vec2<i32>>();
    assert_vector_mask::<Vec2<f64>>();
    assert_vector_mask::<Vec2<u8>>();

    // Verify Vec2<bool> has 2 bool components
    let mask: <Vec2<i32> as Vector>::Mask = Vec2 { x: true, y: false };
    assert_eq!(mask.x, true);
    assert_eq!(mask.y, false);
}

// [num::Vector::from_fn.1]
#[test]
fn vec2_from_fn_returns_correct_components() {
    let v: Vec2<i32> = Vec2::from_fn(|i| (i as i32) * 7);
    assert_eq!(v.x, 0); // component 0 = f(0) = 0
    assert_eq!(v.y, 7); // component 1 = f(1) = 7
}

// [num::Vector::from_fn.1]
#[test]
fn vec2_from_fn_index_mapping() {
    let v: Vec2<usize> = Vec2::from_fn(|i| i);
    assert_eq!(v.x, 0);
    assert_eq!(v.y, 1);
}

// [num::Vector::from_fn.2]
#[test]
fn vec2_from_fn_call_order() {
    let mut calls: Vec<usize> = Vec::new();
    let _v: Vec2<i32> = Vec2::from_fn(|i| {
        calls.push(i);
        i as i32
    });
    assert_eq!(calls.len(), 2, "f must be called once per component");
    assert_eq!(calls[0], 0, "first call must be for component 0");
    assert_eq!(calls[1], 1, "second call must be for component 1");
}

// [num::Vector::map.1]
#[test]
fn vec2_map_applies_to_each_component() {
    let v = Vec2 { x: 3_i32, y: 5_i32 };
    let result = v.map(|c| c * 2);
    assert_eq!(result.x, 6);
    assert_eq!(result.y, 10);
}

// [num::Vector::map.1]
#[test]
fn vec2_map_uses_component_index_independent() {
    let v = Vec2 {
        x: 10_i32,
        y: 20_i32,
    };
    let result = v.map(|c| c + 1);
    assert_eq!(result.x, 11);
    assert_eq!(result.y, 21);
}

// [num::Vector::zip.1]
#[test]
fn vec2_zip_combines_corresponding_components() {
    let a = Vec2 {
        x: 2_i32,
        y: 10_i32,
    };
    let b = Vec2 { x: 3_i32, y: 4_i32 };
    let result = a.zip(b, |x, y| x + y);
    assert_eq!(result.x, 5); // 2 + 3
    assert_eq!(result.y, 14); // 10 + 4
}

// [num::Vector::zip.1]
#[test]
fn vec2_zip_subtraction() {
    let a = Vec2 {
        x: 10_i32,
        y: 7_i32,
    };
    let b = Vec2 { x: 3_i32, y: 2_i32 };
    let result = a.zip(b, |x, y| x - y);
    assert_eq!(result.x, 7);
    assert_eq!(result.y, 5);
}

// [num::Vector::fold.1]
#[test]
fn vec2_fold_sum() {
    let v = Vec2 { x: 3_i32, y: 7_i32 };
    let result = v.fold(0_i32, |acc, c| acc + c);
    assert_eq!(result, 10);
}

// [num::Vector::fold.1]
#[test]
fn vec2_fold_order_x_then_y() {
    // fold processes components in increasing index order (x=0 first, y=1 second)
    let v = Vec2 { x: 2_i32, y: 5_i32 };
    let mut order: Vec<i32> = Vec::new();
    v.fold((), |(), c| {
        order.push(c);
    });
    assert_eq!(order, vec![2, 5]);
}

// [num::Vector::fold.1]
#[test]
fn vec2_fold_non_commutative() {
    // subtraction is non-commutative, so order matters
    // fold: init=100, f(100, x=3) = 97, f(97, y=10) = 87
    let v = Vec2 {
        x: 3_i32,
        y: 10_i32,
    };
    let result = v.fold(100_i32, |acc, c| acc - c);
    assert_eq!(result, 87);
}

// [num::Vector::compare.1]
#[test]
fn vec2_compare_less_than() {
    let a = Vec2 { x: 1_i32, y: 5_i32 };
    let b = Vec2 { x: 2_i32, y: 3_i32 };
    let mask = a.compare(b, |x, y| x < y);
    assert_eq!(mask.x, true); // 1 < 2 = true
    assert_eq!(mask.y, false); // 5 < 3 = false
}

// [num::Vector::compare.1]
#[test]
fn vec2_compare_equal() {
    let a = Vec2 { x: 4_i32, y: 7_i32 };
    let b = Vec2 { x: 4_i32, y: 8_i32 };
    let mask = a.compare(b, |x, y| x == y);
    assert_eq!(mask.x, true); // 4 == 4
    assert_eq!(mask.y, false); // 7 != 8
}

// [num::Vector::select.1]
#[test]
fn vec2_select_true_picks_a_false_picks_b() {
    let mask = Vec2 { x: true, y: false };
    let a = Vec2 {
        x: 10_i32,
        y: 20_i32,
    };
    let b = Vec2 {
        x: 30_i32,
        y: 40_i32,
    };
    let result = Vec2::select(mask, a, b);
    assert_eq!(result.x, 10); // mask.x = true  → a.x
    assert_eq!(result.y, 40); // mask.y = false → b.y
}

// [num::Vector::select.1]
#[test]
fn vec2_select_all_true() {
    let mask = Vec2 { x: true, y: true };
    let a = Vec2 { x: 1_i32, y: 2_i32 };
    let b = Vec2 { x: 9_i32, y: 9_i32 };
    let result = Vec2::select(mask, a, b);
    assert_eq!(result.x, 1);
    assert_eq!(result.y, 2);
}

// [num::Vector::select.1]
#[test]
fn vec2_select_all_false() {
    let mask = Vec2 { x: false, y: false };
    let a = Vec2 { x: 1_i32, y: 2_i32 };
    let b = Vec2 { x: 9_i32, y: 8_i32 };
    let result = Vec2::select(mask, a, b);
    assert_eq!(result.x, 9);
    assert_eq!(result.y, 8);
}

// [num::Vec2::extend.1]
#[test]
fn vec2_extend_i32() {
    let v = Vec2 { x: 3_i32, y: 7_i32 };
    let result: Vec3<i32> = v.extend(99);
    assert_eq!(result.x, 3);
    assert_eq!(result.y, 7);
    assert_eq!(result.z, 99);
}

// [num::Vec2::extend.1]
#[test]
fn vec2_extend_f64() {
    let v = Vec2 {
        x: 1.5_f64,
        y: -2.5_f64,
    };
    let result: Vec3<f64> = v.extend(3.14);
    assert_eq!(result.x, 1.5_f64);
    assert_eq!(result.y, -2.5_f64);
    assert_eq!(result.z, 3.14_f64);
}

// [num::Vec2::extend.1]
#[test]
fn vec2_extend_preserves_x_y_places_z() {
    let v = Vec2 {
        x: 10_u32,
        y: 20_u32,
    };
    let result: Vec3<u32> = v.extend(30);
    assert_eq!(result.x, v.x);
    assert_eq!(result.y, v.y);
    assert_eq!(result.z, 30);
}
