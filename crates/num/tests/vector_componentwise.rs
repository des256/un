use num::{Float, Scalar, Signed, Vec2, Vector};

// Checks Float.7 tolerance: |r - p| <= 4 * EPSILON * |p|.
// Also encodes Float.8 special cases (NaN, infinity, zero).
fn check_transcendental<T: Float>(r: T, p: T, name: &str) {
    if p.is_nan() {
        assert!(r.is_nan(), "{name}: expected NaN, got {r:?}");
        return;
    }
    if p.is_infinite() {
        assert_eq!(r, p, "{name}: expected {p:?}, got {r:?}");
        return;
    }
    let four = T::TWO + T::TWO;
    let tol = four * T::EPSILON * p.abs();
    let diff = (r - p).abs();
    assert!(
        diff <= tol,
        "{name}: |r-p|={diff:?} > 4*EPSILON*|p|={tol:?} (r={r:?}, p={p:?})"
    );
}

// [num::Vector.7]
#[test]
fn vec2_clamp_gl_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 3.0, y: 0.0 };
    let lo: Vec2<f32> = Vec2 { x: 1.0, y: 2.0 };
    let hi: Vec2<f32> = Vec2 { x: 5.0, y: 5.0 };
    let r = v.clamp_gl(lo, hi);
    assert_eq!(r.x, <f32 as Scalar>::clamp_gl(v.x, lo.x, hi.x));
    assert_eq!(r.y, <f32 as Scalar>::clamp_gl(v.y, lo.y, hi.y));
}

// [num::Vector.7]
#[test]
fn vec2_fract_gl_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 1.75, y: -2.25 };
    let r = v.fract_gl();
    assert_eq!(r.x, <f32 as Float>::fract_gl(v.x));
    assert_eq!(r.y, <f32 as Float>::fract_gl(v.y));
}

// [num::Vector.7]
#[test]
fn vec2_abs_componentwise() {
    let v: Vec2<f32> = Vec2 { x: -3.0, y: 2.0 };
    let r = v.abs();
    assert_eq!(r.x, f32::abs(v.x));
    assert_eq!(r.y, f32::abs(v.y));
}

// [num::Vector.7]
#[test]
fn vec2_abs_integer_componentwise() {
    let v: Vec2<i32> = Vec2 { x: -5, y: 3 };
    let r = v.abs();
    assert_eq!(r.x, i32::abs(v.x));
    assert_eq!(r.y, i32::abs(v.y));
}

// [num::Vector.7]
#[test]
fn vec2_sign_componentwise() {
    let v: Vec2<f32> = Vec2 { x: -3.0, y: 2.0 };
    let r = v.sign();
    assert_eq!(r.x, <f32 as Signed>::sign(v.x));
    assert_eq!(r.y, <f32 as Signed>::sign(v.y));
}

// [num::Vector.7]
#[test]
fn vec2_copysign_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 3.0, y: -2.0 };
    let other: Vec2<f32> = Vec2 { x: -1.0, y: 1.0 };
    let r = v.copysign(other);
    assert_eq!(r.x, f32::copysign(v.x, other.x));
    assert_eq!(r.y, f32::copysign(v.y, other.y));
}

// [num::Vector.7]
#[test]
fn vec2_step_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 0.3, y: 0.7 };
    let edge: Vec2<f32> = Vec2 { x: 0.5, y: 0.5 };
    let r = v.step(edge);
    assert_eq!(r.x, <f32 as Float>::step(v.x, edge.x));
    assert_eq!(r.y, <f32 as Float>::step(v.y, edge.y));
}

// [num::Vector.7]
#[test]
fn vec2_smoothstep_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 0.3, y: 0.7 };
    let lo: Vec2<f32> = Vec2 { x: 0.0, y: 0.0 };
    let hi: Vec2<f32> = Vec2 { x: 1.0, y: 1.0 };
    let r = v.smoothstep(lo, hi);
    assert_eq!(r.x, <f32 as Float>::smoothstep(v.x, lo.x, hi.x));
    assert_eq!(r.y, <f32 as Float>::smoothstep(v.y, lo.y, hi.y));
}

// [num::Vector.7]
#[test]
fn vec2_saturate_componentwise() {
    let v: Vec2<f32> = Vec2 { x: -0.5, y: 1.5 };
    let r = v.saturate();
    assert_eq!(r.x, <f32 as Float>::saturate(v.x));
    assert_eq!(r.y, <f32 as Float>::saturate(v.y));
}

// [num::Vector.7]
#[test]
fn vec2_floor_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 1.7, y: -1.3 };
    let r = v.floor();
    assert_eq!(r.x, f32::floor(v.x));
    assert_eq!(r.y, f32::floor(v.y));
}

// [num::Vector.7]
#[test]
fn vec2_ceil_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 1.2, y: -1.8 };
    let r = v.ceil();
    assert_eq!(r.x, f32::ceil(v.x));
    assert_eq!(r.y, f32::ceil(v.y));
}

// [num::Vector.7]
#[test]
fn vec2_round_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 1.6, y: 2.4 };
    let r = v.round();
    assert_eq!(r.x, f32::round(v.x));
    assert_eq!(r.y, f32::round(v.y));
}

// [num::Vector.7]
#[test]
fn vec2_round_even_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 1.7, y: 2.3 };
    let r = v.round_even();
    assert_eq!(r.x, <f32 as Float>::round_even(v.x));
    assert_eq!(r.y, <f32 as Float>::round_even(v.y));
}

// [num::Vector.7]
#[test]
fn vec2_trunc_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 1.9, y: -2.1 };
    let r = v.trunc();
    assert_eq!(r.x, f32::trunc(v.x));
    assert_eq!(r.y, f32::trunc(v.y));
}

// [num::Vector.7]
#[test]
fn vec2_fract_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 1.75, y: -2.25 };
    let r = v.fract();
    assert_eq!(r.x, <f32 as Float>::fract(v.x));
    assert_eq!(r.y, <f32 as Float>::fract(v.y));
}

// [num::Vector.7]
#[test]
fn vec2_modulo_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 5.0, y: 3.5 };
    let other: Vec2<f32> = Vec2 { x: 2.0, y: 1.5 };
    let r = v.modulo(other);
    assert_eq!(r.x, <f32 as Float>::modulo(v.x, other.x));
    assert_eq!(r.y, <f32 as Float>::modulo(v.y, other.y));
}

// [num::Vector.7]
// [num::Float.6]
#[test]
fn vec2_sqrt_componentwise_exact() {
    // sqrt is not transcendental: result must equal the primitive exactly (Float.6)
    let v: Vec2<f32> = Vec2 { x: 4.0, y: 9.0 };
    let r = v.sqrt();
    assert_eq!(r.x, f32::sqrt(v.x));
    assert_eq!(r.y, f32::sqrt(v.y));
    // irrational sqrt: also must be exact (not just within tolerance)
    let v2: Vec2<f32> = Vec2 { x: 2.0, y: 3.0 };
    let r2 = v2.sqrt();
    assert_eq!(r2.x, f32::sqrt(v2.x));
    assert_eq!(r2.y, f32::sqrt(v2.y));
}

// [num::Vector.7]
#[test]
fn vec2_inverse_sqrt_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 4.0, y: 9.0 };
    let r = v.inverse_sqrt();
    assert_eq!(r.x, <f32 as Float>::inverse_sqrt(v.x));
    assert_eq!(r.y, <f32 as Float>::inverse_sqrt(v.y));
}

// [num::Vector.7]
#[test]
fn vec2_recip_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 4.0, y: 2.0 };
    let r = v.recip();
    assert_eq!(r.x, f32::recip(v.x));
    assert_eq!(r.y, f32::recip(v.y));
}

// [num::Vector.7]
// [num::Float.7]
#[test]
fn vec2_powf_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 2.0, y: 3.0 };
    let exp: Vec2<f32> = Vec2 { x: 1.5, y: 0.7 };
    let r = v.powf(exp);
    check_transcendental(r.x, f32::powf(v.x, exp.x), "powf x");
    check_transcendental(r.y, f32::powf(v.y, exp.y), "powf y");
}

// [num::Vector.7]
// [num::Float.7]
#[test]
fn vec2_exp_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 1.0, y: 2.0 };
    let r = v.exp();
    check_transcendental(r.x, f32::exp(v.x), "exp x");
    check_transcendental(r.y, f32::exp(v.y), "exp y");
}

// [num::Vector.7]
// [num::Float.7]
#[test]
fn vec2_exp2_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 1.5, y: 2.5 };
    let r = v.exp2();
    check_transcendental(r.x, f32::exp2(v.x), "exp2 x");
    check_transcendental(r.y, f32::exp2(v.y), "exp2 y");
}

// [num::Vector.7]
// [num::Float.7]
#[test]
fn vec2_exp_m1_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 1.0, y: 0.5 };
    let r = v.exp_m1();
    check_transcendental(r.x, f32::exp_m1(v.x), "exp_m1 x");
    check_transcendental(r.y, f32::exp_m1(v.y), "exp_m1 y");
}

// [num::Vector.7]
// [num::Float.7]
#[test]
fn vec2_ln_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 2.0, y: 5.0 };
    let r = v.ln();
    check_transcendental(r.x, f32::ln(v.x), "ln x");
    check_transcendental(r.y, f32::ln(v.y), "ln y");
}

// [num::Vector.7]
// [num::Float.7]
#[test]
fn vec2_log2_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 3.0, y: 5.0 };
    let r = v.log2();
    check_transcendental(r.x, f32::log2(v.x), "log2 x");
    check_transcendental(r.y, f32::log2(v.y), "log2 y");
}

// [num::Vector.7]
// [num::Float.7]
#[test]
fn vec2_sin_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 0.5, y: 1.0 };
    let r = v.sin();
    check_transcendental(r.x, f32::sin(v.x), "sin x");
    check_transcendental(r.y, f32::sin(v.y), "sin y");
}

// [num::Vector.7]
// [num::Float.7]
#[test]
fn vec2_cos_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 0.5, y: 1.0 };
    let r = v.cos();
    check_transcendental(r.x, f32::cos(v.x), "cos x");
    check_transcendental(r.y, f32::cos(v.y), "cos y");
}

// [num::Vector.7]
// [num::Float.7]
#[test]
fn vec2_tan_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 0.5, y: 0.25 };
    let r = v.tan();
    check_transcendental(r.x, f32::tan(v.x), "tan x");
    check_transcendental(r.y, f32::tan(v.y), "tan y");
}

// [num::Vector.7]
// [num::Float.7]
#[test]
fn vec2_asin_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 0.5, y: -0.5 };
    let r = v.asin();
    check_transcendental(r.x, f32::asin(v.x), "asin x");
    check_transcendental(r.y, f32::asin(v.y), "asin y");
}

// [num::Vector.7]
// [num::Float.7]
#[test]
fn vec2_acos_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 0.5, y: -0.5 };
    let r = v.acos();
    check_transcendental(r.x, f32::acos(v.x), "acos x");
    check_transcendental(r.y, f32::acos(v.y), "acos y");
}

// [num::Vector.7]
// [num::Float.7]
#[test]
fn vec2_atan_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 0.5, y: 1.5 };
    let r = v.atan();
    check_transcendental(r.x, f32::atan(v.x), "atan x");
    check_transcendental(r.y, f32::atan(v.y), "atan y");
}

// [num::Vector.7]
// [num::Float.7]
#[test]
fn vec2_atan2_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 1.0, y: -1.0 };
    let other: Vec2<f32> = Vec2 { x: 2.0, y: 3.0 };
    let r = v.atan2(other);
    check_transcendental(r.x, f32::atan2(v.x, other.x), "atan2 x");
    check_transcendental(r.y, f32::atan2(v.y, other.y), "atan2 y");
}

// [num::Vector.7]
// [num::Float.7]
#[test]
fn vec2_sinh_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 0.5, y: 1.5 };
    let r = v.sinh();
    check_transcendental(r.x, f32::sinh(v.x), "sinh x");
    check_transcendental(r.y, f32::sinh(v.y), "sinh y");
}

// [num::Vector.7]
// [num::Float.7]
#[test]
fn vec2_cosh_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 0.5, y: 1.5 };
    let r = v.cosh();
    check_transcendental(r.x, f32::cosh(v.x), "cosh x");
    check_transcendental(r.y, f32::cosh(v.y), "cosh y");
}

// [num::Vector.7]
// [num::Float.7]
#[test]
fn vec2_tanh_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 0.5, y: 1.5 };
    let r = v.tanh();
    check_transcendental(r.x, f32::tanh(v.x), "tanh x");
    check_transcendental(r.y, f32::tanh(v.y), "tanh y");
}

// [num::Vector.7]
// [num::Float.7]
#[test]
fn vec2_asinh_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 0.5, y: 2.0 };
    let r = v.asinh();
    check_transcendental(r.x, f32::asinh(v.x), "asinh x");
    check_transcendental(r.y, f32::asinh(v.y), "asinh y");
}

// [num::Vector.7]
// [num::Float.7]
#[test]
fn vec2_acosh_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 1.5, y: 3.0 };
    let r = v.acosh();
    check_transcendental(r.x, f32::acosh(v.x), "acosh x");
    check_transcendental(r.y, f32::acosh(v.y), "acosh y");
}

// [num::Vector.7]
// [num::Float.7]
#[test]
fn vec2_atanh_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 0.5, y: -0.5 };
    let r = v.atanh();
    check_transcendental(r.x, f32::atanh(v.x), "atanh x");
    check_transcendental(r.y, f32::atanh(v.y), "atanh y");
}

// [num::Vector.7]
#[test]
fn vec2_to_radians_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 90.0, y: 180.0 };
    let r = v.to_radians();
    assert_eq!(r.x, f32::to_radians(v.x));
    assert_eq!(r.y, f32::to_radians(v.y));
}

// [num::Vector.7]
#[test]
fn vec2_to_degrees_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 1.0, y: 2.0 };
    let r = v.to_degrees();
    assert_eq!(r.x, f32::to_degrees(v.x));
    assert_eq!(r.y, f32::to_degrees(v.y));
}

// [num::Vector.7]
#[test]
fn vec2_mul_add_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 2.0, y: 3.0 };
    let a: Vec2<f32> = Vec2 { x: 4.0, y: 5.0 };
    let b: Vec2<f32> = Vec2 { x: 1.0, y: -1.0 };
    let r = v.mul_add(a, b);
    assert_eq!(r.x, f32::mul_add(v.x, a.x, b.x));
    assert_eq!(r.y, f32::mul_add(v.y, a.y, b.y));
}

// [num::Float.8]
#[test]
fn vec2_transcendental_nan_input_produces_nan() {
    // When primitive returns NaN, vector transcendental method must also return NaN.
    let nan_vec: Vec2<f32> = Vec2 {
        x: f32::NAN,
        y: f32::NAN,
    };
    let r = nan_vec.sin();
    assert!(r.x.is_nan(), "sin(NaN) x");
    assert!(r.y.is_nan(), "sin(NaN) y");

    let r = nan_vec.exp();
    assert!(r.x.is_nan(), "exp(NaN) x");
    assert!(r.y.is_nan(), "exp(NaN) y");

    let r = nan_vec.ln();
    assert!(r.x.is_nan(), "ln(NaN) x");
    assert!(r.y.is_nan(), "ln(NaN) y");
}

// [num::Float.8]
#[test]
fn vec2_transcendental_zero_output_matches_primitive() {
    // sin(0) = 0, etc.
    let zero_vec: Vec2<f32> = Vec2 { x: 0.0, y: 0.0 };
    let r = zero_vec.sin();
    check_transcendental(r.x, f32::sin(0.0), "sin(0) x");
    check_transcendental(r.y, f32::sin(0.0), "sin(0) y");

    let r = zero_vec.exp_m1();
    check_transcendental(r.x, f32::exp_m1(0.0), "exp_m1(0) x");
    check_transcendental(r.y, f32::exp_m1(0.0), "exp_m1(0) y");
}

// [num::Float.8]
#[test]
fn vec2_transcendental_infinity_output_matches_primitive() {
    // ln(0) = -inf, exp(+inf) = +inf
    let zero_vec: Vec2<f32> = Vec2 { x: 0.0, y: 0.0 };
    let r = zero_vec.ln();
    check_transcendental(r.x, f32::ln(0.0), "ln(0) x");
    check_transcendental(r.y, f32::ln(0.0), "ln(0) y");

    let inf_vec: Vec2<f32> = Vec2 {
        x: f32::INFINITY,
        y: f32::INFINITY,
    };
    let r = inf_vec.exp();
    check_transcendental(r.x, f32::exp(f32::INFINITY), "exp(+inf) x");
    check_transcendental(r.y, f32::exp(f32::INFINITY), "exp(+inf) y");
}

// [num::Vector::min.1]
#[test]
fn min_other_component_when_other_less() {
    let a: Vec2<i32> = Vec2 { x: 5, y: 3 };
    let b: Vec2<i32> = Vec2 { x: 2, y: 7 };
    assert_eq!(a.min(b), Vec2 { x: 2, y: 3 });
}

// [num::Vector::min.1]
#[test]
fn min_self_component_when_other_not_less() {
    let a: Vec2<i32> = Vec2 { x: 2, y: 1 };
    let b: Vec2<i32> = Vec2 { x: 5, y: 1 };
    assert_eq!(a.min(b), Vec2 { x: 2, y: 1 });
}

// [num::Vector::min.1]
#[test]
fn min_nan_self_returns_self() {
    let a: Vec2<f32> = Vec2 {
        x: f32::NAN,
        y: 3.0,
    };
    let b: Vec2<f32> = Vec2 {
        x: 5.0,
        y: f32::NAN,
    };
    let r = a.min(b);
    assert!(r.x.is_nan());
    assert_eq!(r.y, 3.0_f32);
}

// [num::Vector::max.1]
#[test]
fn max_other_component_when_self_less() {
    let a: Vec2<i32> = Vec2 { x: 2, y: 7 };
    let b: Vec2<i32> = Vec2 { x: 5, y: 3 };
    assert_eq!(a.max(b), Vec2 { x: 5, y: 7 });
}

// [num::Vector::max.1]
#[test]
fn max_self_component_when_self_not_less() {
    let a: Vec2<i32> = Vec2 { x: 5, y: 3 };
    let b: Vec2<i32> = Vec2 { x: 2, y: 3 };
    assert_eq!(a.max(b), Vec2 { x: 5, y: 3 });
}

// [num::Vector::max.1]
#[test]
fn max_nan_self_returns_self() {
    let a: Vec2<f32> = Vec2 {
        x: 5.0,
        y: f32::NAN,
    };
    let b: Vec2<f32> = Vec2 {
        x: f32::NAN,
        y: 3.0,
    };
    let r = a.max(b);
    assert_eq!(r.x, 5.0_f32);
    assert!(r.y.is_nan());
}

// [num::Vector::clamp.1]
#[test]
fn clamp_equals_clamp_gl_when_lo_le_hi() {
    let v: Vec2<i32> = Vec2 { x: 3, y: 7 };
    let lo: Vec2<i32> = Vec2 { x: 1, y: 5 };
    let hi: Vec2<i32> = Vec2 { x: 10, y: 10 };
    assert_eq!(v.clamp(lo, hi), v.clamp_gl(lo, hi));
}

// [num::Vector::clamp.1]
#[test]
fn clamp_equals_clamp_gl_when_lo_equals_hi() {
    let v: Vec2<i32> = Vec2 { x: 0, y: 100 };
    let lo: Vec2<i32> = Vec2 { x: 5, y: 5 };
    let hi: Vec2<i32> = Vec2 { x: 5, y: 5 };
    assert_eq!(v.clamp(lo, hi), v.clamp_gl(lo, hi));
}

// [num::Vector::clamp.2]
#[test]
#[should_panic]
fn clamp_panics_when_lo_x_greater_than_hi_x() {
    let v: Vec2<i32> = Vec2 { x: 3, y: 7 };
    let lo: Vec2<i32> = Vec2 { x: 6, y: 5 };
    let hi: Vec2<i32> = Vec2 { x: 5, y: 10 };
    let _ = v.clamp(lo, hi);
}

// [num::Vector::clamp.2]
#[test]
#[should_panic]
fn clamp_panics_when_lo_y_greater_than_hi_y() {
    let v: Vec2<i32> = Vec2 { x: 3, y: 7 };
    let lo: Vec2<i32> = Vec2 { x: 1, y: 11 };
    let hi: Vec2<i32> = Vec2 { x: 5, y: 10 };
    let _ = v.clamp(lo, hi);
}

// [num::Vector::mix.1]
#[test]
fn vec2_mix_uses_same_t_for_all_components() {
    let v: Vec2<f32> = Vec2 { x: 0.0, y: 1.0 };
    let w: Vec2<f32> = Vec2 { x: 1.0, y: 0.0 };
    let t = 0.25_f32;
    let r = v.mix(w, t);
    assert_eq!(r.x, <f32 as Float>::mix(v.x, w.x, t));
    assert_eq!(r.y, <f32 as Float>::mix(v.y, w.y, t));
}

// [num::Vector::mix.1]
#[test]
fn vec2_mix_t_zero_returns_self() {
    let v: Vec2<f32> = Vec2 { x: 2.0, y: 3.0 };
    let w: Vec2<f32> = Vec2 { x: 8.0, y: 9.0 };
    let r = v.mix(w, 0.0_f32);
    assert_eq!(r.x, <f32 as Float>::mix(v.x, w.x, 0.0));
    assert_eq!(r.y, <f32 as Float>::mix(v.y, w.y, 0.0));
}

// [num::Vector::is_nan.1]
#[test]
fn vec2_is_nan_per_component() {
    let v: Vec2<f32> = Vec2 {
        x: f32::NAN,
        y: 1.0,
    };
    let mask = v.is_nan();
    assert_eq!(mask.x, v.x.is_nan());
    assert_eq!(mask.y, v.y.is_nan());
}

// [num::Vector::is_nan.1]
#[test]
fn vec2_is_nan_all_finite() {
    let v: Vec2<f32> = Vec2 { x: 1.0, y: 2.0 };
    let mask = v.is_nan();
    assert_eq!(mask.x, v.x.is_nan());
    assert_eq!(mask.y, v.y.is_nan());
}

// [num::Vector::is_finite.1]
#[test]
fn vec2_is_finite_per_component() {
    let v: Vec2<f32> = Vec2 {
        x: 1.0,
        y: f32::INFINITY,
    };
    let mask = v.is_finite();
    assert_eq!(mask.x, v.x.is_finite());
    assert_eq!(mask.y, v.y.is_finite());
}

// [num::Vector::is_finite.1]
#[test]
fn vec2_is_finite_nan_component() {
    let v: Vec2<f32> = Vec2 {
        x: f32::NAN,
        y: 3.0,
    };
    let mask = v.is_finite();
    assert_eq!(mask.x, v.x.is_finite());
    assert_eq!(mask.y, v.y.is_finite());
}
