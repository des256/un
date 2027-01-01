use num::{Mat4x4, Matrix, Vec3};

fn approx_f32(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-5_f32
}

fn approx_f64(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-10_f64
}

// ── num::Mat4x4.4 ─────────────────────────────────────────────────────────────

// [num::Mat4x4.4]
// Right-handed: f × up = (0,0,-1)×(0,1,0) = (1,0,0), so x points right.
// Viewer looks along -z: col2[2] = -f.z = 1 (f is forward = -z).
#[test]
fn view_space_right_handed_neg_z_forward() {
    let eye = Vec3 {
        x: 0.0_f32,
        y: 0.0,
        z: 0.0,
    };
    let target = Vec3 {
        x: 0.0_f32,
        y: 0.0,
        z: -1.0,
    };
    let up = Vec3 {
        x: 0.0_f32,
        y: 1.0,
        z: 0.0,
    };
    let m = Mat4x4::look_at(eye, target, up);
    // r = f.cross(up) = (1,0,0) — x points right in right-handed space
    assert!(approx_f32(m.column(0)[0], 1.0), "r.x = 1: x is right");
    // y axis: u = r.cross(f) = (0,1,0) — y points up
    assert!(approx_f32(m.column(1)[1], 1.0), "u.y = 1: y is up");
    // viewer looks along -z: col2[2] = -f.z = -(-1) = 1
    assert!(
        approx_f32(m.column(2)[2], 1.0),
        "col2[2] = 1: viewer along -z"
    );
}

// [num::Mat4x4.4]
// Right-handed uses f × up (not up × f): with eye at z=5 looking at origin,
// the right vector r = (1,0,0), confirming +x = right.
#[test]
fn view_space_x_is_right_not_left() {
    let eye = Vec3 {
        x: 0.0_f32,
        y: 0.0,
        z: 5.0,
    };
    let target = Vec3 {
        x: 0.0_f32,
        y: 0.0,
        z: 0.0,
    };
    let up = Vec3 {
        x: 0.0_f32,
        y: 1.0,
        z: 0.0,
    };
    let m = Mat4x4::look_at(eye, target, up);
    // r = (0,0,-1).cross((0,1,0)) = (1,0,0), not (-1,0,0) which would be left-handed
    assert!(
        approx_f32(m.column(0)[0], 1.0),
        "r.x = 1 (right-handed: +x = right)"
    );
    assert!(approx_f32(m.column(0)[1], 0.0));
    assert!(approx_f32(m.column(0)[2], 0.0));
}

// ── num::Mat4x4.5 ─────────────────────────────────────────────────────────────

// [num::Mat4x4.5]
// Perspective: x and y scale factors are positive, so direction is preserved after w-divide.
// Also col2.w = -1 ensures clip_w = -z_v > 0 for points in front (z_v < 0).
#[test]
fn perspective_clip_xy_direction_preserved() {
    let m = Mat4x4::<f32>::perspective(std::f32::consts::FRAC_PI_2, 2.0_f32, 1.0_f32, 100.0_f32);
    assert!(
        m.column(0)[0] > 0.0_f32,
        "x scale (h/aspect) must be positive"
    );
    assert!(m.column(1)[1] > 0.0_f32, "y scale (h) must be positive");
    // col2.w = -1: clip_w = -z_v, positive for z_v < 0 (points in front of viewer)
    assert!(
        approx_f32(m.column(2)[3], -1.0),
        "col2.w = -1 so clip_w is positive for front points"
    );
}

// [num::Mat4x4.5]
// Orthographic: x and y scale factors are positive (2*w > 0, 2*h > 0).
// clip_w = 1 always, so direction is directly preserved.
#[test]
fn orthographic_clip_xy_direction_preserved() {
    let m = Mat4x4::<f32>::orthographic(-5.0, 5.0, -4.0, 4.0, 1.0, 100.0);
    assert!(m.column(0)[0] > 0.0_f32, "x scale (2*w) must be positive");
    assert!(m.column(1)[1] > 0.0_f32, "y scale (2*h) must be positive");
    assert!(
        approx_f32(m.column(3)[3], 1.0),
        "col3.w = 1 (orthographic clip_w is always 1)"
    );
}

// ── num::Mat4x4.6 ─────────────────────────────────────────────────────────────

// [num::Mat4x4.6]
// Perspective: NDC depth = 0 at near plane (z_view = -near).
#[test]
fn perspective_depth_zero_at_near_plane() {
    let near = 1.0_f32;
    let far = 100.0_f32;
    let m = Mat4x4::<f32>::perspective(std::f32::consts::FRAC_PI_2, 1.0, near, far);
    // For a point at z_view = -near: clip_z = col2.z * (-near) + col3.z
    let clip_z = m.column(2)[2] * (-near) + m.column(3)[2];
    // clip_w = col2.w * (-near) + col3.w
    let clip_w = m.column(2)[3] * (-near) + m.column(3)[3];
    let ndc_z = clip_z / clip_w;
    assert!(
        approx_f32(ndc_z, 0.0),
        "NDC depth at near plane must be 0, got {ndc_z}"
    );
}

// [num::Mat4x4.6]
// Perspective: NDC depth = 1 at far plane (z_view = -far).
#[test]
fn perspective_depth_one_at_far_plane() {
    let near = 1.0_f32;
    let far = 100.0_f32;
    let m = Mat4x4::<f32>::perspective(std::f32::consts::FRAC_PI_2, 1.0, near, far);
    let clip_z = m.column(2)[2] * (-far) + m.column(3)[2];
    let clip_w = m.column(2)[3] * (-far) + m.column(3)[3];
    let ndc_z = clip_z / clip_w;
    assert!(
        approx_f32(ndc_z, 1.0),
        "NDC depth at far plane must be 1, got {ndc_z}"
    );
}

// [num::Mat4x4.6]
// Orthographic: NDC depth = 0 at near plane (z_view = -near).
#[test]
fn orthographic_depth_zero_at_near_plane() {
    let near = 2.0_f32;
    let far = 50.0_f32;
    let m = Mat4x4::<f32>::orthographic(-10.0, 10.0, -10.0, 10.0, near, far);
    // For orthographic, col2.w = 0 and col3.w = 1, so clip_w = 1.
    let clip_z = m.column(2)[2] * (-near) + m.column(3)[2];
    let clip_w = m.column(2)[3] * (-near) + m.column(3)[3];
    let ndc_z = clip_z / clip_w;
    assert!(
        approx_f32(ndc_z, 0.0),
        "Orthographic NDC depth at near must be 0, got {ndc_z}"
    );
}

// [num::Mat4x4.6]
// Orthographic: NDC depth = 1 at far plane (z_view = -far).
#[test]
fn orthographic_depth_one_at_far_plane() {
    let near = 2.0_f32;
    let far = 50.0_f32;
    let m = Mat4x4::<f32>::orthographic(-10.0, 10.0, -10.0, 10.0, near, far);
    let clip_z = m.column(2)[2] * (-far) + m.column(3)[2];
    let clip_w = m.column(2)[3] * (-far) + m.column(3)[3];
    let ndc_z = clip_z / clip_w;
    assert!(
        approx_f32(ndc_z, 1.0),
        "Orthographic NDC depth at far must be 1, got {ndc_z}"
    );
}

// ── num::Mat4x4::look_at.1 ────────────────────────────────────────────────────

// [num::Mat4x4::look_at.1]
// Canonical case: eye=(0,0,5), target=(0,0,0), up=(0,1,0).
// f=(0,0,-1), r=(1,0,0), u=(0,1,0).
// col0=(1,0,0,0), col1=(0,1,0,0), col2=(0,0,1,0), col3=(0,0,-5,1).
#[test]
fn look_at_canonical_all_columns_f32() {
    let eye = Vec3 {
        x: 0.0_f32,
        y: 0.0,
        z: 5.0,
    };
    let target = Vec3 {
        x: 0.0_f32,
        y: 0.0,
        z: 0.0,
    };
    let up = Vec3 {
        x: 0.0_f32,
        y: 1.0,
        z: 0.0,
    };
    let m = Mat4x4::look_at(eye, target, up);
    // col0 = (r.x, u.x, -f.x, 0) = (1, 0, 0, 0)
    assert!(approx_f32(m.column(0)[0], 1.0), "col0.x");
    assert!(approx_f32(m.column(0)[1], 0.0), "col0.y");
    assert!(approx_f32(m.column(0)[2], 0.0), "col0.z");
    assert!(approx_f32(m.column(0)[3], 0.0), "col0.w");
    // col1 = (r.y, u.y, -f.y, 0) = (0, 1, 0, 0)
    assert!(approx_f32(m.column(1)[0], 0.0), "col1.x");
    assert!(approx_f32(m.column(1)[1], 1.0), "col1.y");
    assert!(approx_f32(m.column(1)[2], 0.0), "col1.z");
    assert!(approx_f32(m.column(1)[3], 0.0), "col1.w");
    // col2 = (r.z, u.z, -f.z, 0) = (0, 0, 1, 0)
    assert!(approx_f32(m.column(2)[0], 0.0), "col2.x");
    assert!(approx_f32(m.column(2)[1], 0.0), "col2.y");
    assert!(approx_f32(m.column(2)[2], 1.0), "col2.z");
    assert!(approx_f32(m.column(2)[3], 0.0), "col2.w");
    // col3 = (-r.dot(eye), -u.dot(eye), f.dot(eye), 1) = (0, 0, -5, 1)
    assert!(approx_f32(m.column(3)[0], 0.0), "col3.x");
    assert!(approx_f32(m.column(3)[1], 0.0), "col3.y");
    assert!(approx_f32(m.column(3)[2], -5.0), "col3.z");
    assert!(approx_f32(m.column(3)[3], 1.0), "col3.w");
}

// [num::Mat4x4::look_at.1]
// Column 3 uses dot-product formula for translation.
// eye=(1,2,3), target=(1,2,2): f=(0,0,-1), r=(1,0,0), u=(0,1,0).
// col3 = (-r.dot(eye), -u.dot(eye), f.dot(eye), 1) = (-1, -2, -3, 1).
#[test]
fn look_at_col3_translation_components() {
    let eye = Vec3 {
        x: 1.0_f32,
        y: 2.0,
        z: 3.0,
    };
    let target = Vec3 {
        x: 1.0_f32,
        y: 2.0,
        z: 2.0,
    };
    let up = Vec3 {
        x: 0.0_f32,
        y: 1.0,
        z: 0.0,
    };
    let m = Mat4x4::look_at(eye, target, up);
    // -r.dot((1,2,3)) = -(1*1+0*2+0*3) = -1
    assert!(approx_f32(m.column(3)[0], -1.0), "col3.x = -r.dot(eye)");
    // -u.dot((1,2,3)) = -(0*1+1*2+0*3) = -2
    assert!(approx_f32(m.column(3)[1], -2.0), "col3.y = -u.dot(eye)");
    // f.dot((1,2,3)) = (0*1+0*2+(-1)*3) = -3
    assert!(approx_f32(m.column(3)[2], -3.0), "col3.z = f.dot(eye)");
    assert!(approx_f32(m.column(3)[3], 1.0), "col3.w = 1");
}

// [num::Mat4x4::look_at.1]
// Non-axis-aligned: eye=(5,0,0), target=(0,0,0), up=(0,1,0).
// f=(-1,0,0), r=(0,0,-1), u=(0,1,0).
// col0=(0,0,1,0), col1=(0,1,0,0), col2=(-1,0,0,0), col3=(0,0,-5,1).
#[test]
fn look_at_sideways_all_columns() {
    let eye = Vec3 {
        x: 5.0_f32,
        y: 0.0,
        z: 0.0,
    };
    let target = Vec3 {
        x: 0.0_f32,
        y: 0.0,
        z: 0.0,
    };
    let up = Vec3 {
        x: 0.0_f32,
        y: 1.0,
        z: 0.0,
    };
    let m = Mat4x4::look_at(eye, target, up);
    // col0 = (r.x, u.x, -f.x, 0) = (0, 0, 1, 0)
    assert!(approx_f32(m.column(0)[0], 0.0));
    assert!(approx_f32(m.column(0)[1], 0.0));
    assert!(approx_f32(m.column(0)[2], 1.0));
    assert!(approx_f32(m.column(0)[3], 0.0));
    // col1 = (r.y, u.y, -f.y, 0) = (0, 1, 0, 0)
    assert!(approx_f32(m.column(1)[0], 0.0));
    assert!(approx_f32(m.column(1)[1], 1.0));
    assert!(approx_f32(m.column(1)[2], 0.0));
    assert!(approx_f32(m.column(1)[3], 0.0));
    // col2 = (r.z, u.z, -f.z, 0) = (-1, 0, 0, 0)
    assert!(approx_f32(m.column(2)[0], -1.0));
    assert!(approx_f32(m.column(2)[1], 0.0));
    assert!(approx_f32(m.column(2)[2], 0.0));
    assert!(approx_f32(m.column(2)[3], 0.0));
    // col3 = (0, 0, f.dot(eye), 1) = (0, 0, -5, 1)
    assert!(approx_f32(m.column(3)[0], 0.0));
    assert!(approx_f32(m.column(3)[1], 0.0));
    assert!(approx_f32(m.column(3)[2], -5.0));
    assert!(approx_f32(m.column(3)[3], 1.0));
}

// [num::Mat4x4::look_at.1]
// f64 variant: same canonical case.
#[test]
fn look_at_canonical_all_columns_f64() {
    let eye = Vec3 {
        x: 0.0_f64,
        y: 0.0,
        z: 3.0,
    };
    let target = Vec3 {
        x: 0.0_f64,
        y: 0.0,
        z: 0.0,
    };
    let up = Vec3 {
        x: 0.0_f64,
        y: 1.0,
        z: 0.0,
    };
    let m = Mat4x4::look_at(eye, target, up);
    assert!(approx_f64(m.column(0)[0], 1.0));
    assert!(approx_f64(m.column(1)[1], 1.0));
    assert!(approx_f64(m.column(2)[2], 1.0));
    assert!(approx_f64(m.column(3)[2], -3.0));
    assert!(approx_f64(m.column(3)[3], 1.0));
}

// ── num::Mat4x4::perspective.1 ────────────────────────────────────────────────

// [num::Mat4x4::perspective.1]
// Full matrix for fov_y=π/3, aspect=1.5, near=0.5, far=500.
#[test]
fn perspective_all_columns_f32() {
    let fov_y = std::f32::consts::FRAC_PI_3;
    let aspect = 1.5_f32;
    let near = 0.5_f32;
    let far = 500.0_f32;
    let h = 1.0_f32 / (fov_y / 2.0).tan();
    let d = far / (near - far);
    let m = Mat4x4::perspective(fov_y, aspect, near, far);
    // col0 = (h/aspect, 0, 0, 0)
    assert!(approx_f32(m.column(0)[0], h / aspect), "col0.x = h/aspect");
    assert_eq!(m.column(0)[1], 0.0_f32, "col0.y = 0");
    assert_eq!(m.column(0)[2], 0.0_f32, "col0.z = 0");
    assert_eq!(m.column(0)[3], 0.0_f32, "col0.w = 0");
    // col1 = (0, h, 0, 0)
    assert_eq!(m.column(1)[0], 0.0_f32, "col1.x = 0");
    assert!(approx_f32(m.column(1)[1], h), "col1.y = h");
    assert_eq!(m.column(1)[2], 0.0_f32, "col1.z = 0");
    assert_eq!(m.column(1)[3], 0.0_f32, "col1.w = 0");
    // col2 = (0, 0, d, -1)
    assert_eq!(m.column(2)[0], 0.0_f32, "col2.x = 0");
    assert_eq!(m.column(2)[1], 0.0_f32, "col2.y = 0");
    assert!(approx_f32(m.column(2)[2], d), "col2.z = d");
    assert_eq!(m.column(2)[3], -1.0_f32, "col2.w = -1");
    // col3 = (0, 0, d*near, 0)
    assert_eq!(m.column(3)[0], 0.0_f32, "col3.x = 0");
    assert_eq!(m.column(3)[1], 0.0_f32, "col3.y = 0");
    assert!(approx_f32(m.column(3)[2], d * near), "col3.z = d*near");
    assert_eq!(m.column(3)[3], 0.0_f32, "col3.w = 0");
}

// ── num::Mat4x4::perspective.2 ────────────────────────────────────────────────

// [num::Mat4x4::perspective.2]
// fov_y is the vertical field of view: col1.y = h = 1/tan(fov_y/2).
#[test]
fn perspective_fov_y_controls_vertical_scale() {
    let fov_y = std::f32::consts::FRAC_PI_4;
    let h = 1.0_f32 / (fov_y / 2.0).tan();
    let m = Mat4x4::<f32>::perspective(fov_y, 1.0, 1.0, 100.0);
    assert!(approx_f32(m.column(1)[1], h), "col1.y = h = 1/tan(fov_y/2)");
}

// [num::Mat4x4::perspective.2]
// Smaller fov_y → larger h (zoomed in more): monotone relationship.
#[test]
fn perspective_smaller_fov_y_gives_larger_vertical_scale() {
    let m60 = Mat4x4::<f32>::perspective(std::f32::consts::FRAC_PI_3, 1.0, 1.0, 100.0);
    let m90 = Mat4x4::<f32>::perspective(std::f32::consts::FRAC_PI_2, 1.0, 1.0, 100.0);
    assert!(
        m60.column(1)[1] > m90.column(1)[1],
        "60° fov_y gives larger vertical scale than 90°"
    );
}

// ── num::Mat4x4::perspective.3 ────────────────────────────────────────────────

// [num::Mat4x4::perspective.3]
// aspect is width/height: col0.x = h/aspect, so col1.y / col0.x = aspect.
#[test]
fn perspective_aspect_controls_horizontal_scale() {
    let fov_y = std::f32::consts::FRAC_PI_2;
    let aspect = 2.0_f32;
    let h = 1.0_f32 / (fov_y / 2.0).tan(); // = 1.0
    let m = Mat4x4::<f32>::perspective(fov_y, aspect, 1.0, 100.0);
    assert!(approx_f32(m.column(0)[0], h / aspect), "col0.x = h/aspect");
}

// [num::Mat4x4::perspective.3]
// y-scale / x-scale = aspect (width/height ratio).
#[test]
fn perspective_y_to_x_scale_ratio_equals_aspect() {
    let aspect = 16.0_f32 / 9.0;
    let m = Mat4x4::<f32>::perspective(std::f32::consts::FRAC_PI_3, aspect, 1.0, 100.0);
    let ratio = m.column(1)[1] / m.column(0)[0];
    assert!(
        approx_f32(ratio, aspect),
        "col1.y / col0.x must equal aspect = {aspect}, got {ratio}"
    );
}

// ── num::Mat4x4::perspective.4 ────────────────────────────────────────────────

// [num::Mat4x4::perspective.4]
// near and far are positive distances: d = far/(near-far).
// col2.z = d and col3.z = d*near reflect the provided near and far values.
#[test]
fn perspective_near_far_in_depth_components() {
    let near = 3.0_f32;
    let far = 300.0_f32;
    let d = far / (near - far);
    let m = Mat4x4::<f32>::perspective(std::f32::consts::FRAC_PI_2, 1.0, near, far);
    assert!(approx_f32(m.column(2)[2], d), "col2.z = d = far/(near-far)");
    assert!(approx_f32(m.column(3)[2], d * near), "col3.z = d*near");
}

// ── num::Mat4x4::orthographic.1 ───────────────────────────────────────────────

// [num::Mat4x4::orthographic.1]
// Symmetric box: left=-5, right=5, bottom=-3, top=3, near=1, far=100.
#[test]
fn orthographic_all_columns_symmetric() {
    let (left, right, bottom, top, near, far) = (-5.0_f32, 5.0, -3.0, 3.0, 1.0, 100.0);
    let w = 1.0_f32 / (right - left);
    let h = 1.0_f32 / (top - bottom);
    let d = 1.0_f32 / (near - far);
    let m = Mat4x4::orthographic(left, right, bottom, top, near, far);
    // col0 = (2*w, 0, 0, 0)
    assert!(approx_f32(m.column(0)[0], 2.0 * w), "col0.x");
    assert_eq!(m.column(0)[1], 0.0_f32, "col0.y");
    assert_eq!(m.column(0)[2], 0.0_f32, "col0.z");
    assert_eq!(m.column(0)[3], 0.0_f32, "col0.w");
    // col1 = (0, 2*h, 0, 0)
    assert_eq!(m.column(1)[0], 0.0_f32, "col1.x");
    assert!(approx_f32(m.column(1)[1], 2.0 * h), "col1.y");
    assert_eq!(m.column(1)[2], 0.0_f32, "col1.z");
    assert_eq!(m.column(1)[3], 0.0_f32, "col1.w");
    // col2 = (0, 0, d, 0)
    assert_eq!(m.column(2)[0], 0.0_f32, "col2.x");
    assert_eq!(m.column(2)[1], 0.0_f32, "col2.y");
    assert!(approx_f32(m.column(2)[2], d), "col2.z");
    assert_eq!(m.column(2)[3], 0.0_f32, "col2.w");
    // col3 = (-(r+l)*w, -(t+b)*h, d*near, 1)
    assert!(approx_f32(m.column(3)[0], -(right + left) * w), "col3.x");
    assert!(approx_f32(m.column(3)[1], -(top + bottom) * h), "col3.y");
    assert!(approx_f32(m.column(3)[2], d * near), "col3.z");
    assert_eq!(m.column(3)[3], 1.0_f32, "col3.w");
}

// [num::Mat4x4::orthographic.1]
// Asymmetric box verifies all formula terms are computed correctly.
#[test]
fn orthographic_all_columns_asymmetric() {
    let (left, right, bottom, top, near, far) = (-1.0_f32, 3.0, -2.0, 4.0, 2.0, 20.0);
    let w = 1.0_f32 / (right - left);
    let h = 1.0_f32 / (top - bottom);
    let d = 1.0_f32 / (near - far);
    let m = Mat4x4::orthographic(left, right, bottom, top, near, far);
    assert!(approx_f32(m.column(0)[0], 2.0 * w), "col0.x = 2*w");
    assert!(approx_f32(m.column(1)[1], 2.0 * h), "col1.y = 2*h");
    assert!(approx_f32(m.column(2)[2], d), "col2.z = d");
    assert_eq!(
        m.column(2)[3],
        0.0_f32,
        "col2.w = 0 (not -1 as in perspective)"
    );
    assert!(
        approx_f32(m.column(3)[0], -(right + left) * w),
        "col3.x = -(r+l)*w"
    );
    assert!(
        approx_f32(m.column(3)[1], -(top + bottom) * h),
        "col3.y = -(t+b)*h"
    );
    assert!(approx_f32(m.column(3)[2], d * near), "col3.z = d*near");
    assert_eq!(m.column(3)[3], 1.0_f32, "col3.w = 1");
}

// ── num::Mat4x4::orthographic.2 ───────────────────────────────────────────────

// [num::Mat4x4::orthographic.2]
// left and right are view-space x boundaries: x=left → NDC x=-1, x=right → NDC x=+1.
#[test]
fn orthographic_left_right_map_to_ndc_bounds() {
    let (left, right) = (-4.0_f32, 6.0);
    let m = Mat4x4::orthographic(left, right, -1.0, 1.0, 1.0, 100.0);
    // NDC x = col0.x * x_v + col3.x (other column contributions for x are zero)
    let ndc_x_left = m.column(0)[0] * left + m.column(3)[0];
    let ndc_x_right = m.column(0)[0] * right + m.column(3)[0];
    assert!(
        approx_f32(ndc_x_left, -1.0),
        "x=left → NDC -1, got {ndc_x_left}"
    );
    assert!(
        approx_f32(ndc_x_right, 1.0),
        "x=right → NDC +1, got {ndc_x_right}"
    );
}

// [num::Mat4x4::orthographic.2]
// bottom and top are view-space y boundaries: y=bottom → NDC y=-1, y=top → NDC y=+1.
#[test]
fn orthographic_bottom_top_map_to_ndc_bounds() {
    let (bottom, top) = (-3.0_f32, 5.0);
    let m = Mat4x4::orthographic(-1.0, 1.0, bottom, top, 1.0, 100.0);
    let ndc_y_bottom = m.column(1)[1] * bottom + m.column(3)[1];
    let ndc_y_top = m.column(1)[1] * top + m.column(3)[1];
    assert!(
        approx_f32(ndc_y_bottom, -1.0),
        "y=bottom → NDC -1, got {ndc_y_bottom}"
    );
    assert!(
        approx_f32(ndc_y_top, 1.0),
        "y=top → NDC +1, got {ndc_y_top}"
    );
}

// ── num::Mat4x4::orthographic.3 ───────────────────────────────────────────────

// [num::Mat4x4::orthographic.3]
// near and far are positive distances: d = 1/(near-far), col2.z = d, col3.z = d*near.
#[test]
fn orthographic_near_far_in_depth_components() {
    let near = 5.0_f32;
    let far = 50.0_f32;
    let d = 1.0_f32 / (near - far);
    let m = Mat4x4::<f32>::orthographic(-1.0, 1.0, -1.0, 1.0, near, far);
    assert!(approx_f32(m.column(2)[2], d), "col2.z = d = 1/(near-far)");
    assert!(approx_f32(m.column(3)[2], d * near), "col3.z = d*near");
}
