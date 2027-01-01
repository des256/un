use num::{Mat3x3, Quat, Vec3};

fn mat3(x: (f64, f64, f64), y: (f64, f64, f64), z: (f64, f64, f64)) -> Mat3x3<f64> {
    Mat3x3 {
        x: Vec3 {
            x: x.0,
            y: x.1,
            z: x.2,
        },
        y: Vec3 {
            x: y.0,
            y: y.1,
            z: y.2,
        },
        z: Vec3 {
            x: z.0,
            y: z.1,
            z: z.2,
        },
    }
}

// [num::Mat3x3::from_quat.1]
#[test]
fn from_quat_identity_equals_to_mat3x3() {
    let q = Quat::<f64>::IDENTITY;
    assert_eq!(Mat3x3::from_quat(q), q.to_mat3x3());
}

// [num::Mat3x3::from_quat.1]
#[test]
fn from_quat_general_equals_to_mat3x3() {
    let q = Quat::<f64> {
        x: 0.5,
        y: 0.5,
        z: 0.5,
        w: 0.5,
    };
    assert_eq!(Mat3x3::from_quat(q), q.to_mat3x3());
}

// [num::Mat3x3::from_quat.1]
#[test]
fn from_quat_f32_equals_to_mat3x3() {
    let q = Quat::<f32> {
        x: 0.0,
        y: 1.0,
        z: 0.0,
        w: 0.0,
    };
    assert_eq!(Mat3x3::from_quat(q), q.to_mat3x3());
}

// [num::Mat3x3::to_quat.1]
#[test]
fn to_quat_identity_matrix_equals_from_mat3x3() {
    let m = mat3((1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0));
    assert_eq!(m.to_quat(), Quat::from_mat3x3(m));
}

// [num::Mat3x3::to_quat.1]
#[test]
fn to_quat_general_matrix_equals_from_mat3x3() {
    // 90-degree rotation around X: col1=(0,0,1), col2=(0,-1,0)
    let m = mat3((1.0, 0.0, 0.0), (0.0, 0.0, 1.0), (0.0, -1.0, 0.0));
    assert_eq!(m.to_quat(), Quat::from_mat3x3(m));
}

// [num::Mat3x3::to_quat.1]
#[test]
fn to_quat_f32_equals_from_mat3x3() {
    let m = Mat3x3::<f32> {
        x: Vec3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
        y: Vec3 {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        },
        z: Vec3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
    };
    assert_eq!(m.to_quat(), Quat::from_mat3x3(m));
}
