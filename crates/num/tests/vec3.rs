use num::{Scalar, Vec2, Vec3, Vec4, Vector};
use std::mem;

fn assert_vector<V: Vector>() {}
fn assert_vector_scalar<V: Vector<Scalar = T>, T: Scalar>() {}
fn assert_vector_mask<V: Vector<Mask = Vec3<bool>>>() {}

// [num::Vec3.1]
#[test]
fn vec3_implements_vector_for_scalar() {
    assert_vector::<Vec3<u8>>();
    assert_vector::<Vec3<u16>>();
    assert_vector::<Vec3<u32>>();
    assert_vector::<Vec3<u64>>();
    assert_vector::<Vec3<usize>>();
    assert_vector::<Vec3<i8>>();
    assert_vector::<Vec3<i16>>();
    assert_vector::<Vec3<i32>>();
    assert_vector::<Vec3<i64>>();
    assert_vector::<Vec3<isize>>();
    assert_vector::<Vec3<f32>>();
    assert_vector::<Vec3<f64>>();
}

// [num::Vec3.1]
#[test]
fn vec3_scalar_associated_type() {
    assert_vector_scalar::<Vec3<i32>, i32>();
    assert_vector_scalar::<Vec3<f64>, f64>();
    assert_vector_scalar::<Vec3<u8>, u8>();
}

// [num::Vec3.1]
#[test]
fn vec3_mask_associated_type() {
    assert_vector_mask::<Vec3<i32>>();
    assert_vector_mask::<Vec3<f32>>();
    assert_vector_mask::<Vec3<u64>>();
}

// [num::Vec3.2]
#[test]
fn vec3_layout_x_y_z_in_order() {
    assert_eq!(mem::offset_of!(Vec3<i32>, x), 0);
    assert_eq!(mem::offset_of!(Vec3<i32>, y), mem::size_of::<i32>());
    assert_eq!(mem::offset_of!(Vec3<i32>, z), 2 * mem::size_of::<i32>());

    assert_eq!(mem::offset_of!(Vec3<u8>, x), 0);
    assert_eq!(mem::offset_of!(Vec3<u8>, y), mem::size_of::<u8>());
    assert_eq!(mem::offset_of!(Vec3<u8>, z), 2 * mem::size_of::<u8>());

    assert_eq!(mem::offset_of!(Vec3<f64>, x), 0);
    assert_eq!(mem::offset_of!(Vec3<f64>, y), mem::size_of::<f64>());
    assert_eq!(mem::offset_of!(Vec3<f64>, z), 2 * mem::size_of::<f64>());
}

// [num::Vec3::X.1]
#[test]
fn vec3_x_constant_i32() {
    let x: Vec3<i32> = Vec3::X;
    assert_eq!(x.x, 1);
    assert_eq!(x.y, 0);
    assert_eq!(x.z, 0);
}

// [num::Vec3::X.1]
#[test]
fn vec3_x_constant_f32() {
    let x: Vec3<f32> = Vec3::X;
    assert_eq!(x.x, 1.0_f32);
    assert_eq!(x.y, 0.0_f32);
    assert_eq!(x.z, 0.0_f32);
}

// [num::Vec3::Y.1]
#[test]
fn vec3_y_constant_i32() {
    let y: Vec3<i32> = Vec3::Y;
    assert_eq!(y.x, 0);
    assert_eq!(y.y, 1);
    assert_eq!(y.z, 0);
}

// [num::Vec3::Y.1]
#[test]
fn vec3_y_constant_f32() {
    let y: Vec3<f32> = Vec3::Y;
    assert_eq!(y.x, 0.0_f32);
    assert_eq!(y.y, 1.0_f32);
    assert_eq!(y.z, 0.0_f32);
}

// [num::Vec3::Z.1]
#[test]
fn vec3_z_constant_i32() {
    let z: Vec3<i32> = Vec3::Z;
    assert_eq!(z.x, 0);
    assert_eq!(z.y, 0);
    assert_eq!(z.z, 1);
}

// [num::Vec3::Z.1]
#[test]
fn vec3_z_constant_f32() {
    let z: Vec3<f32> = Vec3::Z;
    assert_eq!(z.x, 0.0_f32);
    assert_eq!(z.y, 0.0_f32);
    assert_eq!(z.z, 1.0_f32);
}

// [num::Vec3::extend.1]
#[test]
fn vec3_extend_i32() {
    let v = Vec3 {
        x: 3_i32,
        y: 7_i32,
        z: 11_i32,
    };
    let result: Vec4<i32> = v.extend(99);
    assert_eq!(result.x, 3);
    assert_eq!(result.y, 7);
    assert_eq!(result.z, 11);
    assert_eq!(result.w, 99);
}

// [num::Vec3::extend.1]
#[test]
fn vec3_extend_f64() {
    let v = Vec3 {
        x: 1.0_f64,
        y: 2.0_f64,
        z: 3.0_f64,
    };
    let result: Vec4<f64> = v.extend(4.0);
    assert_eq!(result.x, 1.0_f64);
    assert_eq!(result.y, 2.0_f64);
    assert_eq!(result.z, 3.0_f64);
    assert_eq!(result.w, 4.0_f64);
}

// [num::Vec3::truncate.1]
#[test]
fn vec3_truncate_i32() {
    let v = Vec3 {
        x: 5_i32,
        y: 9_i32,
        z: 13_i32,
    };
    let result: Vec2<i32> = v.truncate();
    assert_eq!(result.x, 5);
    assert_eq!(result.y, 9);
}

// [num::Vec3::truncate.1]
#[test]
fn vec3_truncate_drops_z() {
    let v = Vec3 {
        x: 1_u32,
        y: 2_u32,
        z: 42_u32,
    };
    let result: Vec2<u32> = v.truncate();
    assert_eq!(result.x, v.x);
    assert_eq!(result.y, v.y);
}

// [num::Vec3::cross.1]
#[test]
fn vec3_cross_basis_vectors() {
    // X cross Y = Z
    let x: Vec3<i32> = Vec3::X;
    let y: Vec3<i32> = Vec3::Y;
    let result = x.cross(y);
    assert_eq!(result.x, 0);
    assert_eq!(result.y, 0);
    assert_eq!(result.z, 1);
}

// [num::Vec3::cross.1]
#[test]
fn vec3_cross_general_i32() {
    // (1, 2, 3) cross (4, 5, 6)
    // x = 2*6 - 3*5 = 12 - 15 = -3
    // y = 3*4 - 1*6 = 12 - 6  =  6
    // z = 1*5 - 2*4 = 5  - 8  = -3
    let a = Vec3 {
        x: 1_i32,
        y: 2_i32,
        z: 3_i32,
    };
    let b = Vec3 {
        x: 4_i32,
        y: 5_i32,
        z: 6_i32,
    };
    let result = a.cross(b);
    assert_eq!(result.x, -3);
    assert_eq!(result.y, 6);
    assert_eq!(result.z, -3);
}

// [num::Vec3::cross.1]
#[test]
fn vec3_cross_anticommutative() {
    // a cross b = -(b cross a)
    let a = Vec3 {
        x: 2_i32,
        y: -1_i32,
        z: 3_i32,
    };
    let b = Vec3 {
        x: 1_i32,
        y: 4_i32,
        z: -2_i32,
    };
    let ab = a.cross(b);
    let ba = b.cross(a);
    assert_eq!(ab.x, -ba.x);
    assert_eq!(ab.y, -ba.y);
    assert_eq!(ab.z, -ba.z);
}

// [num::Vector::DIM.1]
#[test]
fn vec3_dim_is_3() {
    assert_eq!(<Vec3<i32> as Vector>::DIM, 3);
    assert_eq!(<Vec3<f64> as Vector>::DIM, 3);
    assert_eq!(<Vec3<u8> as Vector>::DIM, 3);
}

// [num::Vector::ZERO.1]
#[test]
fn vec3_zero_i32() {
    let z: Vec3<i32> = Vec3::ZERO;
    assert_eq!(z.x, <i32 as Scalar>::ZERO);
    assert_eq!(z.y, <i32 as Scalar>::ZERO);
    assert_eq!(z.z, <i32 as Scalar>::ZERO);
}

// [num::Vector::ZERO.1]
#[test]
fn vec3_zero_f32() {
    let z: Vec3<f32> = Vec3::ZERO;
    assert_eq!(z.x, <f32 as Scalar>::ZERO);
    assert_eq!(z.y, <f32 as Scalar>::ZERO);
    assert_eq!(z.z, <f32 as Scalar>::ZERO);
}

// [num::Vector::ZERO.1]
#[test]
fn vec3_zero_u64() {
    let z: Vec3<u64> = Vec3::ZERO;
    assert_eq!(z.x, <u64 as Scalar>::ZERO);
    assert_eq!(z.y, <u64 as Scalar>::ZERO);
    assert_eq!(z.z, <u64 as Scalar>::ZERO);
}

// [num::Vector::Mask.1]
#[test]
fn vec3_mask_is_vec3_bool() {
    assert_vector_mask::<Vec3<i32>>();
    assert_vector_mask::<Vec3<f64>>();
    assert_vector_mask::<Vec3<u8>>();

    let mask: <Vec3<i32> as Vector>::Mask = Vec3 {
        x: true,
        y: false,
        z: true,
    };
    assert_eq!(mask.x, true);
    assert_eq!(mask.y, false);
    assert_eq!(mask.z, true);
}

// [num::Vector::from_fn.1]
#[test]
fn vec3_from_fn_returns_correct_components() {
    let v: Vec3<i32> = Vec3::from_fn(|i| (i as i32) * 5);
    assert_eq!(v.x, 0); // component 0 = f(0) = 0
    assert_eq!(v.y, 5); // component 1 = f(1) = 5
    assert_eq!(v.z, 10); // component 2 = f(2) = 10
}

// [num::Vector::from_fn.1]
#[test]
fn vec3_from_fn_index_mapping() {
    let v: Vec3<usize> = Vec3::from_fn(|i| i);
    assert_eq!(v.x, 0);
    assert_eq!(v.y, 1);
    assert_eq!(v.z, 2);
}

// [num::Vector::from_fn.2]
#[test]
fn vec3_from_fn_call_order() {
    let mut calls: Vec<usize> = Vec::new();
    let _v: Vec3<i32> = Vec3::from_fn(|i| {
        calls.push(i);
        i as i32
    });
    assert_eq!(calls.len(), 3, "f must be called once per component");
    assert_eq!(calls[0], 0, "first call must be for component 0");
    assert_eq!(calls[1], 1, "second call must be for component 1");
    assert_eq!(calls[2], 2, "third call must be for component 2");
}

// [num::Vector::map.1]
#[test]
fn vec3_map_applies_to_each_component() {
    let v = Vec3 {
        x: 3_i32,
        y: 5_i32,
        z: 7_i32,
    };
    let result = v.map(|c| c * 2);
    assert_eq!(result.x, 6);
    assert_eq!(result.y, 10);
    assert_eq!(result.z, 14);
}

// [num::Vector::map.1]
#[test]
fn vec3_map_uses_per_component_value() {
    let v = Vec3 {
        x: 10_i32,
        y: 20_i32,
        z: 30_i32,
    };
    let result = v.map(|c| c + 1);
    assert_eq!(result.x, 11);
    assert_eq!(result.y, 21);
    assert_eq!(result.z, 31);
}

// [num::Vector::zip.1]
#[test]
fn vec3_zip_combines_corresponding_components() {
    let a = Vec3 {
        x: 2_i32,
        y: 10_i32,
        z: 6_i32,
    };
    let b = Vec3 {
        x: 3_i32,
        y: 4_i32,
        z: 1_i32,
    };
    let result = a.zip(b, |x, y| x + y);
    assert_eq!(result.x, 5); // 2 + 3
    assert_eq!(result.y, 14); // 10 + 4
    assert_eq!(result.z, 7); // 6 + 1
}

// [num::Vector::zip.1]
#[test]
fn vec3_zip_subtraction() {
    let a = Vec3 {
        x: 10_i32,
        y: 7_i32,
        z: 3_i32,
    };
    let b = Vec3 {
        x: 3_i32,
        y: 2_i32,
        z: 1_i32,
    };
    let result = a.zip(b, |x, y| x - y);
    assert_eq!(result.x, 7);
    assert_eq!(result.y, 5);
    assert_eq!(result.z, 2);
}

// [num::Vector::fold.1]
#[test]
fn vec3_fold_sum() {
    let v = Vec3 {
        x: 3_i32,
        y: 7_i32,
        z: 10_i32,
    };
    let result = v.fold(0_i32, |acc, c| acc + c);
    assert_eq!(result, 20);
}

// [num::Vector::fold.1]
#[test]
fn vec3_fold_order_x_then_y_then_z() {
    let v = Vec3 {
        x: 2_i32,
        y: 5_i32,
        z: 9_i32,
    };
    let mut order: Vec<i32> = Vec::new();
    v.fold((), |(), c| {
        order.push(c);
    });
    assert_eq!(order, vec![2, 5, 9]);
}

// [num::Vector::fold.1]
#[test]
fn vec3_fold_non_commutative() {
    // subtraction is non-commutative, so order matters
    // fold: init=100, f(100, x=3) = 97, f(97, y=10) = 87, f(87, z=7) = 80
    let v = Vec3 {
        x: 3_i32,
        y: 10_i32,
        z: 7_i32,
    };
    let result = v.fold(100_i32, |acc, c| acc - c);
    assert_eq!(result, 80);
}

// [num::Vector::compare.1]
#[test]
fn vec3_compare_less_than() {
    let a = Vec3 {
        x: 1_i32,
        y: 5_i32,
        z: 3_i32,
    };
    let b = Vec3 {
        x: 2_i32,
        y: 3_i32,
        z: 3_i32,
    };
    let mask = a.compare(b, |x, y| x < y);
    assert_eq!(mask.x, true); // 1 < 2 = true
    assert_eq!(mask.y, false); // 5 < 3 = false
    assert_eq!(mask.z, false); // 3 < 3 = false
}

// [num::Vector::compare.1]
#[test]
fn vec3_compare_equal() {
    let a = Vec3 {
        x: 4_i32,
        y: 7_i32,
        z: 9_i32,
    };
    let b = Vec3 {
        x: 4_i32,
        y: 8_i32,
        z: 9_i32,
    };
    let mask = a.compare(b, |x, y| x == y);
    assert_eq!(mask.x, true); // 4 == 4
    assert_eq!(mask.y, false); // 7 != 8
    assert_eq!(mask.z, true); // 9 == 9
}

// [num::Vector::select.1]
#[test]
fn vec3_select_mixed_mask() {
    let mask = Vec3 {
        x: true,
        y: false,
        z: true,
    };
    let a = Vec3 {
        x: 10_i32,
        y: 20_i32,
        z: 30_i32,
    };
    let b = Vec3 {
        x: 40_i32,
        y: 50_i32,
        z: 60_i32,
    };
    let result = Vec3::select(mask, a, b);
    assert_eq!(result.x, 10); // mask.x = true  → a.x
    assert_eq!(result.y, 50); // mask.y = false → b.y
    assert_eq!(result.z, 30); // mask.z = true  → a.z
}

// [num::Vector::select.1]
#[test]
fn vec3_select_all_true() {
    let mask = Vec3 {
        x: true,
        y: true,
        z: true,
    };
    let a = Vec3 {
        x: 1_i32,
        y: 2_i32,
        z: 3_i32,
    };
    let b = Vec3 {
        x: 9_i32,
        y: 9_i32,
        z: 9_i32,
    };
    let result = Vec3::select(mask, a, b);
    assert_eq!(result.x, 1);
    assert_eq!(result.y, 2);
    assert_eq!(result.z, 3);
}

// [num::Vector::select.1]
#[test]
fn vec3_select_all_false() {
    let mask = Vec3 {
        x: false,
        y: false,
        z: false,
    };
    let a = Vec3 {
        x: 1_i32,
        y: 2_i32,
        z: 3_i32,
    };
    let b = Vec3 {
        x: 7_i32,
        y: 8_i32,
        z: 9_i32,
    };
    let result = Vec3::select(mask, a, b);
    assert_eq!(result.x, 7);
    assert_eq!(result.y, 8);
    assert_eq!(result.z, 9);
}
