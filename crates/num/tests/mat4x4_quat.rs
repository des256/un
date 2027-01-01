use num::{Mat4x4, Quat};

// [num::Mat4x4::from_quat.1]
#[test]
fn from_quat_identity_equals_to_mat4x4() {
    let q = Quat::<f64>::IDENTITY;
    assert_eq!(Mat4x4::from_quat(q), q.to_mat4x4());
}

// [num::Mat4x4::from_quat.1]
#[test]
fn from_quat_general_equals_to_mat4x4() {
    let q = Quat::<f64> {
        x: 0.5,
        y: 0.5,
        z: 0.5,
        w: 0.5,
    };
    assert_eq!(Mat4x4::from_quat(q), q.to_mat4x4());
}

// [num::Mat4x4::from_quat.1]
#[test]
fn from_quat_f32_equals_to_mat4x4() {
    let q = Quat::<f32> {
        x: 0.0,
        y: 1.0,
        z: 0.0,
        w: 0.0,
    };
    assert_eq!(Mat4x4::from_quat(q), q.to_mat4x4());
}

// [num::Mat4x4::from_quat.1]
#[test]
fn from_quat_negative_equals_to_mat4x4() {
    let q = Quat::<f64> {
        x: -0.3,
        y: 0.6,
        z: -0.5,
        w: 0.5,
    };
    assert_eq!(Mat4x4::from_quat(q), q.to_mat4x4());
}

// [num::Mat4x4::from_quat.1]
#[test]
fn from_quat_zero_equals_to_mat4x4() {
    let q = Quat::<f64> {
        x: 0.0,
        y: 0.0,
        z: 0.0,
        w: 0.0,
    };
    assert_eq!(Mat4x4::from_quat(q), q.to_mat4x4());
}
