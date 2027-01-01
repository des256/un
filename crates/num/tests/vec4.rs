use num::{Scalar, Vec3, Vec4, Vector};
use std::mem;

fn assert_vector<V: Vector>() {}
fn assert_vector_scalar<V: Vector<Scalar = T>, T: Scalar>() {}
fn assert_vector_mask<V: Vector<Mask = Vec4<bool>>>() {}

// [num::Vec4.1]
#[test]
fn vec4_implements_vector_for_scalar() {
    assert_vector::<Vec4<u8>>();
    assert_vector::<Vec4<u16>>();
    assert_vector::<Vec4<u32>>();
    assert_vector::<Vec4<u64>>();
    assert_vector::<Vec4<usize>>();
    assert_vector::<Vec4<i8>>();
    assert_vector::<Vec4<i16>>();
    assert_vector::<Vec4<i32>>();
    assert_vector::<Vec4<i64>>();
    assert_vector::<Vec4<isize>>();
    assert_vector::<Vec4<f32>>();
    assert_vector::<Vec4<f64>>();
}

// [num::Vec4.1]
#[test]
fn vec4_scalar_associated_type() {
    assert_vector_scalar::<Vec4<i32>, i32>();
    assert_vector_scalar::<Vec4<f64>, f64>();
    assert_vector_scalar::<Vec4<u8>, u8>();
}

// [num::Vec4.1]
#[test]
fn vec4_mask_associated_type() {
    assert_vector_mask::<Vec4<i32>>();
    assert_vector_mask::<Vec4<f32>>();
    assert_vector_mask::<Vec4<u64>>();
}

// [num::Vec4.2]
#[test]
fn vec4_layout_x_y_z_w_in_order() {
    assert_eq!(mem::offset_of!(Vec4<i32>, x), 0);
    assert_eq!(mem::offset_of!(Vec4<i32>, y), mem::size_of::<i32>());
    assert_eq!(mem::offset_of!(Vec4<i32>, z), 2 * mem::size_of::<i32>());
    assert_eq!(mem::offset_of!(Vec4<i32>, w), 3 * mem::size_of::<i32>());

    assert_eq!(mem::offset_of!(Vec4<u8>, x), 0);
    assert_eq!(mem::offset_of!(Vec4<u8>, y), mem::size_of::<u8>());
    assert_eq!(mem::offset_of!(Vec4<u8>, z), 2 * mem::size_of::<u8>());
    assert_eq!(mem::offset_of!(Vec4<u8>, w), 3 * mem::size_of::<u8>());

    assert_eq!(mem::offset_of!(Vec4<f64>, x), 0);
    assert_eq!(mem::offset_of!(Vec4<f64>, y), mem::size_of::<f64>());
    assert_eq!(mem::offset_of!(Vec4<f64>, z), 2 * mem::size_of::<f64>());
    assert_eq!(mem::offset_of!(Vec4<f64>, w), 3 * mem::size_of::<f64>());
}

// [num::Vec4::X.1]
#[test]
fn vec4_x_constant_i32() {
    let x: Vec4<i32> = Vec4::X;
    assert_eq!(x.x, 1);
    assert_eq!(x.y, 0);
    assert_eq!(x.z, 0);
    assert_eq!(x.w, 0);
}

// [num::Vec4::X.1]
#[test]
fn vec4_x_constant_f32() {
    let x: Vec4<f32> = Vec4::X;
    assert_eq!(x.x, 1.0_f32);
    assert_eq!(x.y, 0.0_f32);
    assert_eq!(x.z, 0.0_f32);
    assert_eq!(x.w, 0.0_f32);
}

// [num::Vec4::Y.1]
#[test]
fn vec4_y_constant_i32() {
    let y: Vec4<i32> = Vec4::Y;
    assert_eq!(y.x, 0);
    assert_eq!(y.y, 1);
    assert_eq!(y.z, 0);
    assert_eq!(y.w, 0);
}

// [num::Vec4::Y.1]
#[test]
fn vec4_y_constant_f64() {
    let y: Vec4<f64> = Vec4::Y;
    assert_eq!(y.x, 0.0_f64);
    assert_eq!(y.y, 1.0_f64);
    assert_eq!(y.z, 0.0_f64);
    assert_eq!(y.w, 0.0_f64);
}

// [num::Vec4::Z.1]
#[test]
fn vec4_z_constant_i32() {
    let z: Vec4<i32> = Vec4::Z;
    assert_eq!(z.x, 0);
    assert_eq!(z.y, 0);
    assert_eq!(z.z, 1);
    assert_eq!(z.w, 0);
}

// [num::Vec4::Z.1]
#[test]
fn vec4_z_constant_f32() {
    let z: Vec4<f32> = Vec4::Z;
    assert_eq!(z.x, 0.0_f32);
    assert_eq!(z.y, 0.0_f32);
    assert_eq!(z.z, 1.0_f32);
    assert_eq!(z.w, 0.0_f32);
}

// [num::Vec4::W.1]
#[test]
fn vec4_w_constant_i32() {
    let w: Vec4<i32> = Vec4::W;
    assert_eq!(w.x, 0);
    assert_eq!(w.y, 0);
    assert_eq!(w.z, 0);
    assert_eq!(w.w, 1);
}

// [num::Vec4::W.1]
#[test]
fn vec4_w_constant_f64() {
    let w: Vec4<f64> = Vec4::W;
    assert_eq!(w.x, 0.0_f64);
    assert_eq!(w.y, 0.0_f64);
    assert_eq!(w.z, 0.0_f64);
    assert_eq!(w.w, 1.0_f64);
}

// [num::Vec4::truncate.1]
#[test]
fn vec4_truncate_i32() {
    let v = Vec4 {
        x: 3_i32,
        y: 7_i32,
        z: 11_i32,
        w: 99_i32,
    };
    let result: Vec3<i32> = v.truncate();
    assert_eq!(result.x, 3);
    assert_eq!(result.y, 7);
    assert_eq!(result.z, 11);
}

// [num::Vec4::truncate.1]
#[test]
fn vec4_truncate_drops_w() {
    let v = Vec4 {
        x: 1_u32,
        y: 2_u32,
        z: 3_u32,
        w: 42_u32,
    };
    let result: Vec3<u32> = v.truncate();
    assert_eq!(result.x, v.x);
    assert_eq!(result.y, v.y);
    assert_eq!(result.z, v.z);
}

// [num::Vec4::truncate.1]
#[test]
fn vec4_truncate_f64() {
    let v = Vec4 {
        x: 1.5_f64,
        y: 2.5_f64,
        z: 3.5_f64,
        w: 999.0_f64,
    };
    let result: Vec3<f64> = v.truncate();
    assert_eq!(result.x, 1.5_f64);
    assert_eq!(result.y, 2.5_f64);
    assert_eq!(result.z, 3.5_f64);
}

// [num::Vector::DIM.1]
#[test]
fn vec4_dim_is_4() {
    assert_eq!(<Vec4<i32> as Vector>::DIM, 4);
    assert_eq!(<Vec4<f64> as Vector>::DIM, 4);
    assert_eq!(<Vec4<u8> as Vector>::DIM, 4);
}

// [num::Vector::ZERO.1]
#[test]
fn vec4_zero_i32() {
    let z: Vec4<i32> = Vec4::ZERO;
    assert_eq!(z.x, <i32 as Scalar>::ZERO);
    assert_eq!(z.y, <i32 as Scalar>::ZERO);
    assert_eq!(z.z, <i32 as Scalar>::ZERO);
    assert_eq!(z.w, <i32 as Scalar>::ZERO);
}

// [num::Vector::ZERO.1]
#[test]
fn vec4_zero_f32() {
    let z: Vec4<f32> = Vec4::ZERO;
    assert_eq!(z.x, <f32 as Scalar>::ZERO);
    assert_eq!(z.y, <f32 as Scalar>::ZERO);
    assert_eq!(z.z, <f32 as Scalar>::ZERO);
    assert_eq!(z.w, <f32 as Scalar>::ZERO);
}

// [num::Vector::ZERO.1]
#[test]
fn vec4_zero_u64() {
    let z: Vec4<u64> = Vec4::ZERO;
    assert_eq!(z.x, <u64 as Scalar>::ZERO);
    assert_eq!(z.y, <u64 as Scalar>::ZERO);
    assert_eq!(z.z, <u64 as Scalar>::ZERO);
    assert_eq!(z.w, <u64 as Scalar>::ZERO);
}

// [num::Vector::Mask.1]
#[test]
fn vec4_mask_is_vec4_bool() {
    assert_vector_mask::<Vec4<i32>>();
    assert_vector_mask::<Vec4<f64>>();
    assert_vector_mask::<Vec4<u8>>();

    let mask: <Vec4<i32> as Vector>::Mask = Vec4 {
        x: true,
        y: false,
        z: true,
        w: false,
    };
    assert_eq!(mask.x, true);
    assert_eq!(mask.y, false);
    assert_eq!(mask.z, true);
    assert_eq!(mask.w, false);
}

// [num::Vector::from_fn.1]
#[test]
fn vec4_from_fn_returns_correct_components() {
    let v: Vec4<i32> = Vec4::from_fn(|i| (i as i32) * 5);
    assert_eq!(v.x, 0); // component 0 = f(0) = 0
    assert_eq!(v.y, 5); // component 1 = f(1) = 5
    assert_eq!(v.z, 10); // component 2 = f(2) = 10
    assert_eq!(v.w, 15); // component 3 = f(3) = 15
}

// [num::Vector::from_fn.1]
#[test]
fn vec4_from_fn_index_mapping() {
    let v: Vec4<usize> = Vec4::from_fn(|i| i);
    assert_eq!(v.x, 0);
    assert_eq!(v.y, 1);
    assert_eq!(v.z, 2);
    assert_eq!(v.w, 3);
}

// [num::Vector::from_fn.2]
#[test]
fn vec4_from_fn_call_order() {
    let mut calls: Vec<usize> = Vec::new();
    let _v: Vec4<i32> = Vec4::from_fn(|i| {
        calls.push(i);
        i as i32
    });
    assert_eq!(calls.len(), 4, "f must be called once per component");
    assert_eq!(calls[0], 0, "first call must be for component 0");
    assert_eq!(calls[1], 1, "second call must be for component 1");
    assert_eq!(calls[2], 2, "third call must be for component 2");
    assert_eq!(calls[3], 3, "fourth call must be for component 3");
}

// [num::Vector::map.1]
#[test]
fn vec4_map_applies_to_each_component() {
    let v = Vec4 {
        x: 3_i32,
        y: 5_i32,
        z: 7_i32,
        w: 9_i32,
    };
    let result = v.map(|c| c * 2);
    assert_eq!(result.x, 6);
    assert_eq!(result.y, 10);
    assert_eq!(result.z, 14);
    assert_eq!(result.w, 18);
}

// [num::Vector::map.1]
#[test]
fn vec4_map_uses_per_component_value() {
    let v = Vec4 {
        x: 10_i32,
        y: 20_i32,
        z: 30_i32,
        w: 40_i32,
    };
    let result = v.map(|c| c + 1);
    assert_eq!(result.x, 11);
    assert_eq!(result.y, 21);
    assert_eq!(result.z, 31);
    assert_eq!(result.w, 41);
}

// [num::Vector::zip.1]
#[test]
fn vec4_zip_combines_corresponding_components() {
    let a = Vec4 {
        x: 2_i32,
        y: 10_i32,
        z: 6_i32,
        w: 1_i32,
    };
    let b = Vec4 {
        x: 3_i32,
        y: 4_i32,
        z: 1_i32,
        w: 9_i32,
    };
    let result = a.zip(b, |x, y| x + y);
    assert_eq!(result.x, 5); // 2 + 3
    assert_eq!(result.y, 14); // 10 + 4
    assert_eq!(result.z, 7); // 6 + 1
    assert_eq!(result.w, 10); // 1 + 9
}

// [num::Vector::zip.1]
#[test]
fn vec4_zip_subtraction() {
    let a = Vec4 {
        x: 10_i32,
        y: 7_i32,
        z: 3_i32,
        w: 20_i32,
    };
    let b = Vec4 {
        x: 3_i32,
        y: 2_i32,
        z: 1_i32,
        w: 5_i32,
    };
    let result = a.zip(b, |x, y| x - y);
    assert_eq!(result.x, 7);
    assert_eq!(result.y, 5);
    assert_eq!(result.z, 2);
    assert_eq!(result.w, 15);
}

// [num::Vector::fold.1]
#[test]
fn vec4_fold_sum() {
    let v = Vec4 {
        x: 3_i32,
        y: 7_i32,
        z: 10_i32,
        w: 5_i32,
    };
    let result = v.fold(0_i32, |acc, c| acc + c);
    assert_eq!(result, 25);
}

// [num::Vector::fold.1]
#[test]
fn vec4_fold_order_x_then_y_then_z_then_w() {
    let v = Vec4 {
        x: 2_i32,
        y: 5_i32,
        z: 9_i32,
        w: 14_i32,
    };
    let mut order: Vec<i32> = Vec::new();
    v.fold((), |(), c| {
        order.push(c);
    });
    assert_eq!(order, vec![2, 5, 9, 14]);
}

// [num::Vector::fold.1]
#[test]
fn vec4_fold_non_commutative() {
    // subtraction is non-commutative, so order matters
    // fold: init=100, f(100,x=3)=97, f(97,y=10)=87, f(87,z=7)=80, f(80,w=4)=76
    let v = Vec4 {
        x: 3_i32,
        y: 10_i32,
        z: 7_i32,
        w: 4_i32,
    };
    let result = v.fold(100_i32, |acc, c| acc - c);
    assert_eq!(result, 76);
}

// [num::Vector::compare.1]
#[test]
fn vec4_compare_less_than() {
    let a = Vec4 {
        x: 1_i32,
        y: 5_i32,
        z: 3_i32,
        w: 8_i32,
    };
    let b = Vec4 {
        x: 2_i32,
        y: 3_i32,
        z: 3_i32,
        w: 8_i32,
    };
    let mask = a.compare(b, |x, y| x < y);
    assert_eq!(mask.x, true); // 1 < 2 = true
    assert_eq!(mask.y, false); // 5 < 3 = false
    assert_eq!(mask.z, false); // 3 < 3 = false
    assert_eq!(mask.w, false); // 8 < 8 = false
}

// [num::Vector::compare.1]
#[test]
fn vec4_compare_equal() {
    let a = Vec4 {
        x: 4_i32,
        y: 7_i32,
        z: 9_i32,
        w: 2_i32,
    };
    let b = Vec4 {
        x: 4_i32,
        y: 8_i32,
        z: 9_i32,
        w: 3_i32,
    };
    let mask = a.compare(b, |x, y| x == y);
    assert_eq!(mask.x, true); // 4 == 4
    assert_eq!(mask.y, false); // 7 != 8
    assert_eq!(mask.z, true); // 9 == 9
    assert_eq!(mask.w, false); // 2 != 3
}

// [num::Vector::select.1]
#[test]
fn vec4_select_mixed_mask() {
    let mask = Vec4 {
        x: true,
        y: false,
        z: true,
        w: false,
    };
    let a = Vec4 {
        x: 10_i32,
        y: 20_i32,
        z: 30_i32,
        w: 40_i32,
    };
    let b = Vec4 {
        x: 50_i32,
        y: 60_i32,
        z: 70_i32,
        w: 80_i32,
    };
    let result = Vec4::select(mask, a, b);
    assert_eq!(result.x, 10); // mask.x = true  → a.x
    assert_eq!(result.y, 60); // mask.y = false → b.y
    assert_eq!(result.z, 30); // mask.z = true  → a.z
    assert_eq!(result.w, 80); // mask.w = false → b.w
}

// [num::Vector::select.1]
#[test]
fn vec4_select_all_true() {
    let mask = Vec4 {
        x: true,
        y: true,
        z: true,
        w: true,
    };
    let a = Vec4 {
        x: 1_i32,
        y: 2_i32,
        z: 3_i32,
        w: 4_i32,
    };
    let b = Vec4 {
        x: 9_i32,
        y: 9_i32,
        z: 9_i32,
        w: 9_i32,
    };
    let result = Vec4::select(mask, a, b);
    assert_eq!(result.x, 1);
    assert_eq!(result.y, 2);
    assert_eq!(result.z, 3);
    assert_eq!(result.w, 4);
}

// [num::Vector::select.1]
#[test]
fn vec4_select_all_false() {
    let mask = Vec4 {
        x: false,
        y: false,
        z: false,
        w: false,
    };
    let a = Vec4 {
        x: 1_i32,
        y: 2_i32,
        z: 3_i32,
        w: 4_i32,
    };
    let b = Vec4 {
        x: 7_i32,
        y: 8_i32,
        z: 9_i32,
        w: 10_i32,
    };
    let result = Vec4::select(mask, a, b);
    assert_eq!(result.x, 7);
    assert_eq!(result.y, 8);
    assert_eq!(result.z, 9);
    assert_eq!(result.w, 10);
}
