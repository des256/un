use num::{Quat, Vec4};

fn mk(x: f64, y: f64, z: f64, w: f64) -> Quat<f64> {
    Quat { x, y, z, w }
}

// [num::Quat.1]
#[test]
fn quat_layout_x_y_z_w() {
    assert_eq!(std::mem::offset_of!(Quat<f32>, x), 0);
    assert_eq!(
        std::mem::offset_of!(Quat<f32>, y),
        std::mem::size_of::<f32>()
    );
    assert_eq!(
        std::mem::offset_of!(Quat<f32>, z),
        2 * std::mem::size_of::<f32>()
    );
    assert_eq!(
        std::mem::offset_of!(Quat<f32>, w),
        3 * std::mem::size_of::<f32>()
    );
    assert_eq!(std::mem::offset_of!(Quat<f64>, x), 0);
    assert_eq!(
        std::mem::offset_of!(Quat<f64>, y),
        std::mem::size_of::<f64>()
    );
    assert_eq!(
        std::mem::offset_of!(Quat<f64>, z),
        2 * std::mem::size_of::<f64>()
    );
    assert_eq!(
        std::mem::offset_of!(Quat<f64>, w),
        3 * std::mem::size_of::<f64>()
    );
}

// [num::Quat::IDENTITY.1]
#[test]
fn identity_is_0_0_0_1() {
    let id = Quat::<f64>::IDENTITY;
    assert_eq!(id.x, 0.0f64);
    assert_eq!(id.y, 0.0f64);
    assert_eq!(id.z, 0.0f64);
    assert_eq!(id.w, 1.0f64);

    let id = Quat::<f32>::IDENTITY;
    assert_eq!(id.x, 0.0f32);
    assert_eq!(id.y, 0.0f32);
    assert_eq!(id.z, 0.0f32);
    assert_eq!(id.w, 1.0f32);
}

// [num::Quat::from_vec4.1]
#[test]
fn from_vec4_fields_match_vec4_fields() {
    let v = Vec4 {
        x: 1.0f64,
        y: 2.0f64,
        z: 3.0f64,
        w: 4.0f64,
    };
    let q = Quat::from_vec4(v);
    assert_eq!(q.x, v.x);
    assert_eq!(q.y, v.y);
    assert_eq!(q.z, v.z);
    assert_eq!(q.w, v.w);

    let v = Vec4 {
        x: -1.0f32,
        y: 0.5f32,
        z: -0.5f32,
        w: 0.0f32,
    };
    let q = Quat::from_vec4(v);
    assert_eq!(q.x, v.x);
    assert_eq!(q.y, v.y);
    assert_eq!(q.z, v.z);
    assert_eq!(q.w, v.w);
}

// [num::Quat::to_vec4.1]
#[test]
fn to_vec4_fields_match_quat_fields() {
    let q = mk(1.0, 2.0, 3.0, 4.0);
    let v = q.to_vec4();
    assert_eq!(v.x, q.x);
    assert_eq!(v.y, q.y);
    assert_eq!(v.z, q.z);
    assert_eq!(v.w, q.w);

    let q = Quat {
        x: -1.0f32,
        y: 0.5f32,
        z: -0.5f32,
        w: 0.0f32,
    };
    let v = q.to_vec4();
    assert_eq!(v.x, q.x);
    assert_eq!(v.y, q.y);
    assert_eq!(v.z, q.z);
    assert_eq!(v.w, q.w);
}

// [num::Quat::dot.1]
#[test]
fn dot_is_sum_of_component_products() {
    let a = mk(1.0, 2.0, 3.0, 4.0);
    let b = mk(5.0, 6.0, 7.0, 8.0);
    assert_eq!(a.dot(b), a.x * b.x + a.y * b.y + a.z * b.z + a.w * b.w);

    let a = mk(0.0, 1.0, 0.0, 0.0);
    let b = mk(0.0, 0.0, 1.0, 0.0);
    assert_eq!(a.dot(b), 0.0f64);

    let a = mk(1.0, 0.0, 0.0, 0.0);
    let b = mk(1.0, 0.0, 0.0, 0.0);
    assert_eq!(a.dot(b), 1.0f64);

    let a = mk(-1.0, 2.0, -3.0, 4.0);
    let b = mk(5.0, -6.0, 7.0, -8.0);
    assert_eq!(a.dot(b), a.x * b.x + a.y * b.y + a.z * b.z + a.w * b.w);
}

// [num::Quat::length_squared.1]
#[test]
fn length_squared_equals_dot_self() {
    let q = mk(1.0, 2.0, 3.0, 4.0);
    assert_eq!(q.length_squared(), q.dot(q));

    let q = mk(0.0, 0.0, 0.0, 1.0);
    assert_eq!(q.length_squared(), q.dot(q));

    let q = mk(-1.0, 2.0, -3.0, 4.0);
    assert_eq!(q.length_squared(), q.dot(q));
}

// [num::Quat::length.1]
#[test]
fn length_is_sqrt_of_length_squared() {
    let q = mk(1.0, 2.0, 3.0, 4.0);
    assert_eq!(q.length(), q.length_squared().sqrt());

    let q = mk(0.0, 0.0, 0.0, 1.0);
    assert_eq!(q.length(), 1.0f64);

    let q = mk(-3.0, 4.0, 0.0, 0.0);
    assert_eq!(q.length(), q.length_squared().sqrt());
}

// [num::Quat::normalize.1]
#[test]
fn normalize_returns_self_divided_by_length() {
    let q = mk(1.0, 2.0, 3.0, 4.0);
    let n = q.normalize();
    let len = q.length();
    assert_eq!(n.x, q.x / len);
    assert_eq!(n.y, q.y / len);
    assert_eq!(n.z, q.z / len);
    assert_eq!(n.w, q.w / len);

    let q = mk(0.0, 0.0, 0.0, 2.0);
    let n = q.normalize();
    let len = q.length();
    assert_eq!(n.x, q.x / len);
    assert_eq!(n.y, q.y / len);
    assert_eq!(n.z, q.z / len);
    assert_eq!(n.w, q.w / len);

    let q = mk(-1.0, 1.0, -1.0, 1.0);
    let n = q.normalize();
    let len = q.length();
    assert_eq!(n.x, q.x / len);
    assert_eq!(n.y, q.y / len);
    assert_eq!(n.z, q.z / len);
    assert_eq!(n.w, q.w / len);
}

// [num::Quat::conj.1]
#[test]
fn conj_negates_xyz_and_keeps_w() {
    let q = mk(1.0, 2.0, 3.0, 4.0);
    let c = q.conj();
    assert_eq!(c.x, -q.x);
    assert_eq!(c.y, -q.y);
    assert_eq!(c.z, -q.z);
    assert_eq!(c.w, q.w);

    let q = mk(-1.0, -2.0, -3.0, -4.0);
    let c = q.conj();
    assert_eq!(c.x, -q.x);
    assert_eq!(c.y, -q.y);
    assert_eq!(c.z, -q.z);
    assert_eq!(c.w, q.w);

    let q = mk(0.0, 0.0, 0.0, 1.0);
    let c = q.conj();
    assert_eq!(c.x, 0.0f64);
    assert_eq!(c.y, 0.0f64);
    assert_eq!(c.z, 0.0f64);
    assert_eq!(c.w, 1.0f64);
}

// [num::Quat::inverse.1]
#[test]
fn inverse_is_conj_divided_by_length_squared() {
    let q = mk(1.0, 2.0, 3.0, 4.0);
    let inv = q.inverse();
    let conj = q.conj();
    let ls = q.length_squared();
    assert_eq!(inv.x, conj.x / ls);
    assert_eq!(inv.y, conj.y / ls);
    assert_eq!(inv.z, conj.z / ls);
    assert_eq!(inv.w, conj.w / ls);

    let q = mk(0.0, 0.0, 0.0, 1.0);
    let inv = q.inverse();
    let conj = q.conj();
    let ls = q.length_squared();
    assert_eq!(inv.x, conj.x / ls);
    assert_eq!(inv.y, conj.y / ls);
    assert_eq!(inv.z, conj.z / ls);
    assert_eq!(inv.w, conj.w / ls);

    let q = mk(-1.0, 2.0, -3.0, 0.0);
    let inv = q.inverse();
    let conj = q.conj();
    let ls = q.length_squared();
    assert_eq!(inv.x, conj.x / ls);
    assert_eq!(inv.y, conj.y / ls);
    assert_eq!(inv.z, conj.z / ls);
    assert_eq!(inv.w, conj.w / ls);
}

// [num::Quat::is_nan.1]
#[test]
fn is_nan_true_iff_any_field_is_nan() {
    assert!(!mk(1.0, 2.0, 3.0, 4.0).is_nan());
    assert!(!mk(0.0, 0.0, 0.0, 1.0).is_nan());
    assert!(
        !Quat {
            x: f64::INFINITY,
            y: 1.0f64,
            z: 1.0f64,
            w: 1.0f64,
        }
        .is_nan()
    );

    assert!(
        Quat {
            x: f64::NAN,
            y: 1.0f64,
            z: 1.0f64,
            w: 1.0f64,
        }
        .is_nan()
    );
    assert!(
        Quat {
            x: 1.0f64,
            y: f64::NAN,
            z: 1.0f64,
            w: 1.0f64,
        }
        .is_nan()
    );
    assert!(
        Quat {
            x: 1.0f64,
            y: 1.0f64,
            z: f64::NAN,
            w: 1.0f64,
        }
        .is_nan()
    );
    assert!(
        Quat {
            x: 1.0f64,
            y: 1.0f64,
            z: 1.0f64,
            w: f64::NAN,
        }
        .is_nan()
    );
    assert!(
        Quat {
            x: f64::NAN,
            y: f64::NAN,
            z: f64::NAN,
            w: f64::NAN,
        }
        .is_nan()
    );
}

// [num::Quat::is_finite.1]
#[test]
fn is_finite_true_iff_all_fields_are_finite() {
    assert!(mk(1.0, 2.0, 3.0, 4.0).is_finite());
    assert!(mk(0.0, 0.0, 0.0, 1.0).is_finite());

    assert!(
        !Quat {
            x: f64::INFINITY,
            y: 1.0f64,
            z: 1.0f64,
            w: 1.0f64,
        }
        .is_finite()
    );
    assert!(
        !Quat {
            x: 1.0f64,
            y: f64::NEG_INFINITY,
            z: 1.0f64,
            w: 1.0f64,
        }
        .is_finite()
    );
    assert!(
        !Quat {
            x: 1.0f64,
            y: 1.0f64,
            z: f64::INFINITY,
            w: 1.0f64,
        }
        .is_finite()
    );
    assert!(
        !Quat {
            x: 1.0f64,
            y: 1.0f64,
            z: 1.0f64,
            w: f64::INFINITY,
        }
        .is_finite()
    );
    assert!(
        !Quat {
            x: f64::NAN,
            y: 1.0f64,
            z: 1.0f64,
            w: 1.0f64,
        }
        .is_finite()
    );
}
