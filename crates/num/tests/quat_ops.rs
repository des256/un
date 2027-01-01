use num::{Quat, Vec3};

fn q(x: f64, y: f64, z: f64, w: f64) -> Quat<f64> {
    Quat { x, y, z, w }
}

fn v3(x: f64, y: f64, z: f64) -> Vec3<f64> {
    Vec3 { x, y, z }
}

// [num::Quat.2]
#[test]
fn add_is_field_wise() {
    let a = q(1.0, 2.0, 3.0, 4.0);
    let b = q(5.0, 6.0, 7.0, 8.0);
    let c = a + b;
    assert_eq!(c.x, a.x + b.x);
    assert_eq!(c.y, a.y + b.y);
    assert_eq!(c.z, a.z + b.z);
    assert_eq!(c.w, a.w + b.w);

    let a = Quat {
        x: -1.0f32,
        y: 0.5f32,
        z: -2.0f32,
        w: 3.0f32,
    };
    let b = Quat {
        x: 1.0f32,
        y: -0.5f32,
        z: 4.0f32,
        w: -1.0f32,
    };
    let c = a + b;
    assert_eq!(c.x, a.x + b.x);
    assert_eq!(c.y, a.y + b.y);
    assert_eq!(c.z, a.z + b.z);
    assert_eq!(c.w, a.w + b.w);
}

// [num::Quat.2]
#[test]
fn sub_is_field_wise() {
    let a = q(5.0, 6.0, 7.0, 8.0);
    let b = q(1.0, 2.0, 3.0, 4.0);
    let c = a - b;
    assert_eq!(c.x, a.x - b.x);
    assert_eq!(c.y, a.y - b.y);
    assert_eq!(c.z, a.z - b.z);
    assert_eq!(c.w, a.w - b.w);

    let a = Quat {
        x: 0.0f32,
        y: -3.0f32,
        z: 5.0f32,
        w: -2.0f32,
    };
    let b = Quat {
        x: 1.0f32,
        y: 1.0f32,
        z: -1.0f32,
        w: 2.0f32,
    };
    let c = a - b;
    assert_eq!(c.x, a.x - b.x);
    assert_eq!(c.y, a.y - b.y);
    assert_eq!(c.z, a.z - b.z);
    assert_eq!(c.w, a.w - b.w);
}

// [num::Quat.3]
#[test]
fn mul_quat_quat_is_hamilton_product() {
    let a = q(1.0, 2.0, 3.0, 4.0);
    let b = q(5.0, 6.0, 7.0, 8.0);
    let c = a * b;
    assert_eq!(c.x, a.w * b.x + a.x * b.w + a.y * b.z - a.z * b.y);
    assert_eq!(c.y, a.w * b.y - a.x * b.z + a.y * b.w + a.z * b.x);
    assert_eq!(c.z, a.w * b.z + a.x * b.y - a.y * b.x + a.z * b.w);
    assert_eq!(c.w, a.w * b.w - a.x * b.x - a.y * b.y - a.z * b.z);
}

// [num::Quat.3]
#[test]
fn mul_quat_quat_concrete_values() {
    // (1,2,3,4) * (5,6,7,8):
    //   x = 4*5 + 1*8 + 2*7 - 3*6 = 20 + 8 + 14 - 18 = 24
    //   y = 4*6 - 1*7 + 2*8 + 3*5 = 24 - 7 + 16 + 15 = 48
    //   z = 4*7 + 1*6 - 2*5 + 3*8 = 28 + 6 - 10 + 24 = 48
    //   w = 4*8 - 1*5 - 2*6 - 3*7 = 32 - 5 - 12 - 21 = -6
    let c = q(1.0, 2.0, 3.0, 4.0) * q(5.0, 6.0, 7.0, 8.0);
    assert_eq!(c.x, 24.0f64);
    assert_eq!(c.y, 48.0f64);
    assert_eq!(c.z, 48.0f64);
    assert_eq!(c.w, -6.0f64);
}

// [num::Quat.3]
#[test]
fn mul_quat_identity_right_is_no_op() {
    let a = q(1.0, 2.0, 3.0, 4.0);
    let id = Quat::<f64>::IDENTITY;
    let c = a * id;
    assert_eq!(c.x, a.x);
    assert_eq!(c.y, a.y);
    assert_eq!(c.z, a.z);
    assert_eq!(c.w, a.w);
}

// [num::Quat.3]
#[test]
fn mul_quat_identity_left_is_no_op() {
    let a = q(1.0, 2.0, 3.0, 4.0);
    let id = Quat::<f64>::IDENTITY;
    let c = id * a;
    assert_eq!(c.x, a.x);
    assert_eq!(c.y, a.y);
    assert_eq!(c.z, a.z);
    assert_eq!(c.w, a.w);
}

// [num::Quat.4]
#[test]
fn mul_quat_vec3_identity_returns_same_vec() {
    // u = (0,0,0), t = (0,0,0)*2 = (0,0,0)
    // result = v + (0,0,0)*1 + (0,0,0) = v
    let id = Quat::<f64>::IDENTITY;
    let v = v3(3.0, -1.0, 2.0);
    let r = id * v;
    assert_eq!(r.x, v.x);
    assert_eq!(r.y, v.y);
    assert_eq!(r.z, v.z);
}

// [num::Quat.4]
#[test]
fn mul_quat_vec3_concrete_case_a() {
    // q = (1, 0, 0, 1), v = (0, 1, 0)
    // u = (1, 0, 0)
    // cross(u, v) = (0*0 - 0*1, 0*0 - 1*0, 1*1 - 0*0) = (0, 0, 1)
    // t = (0, 0, 2)
    // cross(u, t) = (0*2 - 0*0, 0*0 - 1*2, 1*0 - 0*0) = (0, -2, 0)
    // result = (0,1,0) + (0,0,2)*1 + (0,-2,0) = (0, -1, 2)
    let qv = q(1.0, 0.0, 0.0, 1.0);
    let v = v3(0.0, 1.0, 0.0);
    let r = qv * v;
    assert_eq!(r.x, 0.0f64);
    assert_eq!(r.y, -1.0f64);
    assert_eq!(r.z, 2.0f64);
}

// [num::Quat.4]
#[test]
fn mul_quat_vec3_concrete_case_b() {
    // q = (0, 1, 2, 3), v = (1, 0, 0)
    // u = (0, 1, 2)
    // cross(u, v) = (1*0 - 2*0, 2*1 - 0*0, 0*0 - 1*1) = (0, 2, -1)
    // t = (0, 4, -2)
    // cross(u, t) = (1*(-2) - 2*4, 2*0 - 0*(-2), 0*4 - 1*0) = (-10, 0, 0)
    // result = (1,0,0) + (0,4,-2)*3 + (-10,0,0) = (-9, 12, -6)
    let qv = q(0.0, 1.0, 2.0, 3.0);
    let v = v3(1.0, 0.0, 0.0);
    let r = qv * v;
    assert_eq!(r.x, -9.0f64);
    assert_eq!(r.y, 12.0f64);
    assert_eq!(r.z, -6.0f64);
}

// [num::Quat.5]
#[test]
fn mul_quat_scalar_applies_per_field() {
    let a = q(2.0, -3.0, 4.0, -5.0);
    let s = 3.0f64;
    let c = a * s;
    assert_eq!(c.x, a.x * s);
    assert_eq!(c.y, a.y * s);
    assert_eq!(c.z, a.z * s);
    assert_eq!(c.w, a.w * s);

    let a = Quat {
        x: 1.0f32,
        y: -1.0f32,
        z: 2.0f32,
        w: -2.0f32,
    };
    let s = 4.0f32;
    let c = a * s;
    assert_eq!(c.x, a.x * s);
    assert_eq!(c.y, a.y * s);
    assert_eq!(c.z, a.z * s);
    assert_eq!(c.w, a.w * s);
}

// [num::Quat.5]
#[test]
fn div_quat_scalar_applies_per_field() {
    let a = q(2.0, -4.0, 6.0, -8.0);
    let s = 2.0f64;
    let c = a / s;
    assert_eq!(c.x, a.x / s);
    assert_eq!(c.y, a.y / s);
    assert_eq!(c.z, a.z / s);
    assert_eq!(c.w, a.w / s);

    let a = Quat {
        x: 3.0f32,
        y: -6.0f32,
        z: 9.0f32,
        w: -12.0f32,
    };
    let s = 3.0f32;
    let c = a / s;
    assert_eq!(c.x, a.x / s);
    assert_eq!(c.y, a.y / s);
    assert_eq!(c.z, a.z / s);
    assert_eq!(c.w, a.w / s);
}

// [num::Quat.6]
#[test]
fn add_assign_equals_add_result() {
    let a = q(1.0, 2.0, 3.0, 4.0);
    let b = q(5.0, 6.0, 7.0, 8.0);
    let mut c = a;
    c += b;
    assert_eq!(c, a + b);
}

// [num::Quat.6]
#[test]
fn sub_assign_equals_sub_result() {
    let a = q(5.0, 6.0, 7.0, 8.0);
    let b = q(1.0, 2.0, 3.0, 4.0);
    let mut c = a;
    c -= b;
    assert_eq!(c, a - b);
}

// [num::Quat.6]
#[test]
fn mul_assign_quat_equals_mul_result() {
    let a = q(1.0, 2.0, 3.0, 4.0);
    let b = q(5.0, 6.0, 7.0, 8.0);
    let mut c = a;
    c *= b;
    assert_eq!(c, a * b);
}

// [num::Quat.6]
#[test]
fn mul_assign_scalar_equals_mul_result() {
    let a = q(1.0, 2.0, 3.0, 4.0);
    let s = 3.0f64;
    let mut c = a;
    c *= s;
    assert_eq!(c, a * s);
}

// [num::Quat.6]
#[test]
fn div_assign_scalar_equals_div_result() {
    let a = q(2.0, 4.0, 6.0, 8.0);
    let s = 2.0f64;
    let mut c = a;
    c /= s;
    assert_eq!(c, a / s);
}

// [num::Quat.7]
#[test]
fn neg_negates_all_fields() {
    let a = q(1.0, -2.0, 3.0, -4.0);
    let c = -a;
    assert_eq!(c.x, -a.x);
    assert_eq!(c.y, -a.y);
    assert_eq!(c.z, -a.z);
    assert_eq!(c.w, -a.w);
}

// [num::Quat.7]
#[test]
fn neg_negates_all_fields_f32() {
    let a = Quat {
        x: 5.0f32,
        y: -3.0f32,
        z: 0.0f32,
        w: 1.0f32,
    };
    let c = -a;
    assert_eq!(c.x, -a.x);
    assert_eq!(c.y, -a.y);
    assert_eq!(c.z, -a.z);
    assert_eq!(c.w, -a.w);
}
