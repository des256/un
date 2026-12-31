use num::Float;

fn assert_float<T: Float>() {}

// [num::Float.1]
#[test]
fn f32_and_f64_implement_float() {
    assert_float::<f32>();
    assert_float::<f64>();
}

// [num::Float::Bits.1]
#[test]
fn bits_is_u32_for_f32() {
    // annotation compiles only if <f32 as Float>::Bits == u32
    let bits: u32 = <f32 as Float>::to_bits(1.5_f32);
    assert_eq!(bits, 1.5_f32.to_bits());
}

#[test]
fn bits_is_u64_for_f64() {
    // annotation compiles only if <f64 as Float>::Bits == u64
    let bits: u64 = <f64 as Float>::to_bits(1.5_f64);
    assert_eq!(bits, 1.5_f64.to_bits());
}

// [num::Float::HALF.1]
#[test]
fn half_is_zero_point_five() {
    assert_eq!(<f32 as Float>::HALF, 0.5_f32);
    assert_eq!(<f64 as Float>::HALF, 0.5_f64);
}

// [num::Float.2]
#[test]
fn constants_match_std_f32() {
    assert_eq!(<f32 as Float>::EPSILON, f32::EPSILON);
    assert_eq!(<f32 as Float>::MIN_POSITIVE, f32::MIN_POSITIVE);
    assert_eq!(<f32 as Float>::INFINITY, f32::INFINITY);
    assert_eq!(<f32 as Float>::NEG_INFINITY, f32::NEG_INFINITY);
    assert!(f32::is_nan(<f32 as Float>::NAN)); // NaN != NaN, use primitive is_nan
    assert_eq!(<f32 as Float>::PI, std::f32::consts::PI);
    assert_eq!(<f32 as Float>::TAU, std::f32::consts::TAU);
    assert_eq!(<f32 as Float>::E, std::f32::consts::E);
    assert_eq!(<f32 as Float>::SQRT_2, std::f32::consts::SQRT_2);
    assert_eq!(<f32 as Float>::LN_2, std::f32::consts::LN_2);
    assert_eq!(<f32 as Float>::LN_10, std::f32::consts::LN_10);
    assert_eq!(<f32 as Float>::FRAC_PI_2, std::f32::consts::FRAC_PI_2);
    assert_eq!(<f32 as Float>::FRAC_1_PI, std::f32::consts::FRAC_1_PI);
    assert_eq!(
        <f32 as Float>::FRAC_1_SQRT_2,
        std::f32::consts::FRAC_1_SQRT_2
    );
}

#[test]
fn constants_match_std_f64() {
    assert_eq!(<f64 as Float>::EPSILON, f64::EPSILON);
    assert_eq!(<f64 as Float>::MIN_POSITIVE, f64::MIN_POSITIVE);
    assert_eq!(<f64 as Float>::INFINITY, f64::INFINITY);
    assert_eq!(<f64 as Float>::NEG_INFINITY, f64::NEG_INFINITY);
    assert!(f64::is_nan(<f64 as Float>::NAN));
    assert_eq!(<f64 as Float>::PI, std::f64::consts::PI);
    assert_eq!(<f64 as Float>::TAU, std::f64::consts::TAU);
    assert_eq!(<f64 as Float>::E, std::f64::consts::E);
    assert_eq!(<f64 as Float>::SQRT_2, std::f64::consts::SQRT_2);
    assert_eq!(<f64 as Float>::LN_2, std::f64::consts::LN_2);
    assert_eq!(<f64 as Float>::LN_10, std::f64::consts::LN_10);
    assert_eq!(<f64 as Float>::FRAC_PI_2, std::f64::consts::FRAC_PI_2);
    assert_eq!(<f64 as Float>::FRAC_1_PI, std::f64::consts::FRAC_1_PI);
    assert_eq!(
        <f64 as Float>::FRAC_1_SQRT_2,
        std::f64::consts::FRAC_1_SQRT_2
    );
}

// [num::Float.3]
#[test]
fn is_nan_matches_primitive_f32() {
    assert_eq!(Float::is_nan(f32::NAN), f32::NAN.is_nan());
    assert_eq!(Float::is_nan(1.0_f32), 1.0_f32.is_nan());
    assert_eq!(Float::is_nan(f32::INFINITY), f32::INFINITY.is_nan());
}

#[test]
fn is_nan_matches_primitive_f64() {
    assert_eq!(Float::is_nan(f64::NAN), f64::NAN.is_nan());
    assert_eq!(Float::is_nan(1.0_f64), 1.0_f64.is_nan());
    assert_eq!(Float::is_nan(f64::INFINITY), f64::INFINITY.is_nan());
}

#[test]
fn is_infinite_matches_primitive_f32() {
    assert_eq!(
        Float::is_infinite(f32::INFINITY),
        f32::INFINITY.is_infinite()
    );
    assert_eq!(
        Float::is_infinite(f32::NEG_INFINITY),
        f32::NEG_INFINITY.is_infinite()
    );
    assert_eq!(Float::is_infinite(1.0_f32), 1.0_f32.is_infinite());
    assert_eq!(Float::is_infinite(f32::NAN), f32::NAN.is_infinite());
}

#[test]
fn is_infinite_matches_primitive_f64() {
    assert_eq!(
        Float::is_infinite(f64::INFINITY),
        f64::INFINITY.is_infinite()
    );
    assert_eq!(
        Float::is_infinite(f64::NEG_INFINITY),
        f64::NEG_INFINITY.is_infinite()
    );
    assert_eq!(Float::is_infinite(1.0_f64), 1.0_f64.is_infinite());
    assert_eq!(Float::is_infinite(f64::NAN), f64::NAN.is_infinite());
}

#[test]
fn is_finite_matches_primitive_f32() {
    assert_eq!(Float::is_finite(1.0_f32), 1.0_f32.is_finite());
    assert_eq!(Float::is_finite(f32::INFINITY), f32::INFINITY.is_finite());
    assert_eq!(
        Float::is_finite(f32::NEG_INFINITY),
        f32::NEG_INFINITY.is_finite()
    );
    assert_eq!(Float::is_finite(f32::NAN), f32::NAN.is_finite());
    assert_eq!(Float::is_finite(0.0_f32), 0.0_f32.is_finite());
}

#[test]
fn is_finite_matches_primitive_f64() {
    assert_eq!(Float::is_finite(1.0_f64), 1.0_f64.is_finite());
    assert_eq!(Float::is_finite(f64::INFINITY), f64::INFINITY.is_finite());
    assert_eq!(Float::is_finite(f64::NAN), f64::NAN.is_finite());
}

#[test]
fn to_bits_matches_primitive_f32() {
    for v in [
        0.0_f32,
        1.0,
        -1.0,
        0.5,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::MIN_POSITIVE,
    ] {
        assert_eq!(Float::to_bits(v), v.to_bits(), "to_bits({v})");
    }
}

#[test]
fn to_bits_matches_primitive_f64() {
    for v in [0.0_f64, 1.0, -1.0, 0.5, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(Float::to_bits(v), v.to_bits(), "to_bits({v})");
    }
}

#[test]
fn from_bits_matches_primitive_f32() {
    for bits in [
        0_u32,
        1.5_f32.to_bits(),
        (-1.0_f32).to_bits(),
        f32::INFINITY.to_bits(),
    ] {
        assert_eq!(
            <f32 as Float>::from_bits(bits),
            f32::from_bits(bits),
            "from_bits({bits})"
        );
    }
    assert!(f32::is_nan(<f32 as Float>::from_bits(f32::NAN.to_bits())));
}

#[test]
fn from_bits_matches_primitive_f64() {
    for bits in [
        0_u64,
        1.5_f64.to_bits(),
        (-1.0_f64).to_bits(),
        f64::INFINITY.to_bits(),
    ] {
        assert_eq!(
            <f64 as Float>::from_bits(bits),
            f64::from_bits(bits),
            "from_bits({bits})"
        );
    }
    assert!(f64::is_nan(<f64 as Float>::from_bits(f64::NAN.to_bits())));
}

#[test]
fn total_cmp_matches_primitive_f32() {
    let pairs: &[(f32, f32)] = &[
        (1.0, 2.0),
        (2.0, 1.0),
        (1.0, 1.0),
        (f32::NEG_INFINITY, f32::INFINITY),
        (0.0, -0.0),
    ];
    for &(a, b) in pairs {
        assert_eq!(
            Float::total_cmp(&a, &b),
            a.total_cmp(&b),
            "total_cmp({a}, {b})"
        );
    }
    let nan = f32::NAN;
    let inf = f32::INFINITY;
    assert_eq!(Float::total_cmp(&nan, &nan), nan.total_cmp(&nan));
    assert_eq!(Float::total_cmp(&nan, &inf), nan.total_cmp(&inf));
}

#[test]
fn total_cmp_matches_primitive_f64() {
    let pairs: &[(f64, f64)] = &[(1.0, 2.0), (2.0, 1.0), (1.0, 1.0)];
    for &(a, b) in pairs {
        assert_eq!(Float::total_cmp(&a, &b), a.total_cmp(&b));
    }
    let nan = f64::NAN;
    assert_eq!(Float::total_cmp(&nan, &nan), nan.total_cmp(&nan));
    assert_eq!(
        Float::total_cmp(&nan, &f64::INFINITY),
        nan.total_cmp(&f64::INFINITY)
    );
}

#[test]
fn floor_matches_primitive_f32() {
    for v in [0.0_f32, 1.5, -1.5, 2.9, -2.1, 1.0, -1.0] {
        assert_eq!(Float::floor(v), v.floor(), "floor({v})");
    }
}

#[test]
fn floor_matches_primitive_f64() {
    for v in [0.0_f64, 1.5, -1.5, 2.9, -2.1] {
        assert_eq!(Float::floor(v), v.floor(), "floor({v})");
    }
}

#[test]
fn ceil_matches_primitive_f32() {
    for v in [0.0_f32, 1.5, -1.5, 2.1, -2.9] {
        assert_eq!(Float::ceil(v), v.ceil(), "ceil({v})");
    }
}

#[test]
fn ceil_matches_primitive_f64() {
    for v in [0.0_f64, 1.5, -1.5, 2.1, -2.9] {
        assert_eq!(Float::ceil(v), v.ceil(), "ceil({v})");
    }
}

#[test]
fn round_matches_primitive_f32() {
    for v in [0.0_f32, 0.5, 1.5, -0.5, -1.5, 2.4, -2.4] {
        assert_eq!(Float::round(v), v.round(), "round({v})");
    }
}

#[test]
fn round_matches_primitive_f64() {
    for v in [0.0_f64, 0.5, 1.5, -0.5, -1.5, 2.4, -2.4] {
        assert_eq!(Float::round(v), v.round(), "round({v})");
    }
}

#[test]
fn trunc_matches_primitive_f32() {
    for v in [0.0_f32, 1.9, -1.9, 2.5, -2.5] {
        assert_eq!(Float::trunc(v), v.trunc(), "trunc({v})");
    }
}

#[test]
fn trunc_matches_primitive_f64() {
    for v in [0.0_f64, 1.9, -1.9, 2.5, -2.5] {
        assert_eq!(Float::trunc(v), v.trunc(), "trunc({v})");
    }
}

#[test]
fn sqrt_matches_primitive_f32() {
    for v in [0.0_f32, 1.0, 4.0, 9.0, 2.0, 0.5] {
        assert_eq!(Float::sqrt(v), v.sqrt(), "sqrt({v})");
    }
}

#[test]
fn sqrt_matches_primitive_f64() {
    for v in [0.0_f64, 1.0, 4.0, 9.0, 2.0] {
        assert_eq!(Float::sqrt(v), v.sqrt(), "sqrt({v})");
    }
}

#[test]
fn cbrt_matches_primitive_f32() {
    for v in [0.0_f32, 1.0, 8.0, -8.0, 27.0] {
        assert_eq!(Float::cbrt(v), v.cbrt(), "cbrt({v})");
    }
}

#[test]
fn cbrt_matches_primitive_f64() {
    for v in [0.0_f64, 1.0, 8.0, -8.0, 27.0] {
        assert_eq!(Float::cbrt(v), v.cbrt(), "cbrt({v})");
    }
}

#[test]
fn recip_matches_primitive_f32() {
    for v in [1.0_f32, 2.0, 0.5, -1.0, -4.0] {
        assert_eq!(Float::recip(v), v.recip(), "recip({v})");
    }
}

#[test]
fn recip_matches_primitive_f64() {
    for v in [1.0_f64, 2.0, 0.5, -1.0, -4.0] {
        assert_eq!(Float::recip(v), v.recip(), "recip({v})");
    }
}

#[test]
fn powf_matches_primitive_f32() {
    let cases: &[(f32, f32)] = &[
        (2.0, 3.0),
        (3.0, 0.5),
        (1.0, 100.0),
        (4.0, 0.5),
        (2.0, -1.0),
    ];
    for &(base, exp) in cases {
        assert_eq!(
            Float::powf(base, exp),
            base.powf(exp),
            "powf({base}, {exp})"
        );
    }
}

#[test]
fn powf_matches_primitive_f64() {
    let cases: &[(f64, f64)] = &[(2.0, 3.0), (3.0, 0.5), (1.0, 100.0), (4.0, 0.5)];
    for &(base, exp) in cases {
        assert_eq!(
            Float::powf(base, exp),
            base.powf(exp),
            "powf({base}, {exp})"
        );
    }
}

#[test]
fn exp_matches_primitive_f32() {
    for v in [0.0_f32, 1.0, -1.0, 2.0, -2.0] {
        assert_eq!(Float::exp(v), v.exp(), "exp({v})");
    }
}

#[test]
fn exp_matches_primitive_f64() {
    for v in [0.0_f64, 1.0, -1.0, 2.0] {
        assert_eq!(Float::exp(v), v.exp(), "exp({v})");
    }
}

#[test]
fn exp2_matches_primitive_f32() {
    for v in [0.0_f32, 1.0, 2.0, -1.0, 10.0] {
        assert_eq!(Float::exp2(v), v.exp2(), "exp2({v})");
    }
}

#[test]
fn exp2_matches_primitive_f64() {
    for v in [0.0_f64, 1.0, 2.0, -1.0] {
        assert_eq!(Float::exp2(v), v.exp2(), "exp2({v})");
    }
}

#[test]
fn exp_m1_matches_primitive_f32() {
    for v in [0.0_f32, 1.0, -1.0, 0.5] {
        assert_eq!(Float::exp_m1(v), v.exp_m1(), "exp_m1({v})");
    }
}

#[test]
fn exp_m1_matches_primitive_f64() {
    for v in [0.0_f64, 1.0, -1.0, 0.5] {
        assert_eq!(Float::exp_m1(v), v.exp_m1(), "exp_m1({v})");
    }
}

#[test]
fn ln_matches_primitive_f32() {
    for v in [1.0_f32, std::f32::consts::E, 2.0, 10.0] {
        assert_eq!(Float::ln(v), v.ln(), "ln({v})");
    }
}

#[test]
fn ln_matches_primitive_f64() {
    for v in [1.0_f64, std::f64::consts::E, 2.0, 10.0] {
        assert_eq!(Float::ln(v), v.ln(), "ln({v})");
    }
}

#[test]
fn log2_matches_primitive_f32() {
    for v in [1.0_f32, 2.0, 4.0, 8.0, 0.5] {
        assert_eq!(Float::log2(v), v.log2(), "log2({v})");
    }
}

#[test]
fn log2_matches_primitive_f64() {
    for v in [1.0_f64, 2.0, 4.0, 8.0] {
        assert_eq!(Float::log2(v), v.log2(), "log2({v})");
    }
}

#[test]
fn log10_matches_primitive_f32() {
    for v in [1.0_f32, 10.0, 100.0, 0.1] {
        assert_eq!(Float::log10(v), v.log10(), "log10({v})");
    }
}

#[test]
fn log10_matches_primitive_f64() {
    for v in [1.0_f64, 10.0, 100.0] {
        assert_eq!(Float::log10(v), v.log10(), "log10({v})");
    }
}

#[test]
fn ln_1p_matches_primitive_f32() {
    for v in [0.0_f32, 1.0, -0.5, 9.0] {
        assert_eq!(Float::ln_1p(v), v.ln_1p(), "ln_1p({v})");
    }
}

#[test]
fn ln_1p_matches_primitive_f64() {
    for v in [0.0_f64, 1.0, -0.5, 9.0] {
        assert_eq!(Float::ln_1p(v), v.ln_1p(), "ln_1p({v})");
    }
}

#[test]
fn sin_matches_primitive_f32() {
    for v in [
        0.0_f32,
        std::f32::consts::FRAC_PI_2,
        std::f32::consts::PI,
        1.0,
        -1.0,
    ] {
        assert_eq!(Float::sin(v), v.sin(), "sin({v})");
    }
}

#[test]
fn sin_matches_primitive_f64() {
    for v in [
        0.0_f64,
        std::f64::consts::FRAC_PI_2,
        std::f64::consts::PI,
        1.0,
    ] {
        assert_eq!(Float::sin(v), v.sin(), "sin({v})");
    }
}

#[test]
fn cos_matches_primitive_f32() {
    for v in [
        0.0_f32,
        std::f32::consts::FRAC_PI_2,
        std::f32::consts::PI,
        1.0,
    ] {
        assert_eq!(Float::cos(v), v.cos(), "cos({v})");
    }
}

#[test]
fn cos_matches_primitive_f64() {
    for v in [
        0.0_f64,
        std::f64::consts::FRAC_PI_2,
        std::f64::consts::PI,
        1.0,
    ] {
        assert_eq!(Float::cos(v), v.cos(), "cos({v})");
    }
}

#[test]
fn tan_matches_primitive_f32() {
    for v in [0.0_f32, 1.0, -1.0, std::f32::consts::PI / 4.0] {
        assert_eq!(Float::tan(v), v.tan(), "tan({v})");
    }
}

#[test]
fn tan_matches_primitive_f64() {
    for v in [0.0_f64, 1.0, -1.0, std::f64::consts::PI / 4.0] {
        assert_eq!(Float::tan(v), v.tan(), "tan({v})");
    }
}

#[test]
fn asin_matches_primitive_f32() {
    for v in [0.0_f32, 1.0, -1.0, 0.5] {
        assert_eq!(Float::asin(v), v.asin(), "asin({v})");
    }
}

#[test]
fn asin_matches_primitive_f64() {
    for v in [0.0_f64, 1.0, -1.0, 0.5] {
        assert_eq!(Float::asin(v), v.asin(), "asin({v})");
    }
}

#[test]
fn acos_matches_primitive_f32() {
    for v in [1.0_f32, -1.0, 0.0, 0.5] {
        assert_eq!(Float::acos(v), v.acos(), "acos({v})");
    }
}

#[test]
fn acos_matches_primitive_f64() {
    for v in [1.0_f64, -1.0, 0.0, 0.5] {
        assert_eq!(Float::acos(v), v.acos(), "acos({v})");
    }
}

#[test]
fn atan_matches_primitive_f32() {
    for v in [0.0_f32, 1.0, -1.0, 100.0] {
        assert_eq!(Float::atan(v), v.atan(), "atan({v})");
    }
}

#[test]
fn atan_matches_primitive_f64() {
    for v in [0.0_f64, 1.0, -1.0, 100.0] {
        assert_eq!(Float::atan(v), v.atan(), "atan({v})");
    }
}

#[test]
fn atan2_matches_primitive_f32() {
    let cases: &[(f32, f32)] = &[(1.0, 1.0), (1.0, 0.0), (0.0, 1.0), (-1.0, 1.0), (0.0, -1.0)];
    for &(y, x) in cases {
        assert_eq!(Float::atan2(y, x), y.atan2(x), "atan2({y}, {x})");
    }
}

#[test]
fn atan2_matches_primitive_f64() {
    let cases: &[(f64, f64)] = &[(1.0, 1.0), (1.0, 0.0), (0.0, 1.0), (-1.0, 1.0)];
    for &(y, x) in cases {
        assert_eq!(Float::atan2(y, x), y.atan2(x), "atan2({y}, {x})");
    }
}

#[test]
fn sin_cos_matches_primitive_f32() {
    for v in [
        0.0_f32,
        1.0,
        std::f32::consts::FRAC_PI_2,
        std::f32::consts::PI,
    ] {
        let (s, c) = Float::sin_cos(v);
        let (ps, pc) = v.sin_cos();
        assert_eq!(s, ps, "sin of sin_cos({v})");
        assert_eq!(c, pc, "cos of sin_cos({v})");
    }
}

#[test]
fn sin_cos_matches_primitive_f64() {
    for v in [0.0_f64, 1.0, std::f64::consts::FRAC_PI_2] {
        let (s, c) = Float::sin_cos(v);
        let (ps, pc) = v.sin_cos();
        assert_eq!(s, ps, "sin of sin_cos({v})");
        assert_eq!(c, pc, "cos of sin_cos({v})");
    }
}

#[test]
fn sinh_matches_primitive_f32() {
    for v in [0.0_f32, 1.0, -1.0, 2.0] {
        assert_eq!(Float::sinh(v), v.sinh(), "sinh({v})");
    }
}

#[test]
fn sinh_matches_primitive_f64() {
    for v in [0.0_f64, 1.0, -1.0, 2.0] {
        assert_eq!(Float::sinh(v), v.sinh(), "sinh({v})");
    }
}

#[test]
fn cosh_matches_primitive_f32() {
    for v in [0.0_f32, 1.0, -1.0, 2.0] {
        assert_eq!(Float::cosh(v), v.cosh(), "cosh({v})");
    }
}

#[test]
fn cosh_matches_primitive_f64() {
    for v in [0.0_f64, 1.0, -1.0, 2.0] {
        assert_eq!(Float::cosh(v), v.cosh(), "cosh({v})");
    }
}

#[test]
fn tanh_matches_primitive_f32() {
    for v in [0.0_f32, 1.0, -1.0, 10.0] {
        assert_eq!(Float::tanh(v), v.tanh(), "tanh({v})");
    }
}

#[test]
fn tanh_matches_primitive_f64() {
    for v in [0.0_f64, 1.0, -1.0, 10.0] {
        assert_eq!(Float::tanh(v), v.tanh(), "tanh({v})");
    }
}

#[test]
fn asinh_matches_primitive_f32() {
    for v in [0.0_f32, 1.0, -1.0, 10.0] {
        assert_eq!(Float::asinh(v), v.asinh(), "asinh({v})");
    }
}

#[test]
fn asinh_matches_primitive_f64() {
    for v in [0.0_f64, 1.0, -1.0, 10.0] {
        assert_eq!(Float::asinh(v), v.asinh(), "asinh({v})");
    }
}

#[test]
fn acosh_matches_primitive_f32() {
    for v in [1.0_f32, 2.0, 10.0] {
        assert_eq!(Float::acosh(v), v.acosh(), "acosh({v})");
    }
}

#[test]
fn acosh_matches_primitive_f64() {
    for v in [1.0_f64, 2.0, 10.0] {
        assert_eq!(Float::acosh(v), v.acosh(), "acosh({v})");
    }
}

#[test]
fn atanh_matches_primitive_f32() {
    for v in [0.0_f32, 0.5, -0.5, 0.9] {
        assert_eq!(Float::atanh(v), v.atanh(), "atanh({v})");
    }
}

#[test]
fn atanh_matches_primitive_f64() {
    for v in [0.0_f64, 0.5, -0.5, 0.9] {
        assert_eq!(Float::atanh(v), v.atanh(), "atanh({v})");
    }
}

#[test]
fn to_radians_matches_primitive_f32() {
    for v in [0.0_f32, 90.0, 180.0, 360.0, -90.0, 45.0] {
        assert_eq!(Float::to_radians(v), v.to_radians(), "to_radians({v})");
    }
}

#[test]
fn to_radians_matches_primitive_f64() {
    for v in [0.0_f64, 90.0, 180.0, 360.0, -90.0] {
        assert_eq!(Float::to_radians(v), v.to_radians(), "to_radians({v})");
    }
}

#[test]
fn to_degrees_matches_primitive_f32() {
    for v in [
        0.0_f32,
        std::f32::consts::FRAC_PI_2,
        std::f32::consts::PI,
        std::f32::consts::TAU,
    ] {
        assert_eq!(Float::to_degrees(v), v.to_degrees(), "to_degrees({v})");
    }
}

#[test]
fn to_degrees_matches_primitive_f64() {
    for v in [0.0_f64, std::f64::consts::FRAC_PI_2, std::f64::consts::PI] {
        assert_eq!(Float::to_degrees(v), v.to_degrees(), "to_degrees({v})");
    }
}

#[test]
fn mul_add_matches_primitive_f32() {
    let cases: &[(f32, f32, f32)] = &[
        (2.0, 3.0, 4.0),
        (1.0, 1.0, 1.0),
        (-1.0, 2.0, 0.5),
        (0.0, 100.0, 7.0),
    ];
    for &(x, a, b) in cases {
        assert_eq!(
            Float::mul_add(x, a, b),
            x.mul_add(a, b),
            "mul_add({x}, {a}, {b})"
        );
    }
}

#[test]
fn mul_add_matches_primitive_f64() {
    let cases: &[(f64, f64, f64)] = &[(2.0, 3.0, 4.0), (1.0, 1.0, 1.0), (-1.0, 2.0, 0.5)];
    for &(x, a, b) in cases {
        assert_eq!(
            Float::mul_add(x, a, b),
            x.mul_add(a, b),
            "mul_add({x}, {a}, {b})"
        );
    }
}

#[test]
fn hypot_matches_primitive_f32() {
    let cases: &[(f32, f32)] = &[(3.0, 4.0), (1.0, 1.0), (0.0, 5.0), (5.0, 0.0)];
    for &(a, b) in cases {
        assert_eq!(Float::hypot(a, b), a.hypot(b), "hypot({a}, {b})");
    }
}

#[test]
fn hypot_matches_primitive_f64() {
    let cases: &[(f64, f64)] = &[(3.0, 4.0), (1.0, 1.0), (0.0, 5.0)];
    for &(a, b) in cases {
        assert_eq!(Float::hypot(a, b), a.hypot(b), "hypot({a}, {b})");
    }
}

// [num::Float.3] - min, max, clamp, fract (newly added methods)
#[test]
fn min_matches_primitive_f32() {
    let cases: &[(f32, f32)] = &[
        (1.0, 2.0),
        (2.0, 1.0),
        (-1.0, 1.0),
        (f32::NEG_INFINITY, f32::INFINITY),
        (0.0, -0.0),
    ];
    for &(a, b) in cases {
        assert_eq!(Float::min(a, b), a.min(b), "min({a}, {b})");
    }
    // NaN propagation matches primitive
    let r = Float::min(f32::NAN, 1.0_f32);
    let e = f32::NAN.min(1.0_f32);
    assert_eq!(r.is_nan(), e.is_nan());
    if !r.is_nan() {
        assert_eq!(r, e);
    }
    let r = Float::min(1.0_f32, f32::NAN);
    let e = 1.0_f32.min(f32::NAN);
    assert_eq!(r.is_nan(), e.is_nan());
    if !r.is_nan() {
        assert_eq!(r, e);
    }
}

#[test]
fn min_matches_primitive_f64() {
    let cases: &[(f64, f64)] = &[(1.0, 2.0), (2.0, 1.0), (-1.0, 1.0), (-5.0, -3.0)];
    for &(a, b) in cases {
        assert_eq!(Float::min(a, b), a.min(b), "min({a}, {b})");
    }
}

#[test]
fn max_matches_primitive_f32() {
    let cases: &[(f32, f32)] = &[
        (1.0, 2.0),
        (2.0, 1.0),
        (-1.0, 1.0),
        (f32::NEG_INFINITY, f32::INFINITY),
        (0.0, -0.0),
    ];
    for &(a, b) in cases {
        assert_eq!(Float::max(a, b), a.max(b), "max({a}, {b})");
    }
    let r = Float::max(f32::NAN, 1.0_f32);
    let e = f32::NAN.max(1.0_f32);
    assert_eq!(r.is_nan(), e.is_nan());
    if !r.is_nan() {
        assert_eq!(r, e);
    }
    let r = Float::max(1.0_f32, f32::NAN);
    let e = 1.0_f32.max(f32::NAN);
    assert_eq!(r.is_nan(), e.is_nan());
    if !r.is_nan() {
        assert_eq!(r, e);
    }
}

#[test]
fn max_matches_primitive_f64() {
    let cases: &[(f64, f64)] = &[(1.0, 2.0), (2.0, 1.0), (-1.0, 1.0), (-5.0, -3.0)];
    for &(a, b) in cases {
        assert_eq!(Float::max(a, b), a.max(b), "max({a}, {b})");
    }
}

#[test]
fn clamp_matches_primitive_f32() {
    let cases: &[(f32, f32, f32)] = &[
        (5.0, 0.0, 10.0),
        (-5.0, 0.0, 10.0),
        (15.0, 0.0, 10.0),
        (0.0, 0.0, 10.0),
        (10.0, 0.0, 10.0),
    ];
    for &(v, lo, hi) in cases {
        assert_eq!(
            Float::clamp(v, lo, hi),
            v.clamp(lo, hi),
            "clamp({v}, {lo}, {hi})"
        );
    }
}

#[test]
fn clamp_matches_primitive_f64() {
    let cases: &[(f64, f64, f64)] = &[(5.0, 0.0, 10.0), (-5.0, 0.0, 10.0), (15.0, 0.0, 10.0)];
    for &(v, lo, hi) in cases {
        assert_eq!(
            Float::clamp(v, lo, hi),
            v.clamp(lo, hi),
            "clamp({v}, {lo}, {hi})"
        );
    }
}

#[test]
#[should_panic]
fn clamp_panics_when_lo_greater_than_hi_f32() {
    let _ = Float::clamp(5.0_f32, 10.0_f32, 0.0_f32);
}

#[test]
#[should_panic]
fn clamp_panics_when_lo_greater_than_hi_f64() {
    let _ = Float::clamp(5.0_f64, 10.0_f64, 0.0_f64);
}

#[test]
fn fract_matches_primitive_f32() {
    for v in [0.0_f32, 1.5, -1.5, 2.9, -2.1, 1.0, -1.0, 0.75, -0.25] {
        assert_eq!(Float::fract(v), v.fract(), "fract({v})");
    }
}

#[test]
fn fract_matches_primitive_f64() {
    for v in [0.0_f64, 1.5, -1.5, 2.9, -2.1, 0.75, -0.25] {
        assert_eq!(Float::fract(v), v.fract(), "fract({v})");
    }
}

// [num::Float.4]
#[test]
fn angles_in_radians_f32() {
    // sin(PI/2) ≈ 1 is true in radians, not in degrees
    let result = Float::sin(std::f32::consts::FRAC_PI_2);
    assert!((result - 1.0_f32).abs() < 1e-6_f32, "sin(PI/2) = {result}");
    // cos(PI) ≈ -1 is true in radians
    let result = Float::cos(std::f32::consts::PI);
    assert!((result + 1.0_f32).abs() < 1e-6_f32, "cos(PI) = {result}");
    // asin(1.0) ≈ PI/2 (inverse uses radians as output)
    let result = Float::asin(1.0_f32);
    assert!(
        (result - std::f32::consts::FRAC_PI_2).abs() < 1e-6_f32,
        "asin(1.0) = {result}"
    );
    // atan2(1,0) = PI/2 (positive y-axis in radians)
    let result = Float::atan2(1.0_f32, 0.0_f32);
    assert!(
        (result - std::f32::consts::FRAC_PI_2).abs() < 1e-6_f32,
        "atan2(1,0) = {result}"
    );
}

#[test]
fn angles_in_radians_f64() {
    let result = Float::sin(std::f64::consts::FRAC_PI_2);
    assert!((result - 1.0_f64).abs() < 1e-15_f64, "sin(PI/2) = {result}");
    let result = Float::cos(std::f64::consts::PI);
    assert!((result + 1.0_f64).abs() < 1e-15_f64, "cos(PI) = {result}");
    let result = Float::asin(1.0_f64);
    assert!(
        (result - std::f64::consts::FRAC_PI_2).abs() < 1e-15_f64,
        "asin(1.0) = {result}"
    );
}
