use num::{Mat3x3, Mat4x4, Quat, Vec3};

// ── to_mat3x3 ────────────────────────────────────────────────────────────────

// [num::Quat::to_mat3x3.1]
// Identity quaternion (0, 0, 0, 1) must produce the identity matrix.
// All entries are integer-valued so no floating-point tolerance is needed.
#[test]
fn to_mat3x3_identity_quat_gives_identity_matrix() {
    let q = Quat::<f64>::IDENTITY;
    let m = q.to_mat3x3();
    // col 0
    assert_eq!(m.x.x, 1.0_f64, "col0.x");
    assert_eq!(m.x.y, 0.0_f64, "col0.y");
    assert_eq!(m.x.z, 0.0_f64, "col0.z");
    // col 1
    assert_eq!(m.y.x, 0.0_f64, "col1.x");
    assert_eq!(m.y.y, 1.0_f64, "col1.y");
    assert_eq!(m.y.z, 0.0_f64, "col1.z");
    // col 2
    assert_eq!(m.z.x, 0.0_f64, "col2.x");
    assert_eq!(m.z.y, 0.0_f64, "col2.y");
    assert_eq!(m.z.z, 1.0_f64, "col2.z");
}

// [num::Quat::to_mat3x3.1]
// Quat(0.5, 0.5, 0.5, 0.5) is a unit quaternion; all formula values are
// integer multiples of 0.5 so arithmetic is exact in f64.
// Expected: col0=(0,1,0), col1=(0,0,1), col2=(1,0,0).
#[test]
fn to_mat3x3_formula_all_components_equal() {
    let q = Quat::<f64> {
        x: 0.5,
        y: 0.5,
        z: 0.5,
        w: 0.5,
    };
    let m = q.to_mat3x3();
    // col 0: (1-2*(y*y+z*z), 2*(x*y+w*z), 2*(x*z-w*y))
    //      = (1-2*(0.25+0.25), 2*(0.25+0.25), 2*(0.25-0.25))
    //      = (0, 1, 0)
    assert_eq!(m.x.x, 0.0_f64, "col0.x");
    assert_eq!(m.x.y, 1.0_f64, "col0.y");
    assert_eq!(m.x.z, 0.0_f64, "col0.z");
    // col 1: (2*(x*y-w*z), 1-2*(x*x+z*z), 2*(y*z+w*x))
    //      = (2*(0.25-0.25), 1-2*(0.25+0.25), 2*(0.25+0.25))
    //      = (0, 0, 1)
    assert_eq!(m.y.x, 0.0_f64, "col1.x");
    assert_eq!(m.y.y, 0.0_f64, "col1.y");
    assert_eq!(m.y.z, 1.0_f64, "col1.z");
    // col 2: (2*(x*z+w*y), 2*(y*z-w*x), 1-2*(x*x+y*y))
    //      = (2*(0.25+0.25), 2*(0.25-0.25), 1-2*(0.25+0.25))
    //      = (1, 0, 0)
    assert_eq!(m.z.x, 1.0_f64, "col2.x");
    assert_eq!(m.z.y, 0.0_f64, "col2.y");
    assert_eq!(m.z.z, 0.0_f64, "col2.z");
}

// [num::Quat::to_mat3x3.2]
// A non-unit quaternion must produce results from the raw formula, not from a
// normalized version.  Quat(1, 1, 0, 0) has length √2.
//   col0.x = 1 - 2*(1*1 + 0*0) = -1   (normalized → 0)
//   col2.z = 1 - 2*(1*1 + 1*1) = -3   (normalized → -1)
#[test]
fn to_mat3x3_uses_unnormalized_self() {
    let q = Quat::<f64> {
        x: 1.0,
        y: 1.0,
        z: 0.0,
        w: 0.0,
    };
    let m = q.to_mat3x3();
    assert_eq!(m.x.x, -1.0_f64, "col0.x must use raw x,y,z,w");
    assert_eq!(m.z.z, -3.0_f64, "col2.z must use raw x,y,z,w");
}

// ── to_mat4x4 ────────────────────────────────────────────────────────────────

// [num::Quat::to_mat4x4.1]
// to_mat4x4() must equal Mat4x4::from_mat3x3(self.to_mat3x3()).
#[test]
fn to_mat4x4_equals_from_mat3x3_of_to_mat3x3_identity() {
    let q = Quat::<f64>::IDENTITY;
    assert_eq!(q.to_mat4x4(), Mat4x4::from_mat3x3(q.to_mat3x3()));
}

// [num::Quat::to_mat4x4.1]
// Same check for a non-identity quaternion.
#[test]
fn to_mat4x4_equals_from_mat3x3_of_to_mat3x3_general() {
    let q = Quat::<f64> {
        x: 0.5,
        y: 0.5,
        z: 0.5,
        w: 0.5,
    };
    assert_eq!(q.to_mat4x4(), Mat4x4::from_mat3x3(q.to_mat3x3()));
}

// ── from_mat3x3 helpers ───────────────────────────────────────────────────────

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

// ── from_mat3x3 case 1 (t > 0) ───────────────────────────────────────────────

// [num::Quat::from_mat3x3.1]
// Identity matrix: t = 1+1+1 = 3 > 0.
// s = sqrt(4)*2 = 4; all off-diagonal entries 0 so x=y=z=0, w=1.
#[test]
fn from_mat3x3_case1_identity_gives_identity_quat() {
    // col0=(1,0,0), col1=(0,1,0), col2=(0,0,1)
    let m = mat3((1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0));
    let q = Quat::<f64>::from_mat3x3(m);
    assert_eq!(q.x, 0.0_f64, "x");
    assert_eq!(q.y, 0.0_f64, "y");
    assert_eq!(q.z, 0.0_f64, "z");
    assert_eq!(q.w, 1.0_f64, "w");
}

// [num::Quat::from_mat3x3.1]
// Rotation matrix with t=1 > 0 (90° around X, using integer-valued entries).
// col0=(1,0,0), col1=(0,0,1), col2=(0,-1,0):
//   t = 1+0+0 = 1 > 0
//   s = sqrt(2)*2
//   x = (m.y.z - m.z.y)/s = (1-(-1))/s = 2/s = 1/sqrt(2)
//   y = (m.z.x - m.x.z)/s = 0
//   z = (m.x.y - m.y.x)/s = 0
//   w = s/4 = sqrt(2)/2 = 1/sqrt(2)
#[test]
fn from_mat3x3_case1_rot90x_exact_formula() {
    // 90-degree rotation around X: col1 and col2 are swapped with a sign flip.
    let m = mat3((1.0, 0.0, 0.0), (0.0, 0.0, 1.0), (0.0, -1.0, 0.0));
    let t = m.x.x + m.y.y + m.z.z; // = 1 + 0 + 0 = 1
    assert!(t > 0.0_f64);
    let s = (t + 1.0_f64).sqrt() * 2.0_f64;
    let expected_x = (m.y.z - m.z.y) / s;
    let expected_y = (m.z.x - m.x.z) / s;
    let expected_z = (m.x.y - m.y.x) / s;
    let expected_w = s / 4.0_f64;
    let q = Quat::<f64>::from_mat3x3(m);
    assert_eq!(q.x, expected_x, "x");
    assert_eq!(q.y, expected_y, "y");
    assert_eq!(q.z, expected_z, "z");
    assert_eq!(q.w, expected_w, "w");
}

// ── from_mat3x3 case 2 (t≤0, m.x.x > m.y.y and m.x.x > m.z.z) ──────────────

// [num::Quat::from_mat3x3.2]
// 180° rotation around X: col0=(1,0,0), col1=(0,-1,0), col2=(0,0,-1).
//   t = 1-1-1 = -1 ≤ 0
//   m.x.x=1 > m.y.y=-1 and m.x.x=1 > m.z.z=-1  → case 2
//   s = sqrt(1+1-(-1)-(-1))*2 = sqrt(4)*2 = 4
//   x=1, y=0, z=0, w=0
#[test]
fn from_mat3x3_case2_rot180x() {
    let m = mat3((1.0, 0.0, 0.0), (0.0, -1.0, 0.0), (0.0, 0.0, -1.0));
    let t = m.x.x + m.y.y + m.z.z;
    assert!(t <= 0.0_f64);
    assert!(m.x.x > m.y.y && m.x.x > m.z.z);
    let s = (1.0_f64 + m.x.x - m.y.y - m.z.z).sqrt() * 2.0_f64;
    let expected_x = s / 4.0_f64;
    let expected_y = (m.y.x + m.x.y) / s;
    let expected_z = (m.z.x + m.x.z) / s;
    let expected_w = (m.y.z - m.z.y) / s;
    let q = Quat::<f64>::from_mat3x3(m);
    assert_eq!(q.x, expected_x, "x");
    assert_eq!(q.y, expected_y, "y");
    assert_eq!(q.z, expected_z, "z");
    assert_eq!(q.w, expected_w, "w");
}

// ── from_mat3x3 case 3 (t≤0, m.x.x not greatest, m.y.y > m.z.z) ─────────────

// [num::Quat::from_mat3x3.3]
// 180° rotation around Y: col0=(-1,0,0), col1=(0,1,0), col2=(0,0,-1).
//   t = -1+1-1 = -1 ≤ 0
//   m.x.x=-1 is NOT > both m.y.y=1 and m.z.z=-1
//   m.y.y=1 > m.z.z=-1  → case 3
//   s = sqrt(1+1-(-1)-(-1))*2 = 4
//   x=0, y=1, z=0, w=0
#[test]
fn from_mat3x3_case3_rot180y() {
    let m = mat3((-1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, -1.0));
    let t = m.x.x + m.y.y + m.z.z;
    assert!(t <= 0.0_f64);
    assert!(!(m.x.x > m.y.y && m.x.x > m.z.z));
    assert!(m.y.y > m.z.z);
    let s = (1.0_f64 + m.y.y - m.x.x - m.z.z).sqrt() * 2.0_f64;
    let expected_x = (m.y.x + m.x.y) / s;
    let expected_y = s / 4.0_f64;
    let expected_z = (m.z.y + m.y.z) / s;
    let expected_w = (m.z.x - m.x.z) / s;
    let q = Quat::<f64>::from_mat3x3(m);
    assert_eq!(q.x, expected_x, "x");
    assert_eq!(q.y, expected_y, "y");
    assert_eq!(q.z, expected_z, "z");
    assert_eq!(q.w, expected_w, "w");
}

// ── from_mat3x3 case 4 (every other case) ────────────────────────────────────

// [num::Quat::from_mat3x3.4]
// 180° rotation around Z: col0=(-1,0,0), col1=(0,-1,0), col2=(0,0,1).
//   t = -1-1+1 = -1 ≤ 0
//   m.x.x=-1 is NOT > both m.y.y=-1 and m.z.z=1  (fails because m.x.x <= m.z.z)
//   m.y.y=-1 is NOT > m.z.z=1
//   → case 4
//   s = sqrt(1+1-(-1)-(-1))*2 = 4
//   x=0, y=0, z=1, w=0
#[test]
fn from_mat3x3_case4_rot180z() {
    let m = mat3((-1.0, 0.0, 0.0), (0.0, -1.0, 0.0), (0.0, 0.0, 1.0));
    let t = m.x.x + m.y.y + m.z.z;
    assert!(t <= 0.0_f64);
    assert!(!(m.x.x > m.y.y && m.x.x > m.z.z));
    assert!(!(m.y.y > m.z.z));
    let s = (1.0_f64 + m.z.z - m.x.x - m.y.y).sqrt() * 2.0_f64;
    let expected_x = (m.z.x + m.x.z) / s;
    let expected_y = (m.z.y + m.y.z) / s;
    let expected_z = s / 4.0_f64;
    let expected_w = (m.x.y - m.y.x) / s;
    let q = Quat::<f64>::from_mat3x3(m);
    assert_eq!(q.x, expected_x, "x");
    assert_eq!(q.y, expected_y, "y");
    assert_eq!(q.z, expected_z, "z");
    assert_eq!(q.w, expected_w, "w");
}

// ── from_mat3x3 does not validate the input ───────────────────────────────────

// [num::Quat::from_mat3x3.5]
// Passing a non-rotation matrix must not panic.
// The zero matrix falls into case 4 (t=0 ≤ 0, none of the "greater" conditions
// hold) with s = sqrt(1+0-0-0)*2 = 2; z = s/4 = 0.5, others = 0.
#[test]
fn from_mat3x3_does_not_panic_on_non_rotation_matrix() {
    let zero = mat3((0.0, 0.0, 0.0), (0.0, 0.0, 0.0), (0.0, 0.0, 0.0));
    let q = Quat::<f64>::from_mat3x3(zero);
    // Must not have panicked; verify it produces the formula result for case 4.
    let s = (1.0_f64 + 0.0 - 0.0 - 0.0).sqrt() * 2.0_f64; // = 2.0
    assert_eq!(q.x, 0.0_f64, "x");
    assert_eq!(q.y, 0.0_f64, "y");
    assert_eq!(q.z, s / 4.0_f64, "z"); // = 0.5
    assert_eq!(q.w, 0.0_f64, "w");
}

// [num::Quat::from_mat3x3.5]
// Passing a scaling matrix (not a rotation) must not panic.
#[test]
fn from_mat3x3_does_not_panic_on_scaling_matrix() {
    // 2x scale: col0=(2,0,0), col1=(0,2,0), col2=(0,0,2)
    // t = 2+2+2 = 6 > 0  → case 1, s = sqrt(7)*2
    let m = mat3((2.0, 0.0, 0.0), (0.0, 2.0, 0.0), (0.0, 0.0, 2.0));
    let _q = Quat::<f64>::from_mat3x3(m); // must not panic
}
