use num::{Vec2, Vector};

fn approx_eq(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-5
}

// [num::Vector::length.1]
#[test]
fn length_equals_sqrt_of_length_squared() {
    let v = Vec2 {
        x: 3.0_f32,
        y: 4.0_f32,
    };
    assert_eq!(v.length(), v.length_squared().sqrt());
}

// [num::Vector::length.1]
#[test]
fn length_zero_vector_is_zero() {
    assert_eq!(Vec2::<f32>::ZERO.length(), 0.0_f32);
}

// [num::Vector::distance.1]
#[test]
fn distance_equals_diff_length() {
    let a = Vec2 {
        x: 1.0_f32,
        y: 2.0_f32,
    };
    let b = Vec2 {
        x: 4.0_f32,
        y: 6.0_f32,
    };
    assert_eq!(a.distance(b), (a - b).length());
}

// [num::Vector::distance.1]
#[test]
fn distance_to_self_is_zero() {
    let v = Vec2 {
        x: 3.0_f32,
        y: 7.0_f32,
    };
    assert_eq!(v.distance(v), 0.0_f32);
}

// [num::Vector::normalize.1]
#[test]
fn normalize_equals_self_div_length() {
    let v = Vec2 {
        x: 3.0_f32,
        y: 4.0_f32,
    };
    assert_eq!(v.normalize(), v / v.length());
}

// [num::Vector::normalize.1]
#[test]
fn normalize_unit_vector_is_unchanged() {
    let v = Vec2 {
        x: 1.0_f32,
        y: 0.0_f32,
    };
    assert_eq!(v.normalize(), v);
}

// [num::Vector::normalize.2]
#[test]
fn normalize_zero_does_not_panic() {
    let _ = Vec2::<f32>::ZERO.normalize();
}

// [num::Vector::try_normalize.1]
#[test]
fn try_normalize_zero_returns_none() {
    assert!(Vec2::<f32>::ZERO.try_normalize().is_none());
}

// [num::Vector::try_normalize.1]
#[test]
fn try_normalize_infinite_returns_none() {
    let v = Vec2 {
        x: f32::INFINITY,
        y: 0.0_f32,
    };
    assert!(v.try_normalize().is_none());
}

// [num::Vector::try_normalize.1]
#[test]
fn try_normalize_nan_returns_none() {
    let v = Vec2 {
        x: f32::NAN,
        y: 0.0_f32,
    };
    assert!(v.try_normalize().is_none());
}

// [num::Vector::try_normalize.1]
#[test]
fn try_normalize_valid_returns_some_normalize() {
    let v = Vec2 {
        x: 3.0_f32,
        y: 4.0_f32,
    };
    assert_eq!(v.try_normalize(), Some(v.normalize()));
}

// [num::Vector::reflect.1]
#[test]
fn reflect_matches_formula() {
    let v = Vec2 {
        x: 1.0_f32,
        y: -1.0_f32,
    };
    let n = Vec2 {
        x: 0.0_f32,
        y: 1.0_f32,
    };
    let dot = n.dot(v);
    let expected = v - n * (2.0_f32 * dot);
    assert_eq!(v.reflect(n), expected);
}

// [num::Vector::refract.1]
#[test]
fn refract_k_negative_returns_zero() {
    // v = (sqrt(3)/2, -0.5), n = (0,1), eta = 2
    // d = -0.5, k = 1 - 4*(1 - 0.25) = -2 < 0
    let v = Vec2 {
        x: 3.0_f32.sqrt() / 2.0,
        y: -0.5_f32,
    };
    let n = Vec2 {
        x: 0.0_f32,
        y: 1.0_f32,
    };
    let eta = 2.0_f32;
    assert_eq!(v.refract(n, eta), Vec2::<f32>::ZERO);
}

// [num::Vector::refract.1]
#[test]
fn refract_k_nonnegative_matches_formula() {
    // v = (0,-1), n = (0,1), eta = 1
    // d = -1, k = 1 - 1*(1 - 1) = 1 >= 0
    // result = v*1 - n*(1*(-1) + sqrt(1)) = (0,-1) - (0,0) = (0,-1)
    let v = Vec2 {
        x: 0.0_f32,
        y: -1.0_f32,
    };
    let n = Vec2 {
        x: 0.0_f32,
        y: 1.0_f32,
    };
    let eta = 1.0_f32;
    let d = n.dot(v);
    let k = 1.0_f32 - eta * eta * (1.0_f32 - d * d);
    let expected = v * eta - n * (eta * d + k.sqrt());
    assert_eq!(v.refract(n, eta), expected);
}

// [num::Vector::face_forward.1]
#[test]
fn face_forward_returns_self_when_ref_dot_inc_negative() {
    let v = Vec2 {
        x: 0.0_f32,
        y: 1.0_f32,
    };
    let incident = Vec2 {
        x: 0.0_f32,
        y: -1.0_f32,
    };
    let reference = Vec2 {
        x: 0.0_f32,
        y: 1.0_f32,
    };
    // reference.dot(incident) = -1.0 < 0 → returns self
    assert_eq!(v.face_forward(incident, reference), v);
}

// [num::Vector::face_forward.1]
#[test]
fn face_forward_returns_neg_self_when_ref_dot_inc_nonnegative() {
    let v = Vec2 {
        x: 0.0_f32,
        y: 1.0_f32,
    };
    let incident = Vec2 {
        x: 0.0_f32,
        y: 1.0_f32,
    };
    let reference = Vec2 {
        x: 0.0_f32,
        y: 1.0_f32,
    };
    // reference.dot(incident) = 1.0 >= 0 → returns -self
    assert_eq!(v.face_forward(incident, reference), -v);
}

// [num::Vector::face_forward.1]
#[test]
fn face_forward_returns_neg_self_when_ref_dot_inc_zero() {
    let v = Vec2 {
        x: 1.0_f32,
        y: 0.0_f32,
    };
    let incident = Vec2 {
        x: 0.0_f32,
        y: 1.0_f32,
    };
    let reference = Vec2 {
        x: 1.0_f32,
        y: 0.0_f32,
    };
    // reference.dot(incident) = 0.0, not < 0 → returns -self
    assert_eq!(v.face_forward(incident, reference), -v);
}

// [num::Vector::project_onto.1]
#[test]
fn project_onto_matches_formula() {
    let v = Vec2 {
        x: 2.0_f32,
        y: 3.0_f32,
    };
    let onto = Vec2 {
        x: 1.0_f32,
        y: 0.0_f32,
    };
    let expected = onto * (v.dot(onto) / onto.dot(onto));
    assert_eq!(v.project_onto(onto), expected);
}

// [num::Vector::project_onto.1]
#[test]
fn project_onto_axis_extracts_component() {
    // projecting (2,3) onto x-axis gives (2,0)
    let v = Vec2 {
        x: 2.0_f32,
        y: 3.0_f32,
    };
    let onto = Vec2 {
        x: 1.0_f32,
        y: 0.0_f32,
    };
    let result = v.project_onto(onto);
    assert_eq!(
        result,
        Vec2 {
            x: 2.0_f32,
            y: 0.0_f32
        }
    );
}

// [num::Vector::reject_from.1]
#[test]
fn reject_from_matches_formula() {
    let v = Vec2 {
        x: 2.0_f32,
        y: 3.0_f32,
    };
    let from = Vec2 {
        x: 1.0_f32,
        y: 0.0_f32,
    };
    let expected = v - v.project_onto(from);
    assert_eq!(v.reject_from(from), expected);
}

// [num::Vector::reject_from.1]
#[test]
fn reject_from_axis_extracts_perpendicular() {
    // rejecting (2,3) from x-axis gives (0,3)
    let v = Vec2 {
        x: 2.0_f32,
        y: 3.0_f32,
    };
    let from = Vec2 {
        x: 1.0_f32,
        y: 0.0_f32,
    };
    let result = v.reject_from(from);
    assert_eq!(
        result,
        Vec2 {
            x: 0.0_f32,
            y: 3.0_f32
        }
    );
}

// [num::Vector::angle_between.1]
#[test]
fn angle_between_matches_formula() {
    let a = Vec2 {
        x: 1.0_f32,
        y: 1.0_f32,
    };
    let b = Vec2 {
        x: 2.0_f32,
        y: 0.0_f32,
    };
    let cos_val = a.dot(b) / (a.length() * b.length());
    let expected = cos_val.clamp(-1.0_f32, 1.0_f32).acos();
    assert_eq!(a.angle_between(b), expected);
}

// [num::Vector::angle_between.1]
#[test]
fn angle_between_perpendicular_is_pi_over_2() {
    let a = Vec2 {
        x: 1.0_f32,
        y: 0.0_f32,
    };
    let b = Vec2 {
        x: 0.0_f32,
        y: 1.0_f32,
    };
    assert!(approx_eq(a.angle_between(b), std::f32::consts::FRAC_PI_2));
}

// [num::Vector::angle_between.1]
#[test]
fn angle_between_parallel_is_zero() {
    let a = Vec2 {
        x: 1.0_f32,
        y: 0.0_f32,
    };
    let b = Vec2 {
        x: 3.0_f32,
        y: 0.0_f32,
    };
    assert!(approx_eq(a.angle_between(b), 0.0_f32));
}

// [num.7]
#[test]
fn reflect_expression_order_f32() {
    // spec: self - normal * (2 * normal.dot(self))
    let v = Vec2 {
        x: 3.0_f32,
        y: -4.0_f32,
    };
    let n = Vec2 {
        x: 0.6_f32,
        y: 0.8_f32,
    };
    let dot = n.dot(v);
    assert_eq!(v.reflect(n), v - n * (2.0_f32 * dot));
}

// [num.7]
#[test]
fn refract_expression_k_nonneg_general_f32() {
    // spec: self * eta - normal * (eta * d + k.sqrt()), k = 1 - eta^2 * (1 - d^2)
    let v = Vec2 {
        x: 0.6_f32,
        y: -0.8_f32,
    };
    let n = Vec2 {
        x: 0.0_f32,
        y: 1.0_f32,
    };
    let eta = 0.75_f32;
    let d = n.dot(v);
    let k = 1.0_f32 - eta * eta * (1.0_f32 - d * d);
    assert!(k >= 0.0_f32, "precondition: k must be non-negative");
    assert_eq!(v.refract(n, eta), v * eta - n * (eta * d + k.sqrt()));
}

// [num.8]
#[test]
fn angle_between_within_transcendental_tolerance_f32() {
    // acos is transcendental; result must satisfy |r - p| <= 4*EPSILON*|p| [num::Float.7]
    // The non-transcendental inner expression must be exact [num.7].
    let a = Vec2 {
        x: 1.0_f32,
        y: 1.0_f32,
    };
    let b = Vec2 {
        x: 1.0_f32,
        y: 0.0_f32,
    };
    let inner = (a.dot(b) / (a.length() * b.length())).clamp(-1.0_f32, 1.0_f32);
    let p = inner.acos(); // primitive acos = reference
    let result = a.angle_between(b);
    assert!(
        (result - p).abs() <= 4.0_f32 * f32::EPSILON * p.abs(),
        "angle_between result {result} outside tolerance of {p}"
    );
}
