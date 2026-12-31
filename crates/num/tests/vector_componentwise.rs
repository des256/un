use num::{Float, Signed, Vec2, Vector};

// [num::Vector.7]
#[test]
fn vec2_min_componentwise() {
    let a: Vec2<f32> = Vec2 { x: 3.0, y: 1.0 };
    let b: Vec2<f32> = Vec2 { x: 1.0, y: 4.0 };
    let r = a.min(b);
    assert_eq!(r.x, f32::min(a.x, b.x));
    assert_eq!(r.y, f32::min(a.y, b.y));
}

// [num::Vector.7]
#[test]
fn vec2_max_componentwise() {
    let a: Vec2<f32> = Vec2 { x: 3.0, y: 1.0 };
    let b: Vec2<f32> = Vec2 { x: 1.0, y: 4.0 };
    let r = a.max(b);
    assert_eq!(r.x, f32::max(a.x, b.x));
    assert_eq!(r.y, f32::max(a.y, b.y));
}

// [num::Vector.7]
#[test]
fn vec2_clamp_componentwise() {
    let v: Vec2<f32> = Vec2 { x: -0.5, y: 1.5 };
    let lo: Vec2<f32> = Vec2 { x: 0.0, y: 0.0 };
    let hi: Vec2<f32> = Vec2 { x: 1.0, y: 1.0 };
    let r = v.clamp(lo, hi);
    assert_eq!(r.x, f32::clamp(v.x, lo.x, hi.x));
    assert_eq!(r.y, f32::clamp(v.y, lo.y, hi.y));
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
#[test]
fn vec2_sqrt_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 4.0, y: 9.0 };
    let r = v.sqrt();
    assert_eq!(r.x, f32::sqrt(v.x));
    assert_eq!(r.y, f32::sqrt(v.y));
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
#[test]
fn vec2_powf_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 2.0, y: 3.0 };
    let exp: Vec2<f32> = Vec2 { x: 3.0, y: 2.0 };
    let r = v.powf(exp);
    assert_eq!(r.x, f32::powf(v.x, exp.x));
    assert_eq!(r.y, f32::powf(v.y, exp.y));
}

// [num::Vector.7]
#[test]
fn vec2_exp_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 1.0, y: 2.0 };
    let r = v.exp();
    assert_eq!(r.x, f32::exp(v.x));
    assert_eq!(r.y, f32::exp(v.y));
}

// [num::Vector.7]
#[test]
fn vec2_exp2_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 2.0, y: 3.0 };
    let r = v.exp2();
    assert_eq!(r.x, f32::exp2(v.x));
    assert_eq!(r.y, f32::exp2(v.y));
}

// [num::Vector.7]
#[test]
fn vec2_exp_m1_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 1.0, y: 0.5 };
    let r = v.exp_m1();
    assert_eq!(r.x, f32::exp_m1(v.x));
    assert_eq!(r.y, f32::exp_m1(v.y));
}

// [num::Vector.7]
#[test]
fn vec2_ln_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 1.0, y: 2.0 };
    let r = v.ln();
    assert_eq!(r.x, f32::ln(v.x));
    assert_eq!(r.y, f32::ln(v.y));
}

// [num::Vector.7]
#[test]
fn vec2_log2_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 2.0, y: 4.0 };
    let r = v.log2();
    assert_eq!(r.x, f32::log2(v.x));
    assert_eq!(r.y, f32::log2(v.y));
}

// [num::Vector.7]
#[test]
fn vec2_sin_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 0.0, y: 1.0 };
    let r = v.sin();
    assert_eq!(r.x, f32::sin(v.x));
    assert_eq!(r.y, f32::sin(v.y));
}

// [num::Vector.7]
#[test]
fn vec2_cos_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 0.0, y: 1.0 };
    let r = v.cos();
    assert_eq!(r.x, f32::cos(v.x));
    assert_eq!(r.y, f32::cos(v.y));
}

// [num::Vector.7]
#[test]
fn vec2_tan_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 0.0, y: 0.5 };
    let r = v.tan();
    assert_eq!(r.x, f32::tan(v.x));
    assert_eq!(r.y, f32::tan(v.y));
}

// [num::Vector.7]
#[test]
fn vec2_asin_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 0.0, y: 0.5 };
    let r = v.asin();
    assert_eq!(r.x, f32::asin(v.x));
    assert_eq!(r.y, f32::asin(v.y));
}

// [num::Vector.7]
#[test]
fn vec2_acos_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 0.0, y: 0.5 };
    let r = v.acos();
    assert_eq!(r.x, f32::acos(v.x));
    assert_eq!(r.y, f32::acos(v.y));
}

// [num::Vector.7]
#[test]
fn vec2_atan_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 0.0, y: 1.0 };
    let r = v.atan();
    assert_eq!(r.x, f32::atan(v.x));
    assert_eq!(r.y, f32::atan(v.y));
}

// [num::Vector.7]
#[test]
fn vec2_atan2_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 1.0, y: -1.0 };
    let other: Vec2<f32> = Vec2 { x: 1.0, y: 1.0 };
    let r = v.atan2(other);
    assert_eq!(r.x, f32::atan2(v.x, other.x));
    assert_eq!(r.y, f32::atan2(v.y, other.y));
}

// [num::Vector.7]
#[test]
fn vec2_sinh_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 0.0, y: 1.0 };
    let r = v.sinh();
    assert_eq!(r.x, f32::sinh(v.x));
    assert_eq!(r.y, f32::sinh(v.y));
}

// [num::Vector.7]
#[test]
fn vec2_cosh_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 0.0, y: 1.0 };
    let r = v.cosh();
    assert_eq!(r.x, f32::cosh(v.x));
    assert_eq!(r.y, f32::cosh(v.y));
}

// [num::Vector.7]
#[test]
fn vec2_tanh_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 0.0, y: 1.0 };
    let r = v.tanh();
    assert_eq!(r.x, f32::tanh(v.x));
    assert_eq!(r.y, f32::tanh(v.y));
}

// [num::Vector.7]
#[test]
fn vec2_asinh_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 0.0, y: 1.0 };
    let r = v.asinh();
    assert_eq!(r.x, f32::asinh(v.x));
    assert_eq!(r.y, f32::asinh(v.y));
}

// [num::Vector.7]
#[test]
fn vec2_acosh_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 1.0, y: 2.0 };
    let r = v.acosh();
    assert_eq!(r.x, f32::acosh(v.x));
    assert_eq!(r.y, f32::acosh(v.y));
}

// [num::Vector.7]
#[test]
fn vec2_atanh_componentwise() {
    let v: Vec2<f32> = Vec2 { x: 0.0, y: 0.5 };
    let r = v.atanh();
    assert_eq!(r.x, f32::atanh(v.x));
    assert_eq!(r.y, f32::atanh(v.y));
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
