use num::Float;

fn assert_float<T: Float>() {}

// Checks Float.7 tolerance: |r - p| <= 4 * EPSILON * |p|.
// Also encodes Float.8 special cases:
//   p is NaN      → r must be NaN
//   p is infinite → r must equal p (same sign)
//   p is zero     → tol = 0, so diff <= 0 forces r == p (== allows ±0)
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

// [num::Float.1]
#[test]
fn f32_and_f64_implement_float() {
    assert_float::<f32>();
    assert_float::<f64>();
}

// [num::Float::Bits.1]
#[test]
fn bits_is_u32_for_f32() {
    let bits: u32 = <f32 as Float>::to_bits(1.5_f32);
    assert_eq!(bits, 1.5_f32.to_bits());
}

#[test]
fn bits_is_u64_for_f64() {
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
    assert!(f32::is_nan(<f32 as Float>::NAN));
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

// ── Float.6 ──────────────────────────────────────────────────────────────────
// Non-transcendental methods return results equal under == to the primitive,
// or NaN where the primitive returns NaN.

// [num::Float.6]
#[test]
fn is_nan_matches_primitive_f32() {
    assert_eq!(Float::is_nan(f32::NAN), f32::NAN.is_nan());
    assert_eq!(Float::is_nan(1.0_f32), 1.0_f32.is_nan());
    assert_eq!(Float::is_nan(f32::INFINITY), f32::INFINITY.is_nan());
}

// [num::Float.6]
#[test]
fn is_nan_matches_primitive_f64() {
    assert_eq!(Float::is_nan(f64::NAN), f64::NAN.is_nan());
    assert_eq!(Float::is_nan(1.0_f64), 1.0_f64.is_nan());
    assert_eq!(Float::is_nan(f64::INFINITY), f64::INFINITY.is_nan());
}

// [num::Float.6]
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

// [num::Float.6]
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

// [num::Float.6]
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

// [num::Float.6]
#[test]
fn is_finite_matches_primitive_f64() {
    assert_eq!(Float::is_finite(1.0_f64), 1.0_f64.is_finite());
    assert_eq!(Float::is_finite(f64::INFINITY), f64::INFINITY.is_finite());
    assert_eq!(Float::is_finite(f64::NAN), f64::NAN.is_finite());
}

// [num::Float.6]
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

// [num::Float.6]
#[test]
fn to_bits_matches_primitive_f64() {
    for v in [0.0_f64, 1.0, -1.0, 0.5, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(Float::to_bits(v), v.to_bits(), "to_bits({v})");
    }
}

// [num::Float.6]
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

// [num::Float.6]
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

// [num::Float.6]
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

// [num::Float.6]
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

// [num::Float.6]
#[test]
fn floor_matches_primitive_f32() {
    for v in [0.0_f32, 1.5, -1.5, 2.9, -2.1, 1.0, -1.0] {
        assert_eq!(Float::floor(v), v.floor(), "floor({v})");
    }
}

// [num::Float.6]
#[test]
fn floor_matches_primitive_f64() {
    for v in [0.0_f64, 1.5, -1.5, 2.9, -2.1] {
        assert_eq!(Float::floor(v), v.floor(), "floor({v})");
    }
}

// [num::Float.6]
#[test]
fn ceil_matches_primitive_f32() {
    for v in [0.0_f32, 1.5, -1.5, 2.1, -2.9] {
        assert_eq!(Float::ceil(v), v.ceil(), "ceil({v})");
    }
}

// [num::Float.6]
#[test]
fn ceil_matches_primitive_f64() {
    for v in [0.0_f64, 1.5, -1.5, 2.1, -2.9] {
        assert_eq!(Float::ceil(v), v.ceil(), "ceil({v})");
    }
}

// [num::Float.6]
#[test]
fn round_matches_primitive_f32() {
    for v in [0.0_f32, 0.5, 1.5, -0.5, -1.5, 2.4, -2.4] {
        assert_eq!(Float::round(v), v.round(), "round({v})");
    }
}

// [num::Float.6]
#[test]
fn round_matches_primitive_f64() {
    for v in [0.0_f64, 0.5, 1.5, -0.5, -1.5, 2.4, -2.4] {
        assert_eq!(Float::round(v), v.round(), "round({v})");
    }
}

// [num::Float.6]
#[test]
fn trunc_matches_primitive_f32() {
    for v in [0.0_f32, 1.9, -1.9, 2.5, -2.5] {
        assert_eq!(Float::trunc(v), v.trunc(), "trunc({v})");
    }
}

// [num::Float.6]
#[test]
fn trunc_matches_primitive_f64() {
    for v in [0.0_f64, 1.9, -1.9, 2.5, -2.5] {
        assert_eq!(Float::trunc(v), v.trunc(), "trunc({v})");
    }
}

// [num::Float.6]
#[test]
fn sqrt_matches_primitive_f32() {
    // sqrt is not transcendental: result must equal the primitive exactly
    for v in [0.0_f32, 1.0, 2.0, 4.0, 9.0, 0.5] {
        assert_eq!(Float::sqrt(v), v.sqrt(), "sqrt({v})");
    }
    assert!(Float::sqrt(f32::NAN).is_nan());
}

// [num::Float.6]
#[test]
fn sqrt_matches_primitive_f64() {
    for v in [0.0_f64, 1.0, 2.0, 4.0, 9.0] {
        assert_eq!(Float::sqrt(v), v.sqrt(), "sqrt({v})");
    }
    assert!(Float::sqrt(f64::NAN).is_nan());
}

// [num::Float.6]
#[test]
fn recip_matches_primitive_f32() {
    for v in [1.0_f32, 2.0, 0.5, -1.0, -4.0] {
        assert_eq!(Float::recip(v), v.recip(), "recip({v})");
    }
    assert!(Float::recip(f32::NAN).is_nan());
}

// [num::Float.6]
#[test]
fn recip_matches_primitive_f64() {
    for v in [1.0_f64, 2.0, 0.5, -1.0, -4.0] {
        assert_eq!(Float::recip(v), v.recip(), "recip({v})");
    }
}

// [num::Float.6]
#[test]
fn to_radians_matches_primitive_f32() {
    for v in [0.0_f32, 90.0, 180.0, 360.0, -90.0, 45.0] {
        assert_eq!(Float::to_radians(v), v.to_radians(), "to_radians({v})");
    }
    assert!(Float::to_radians(f32::NAN).is_nan());
}

// [num::Float.6]
#[test]
fn to_radians_matches_primitive_f64() {
    for v in [0.0_f64, 90.0, 180.0, 360.0, -90.0] {
        assert_eq!(Float::to_radians(v), v.to_radians(), "to_radians({v})");
    }
}

// [num::Float.6]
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
    assert!(Float::to_degrees(f32::NAN).is_nan());
}

// [num::Float.6]
#[test]
fn to_degrees_matches_primitive_f64() {
    for v in [0.0_f64, std::f64::consts::FRAC_PI_2, std::f64::consts::PI] {
        assert_eq!(Float::to_degrees(v), v.to_degrees(), "to_degrees({v})");
    }
}

// [num::Float.6]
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
    assert!(Float::mul_add(f32::NAN, 1.0_f32, 0.0_f32).is_nan());
}

// [num::Float.6]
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

// [num::Float.6]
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

// [num::Float.6]
#[test]
fn min_matches_primitive_f64() {
    let cases: &[(f64, f64)] = &[(1.0, 2.0), (2.0, 1.0), (-1.0, 1.0), (-5.0, -3.0)];
    for &(a, b) in cases {
        assert_eq!(Float::min(a, b), a.min(b), "min({a}, {b})");
    }
}

// [num::Float.6]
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

// [num::Float.6]
#[test]
fn max_matches_primitive_f64() {
    let cases: &[(f64, f64)] = &[(1.0, 2.0), (2.0, 1.0), (-1.0, 1.0), (-5.0, -3.0)];
    for &(a, b) in cases {
        assert_eq!(Float::max(a, b), a.max(b), "max({a}, {b})");
    }
}

// [num::Float.6]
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

// [num::Float.6]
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

// [num::Float.6]
#[test]
fn fract_matches_primitive_f32() {
    for v in [0.0_f32, 1.5, -1.5, 2.9, -2.1, 1.0, -1.0, 0.75, -0.25] {
        assert_eq!(Float::fract(v), v.fract(), "fract({v})");
    }
    assert!(Float::fract(f32::NAN).is_nan());
}

// [num::Float.6]
#[test]
fn fract_matches_primitive_f64() {
    for v in [0.0_f64, 1.5, -1.5, 2.9, -2.1, 0.75, -0.25] {
        assert_eq!(Float::fract(v), v.fract(), "fract({v})");
    }
}

// ── Float.7 ──────────────────────────────────────────────────────────────────
// For each transcendental method, the result r satisfies
// |r - p| <= 4 * EPSILON * |p| where p is the primitive result.
// (check_transcendental above encodes this, including the Float.8 special cases.)

// [num::Float.7]
#[test]
fn cbrt_within_tolerance_f32() {
    for v in [2.0_f32, 5.0, 10.0, -2.0, 0.125] {
        let r = Float::cbrt(v);
        let p = v.cbrt();
        check_transcendental(r, p, &format!("cbrt({v})"));
    }
}

// [num::Float.7]
#[test]
fn cbrt_within_tolerance_f64() {
    for v in [2.0_f64, 5.0, 10.0, -3.0] {
        let r = Float::cbrt(v);
        let p = v.cbrt();
        check_transcendental(r, p, &format!("cbrt({v})"));
    }
}

// [num::Float.7]
#[test]
fn powi_within_tolerance_f32() {
    let cases: &[(f32, i32)] = &[(2.0, 3), (1.5, 2), (0.5, 4), (-1.5, 3), (3.0, 5)];
    for &(base, n) in cases {
        let r = Float::powi(base, n);
        let p = base.powi(n);
        check_transcendental(r, p, &format!("powi({base}, {n})"));
    }
}

// [num::Float.7]
#[test]
fn powi_within_tolerance_f64() {
    let cases: &[(f64, i32)] = &[(2.0, 3), (1.5, 4), (-2.0, 5)];
    for &(base, n) in cases {
        let r = Float::powi(base, n);
        let p = base.powi(n);
        check_transcendental(r, p, &format!("powi({base}, {n})"));
    }
}

// [num::Float.7]
#[test]
fn powf_within_tolerance_f32() {
    let cases: &[(f32, f32)] = &[(2.0, 0.5), (3.0, 1.5), (1.5, 2.5), (7.0, 0.3)];
    for &(base, exp) in cases {
        let r = Float::powf(base, exp);
        let p = base.powf(exp);
        check_transcendental(r, p, &format!("powf({base}, {exp})"));
    }
}

// [num::Float.7]
#[test]
fn powf_within_tolerance_f64() {
    let cases: &[(f64, f64)] = &[(2.0, 0.5), (3.0, 1.5), (1.5, 2.5)];
    for &(base, exp) in cases {
        let r = Float::powf(base, exp);
        let p = base.powf(exp);
        check_transcendental(r, p, &format!("powf({base}, {exp})"));
    }
}

// [num::Float.7]
#[test]
fn exp_within_tolerance_f32() {
    for v in [0.5_f32, 1.0, 2.0, -0.5, -1.0] {
        let r = Float::exp(v);
        let p = v.exp();
        check_transcendental(r, p, &format!("exp({v})"));
    }
}

// [num::Float.7]
#[test]
fn exp_within_tolerance_f64() {
    for v in [0.5_f64, 1.0, 2.0, -1.0] {
        let r = Float::exp(v);
        let p = v.exp();
        check_transcendental(r, p, &format!("exp({v})"));
    }
}

// [num::Float.7]
#[test]
fn exp2_within_tolerance_f32() {
    for v in [0.5_f32, 1.5, 2.5, -0.5, -1.5] {
        let r = Float::exp2(v);
        let p = v.exp2();
        check_transcendental(r, p, &format!("exp2({v})"));
    }
}

// [num::Float.7]
#[test]
fn exp2_within_tolerance_f64() {
    for v in [0.5_f64, 1.5, -1.5] {
        let r = Float::exp2(v);
        let p = v.exp2();
        check_transcendental(r, p, &format!("exp2({v})"));
    }
}

// [num::Float.7]
#[test]
fn exp_m1_within_tolerance_f32() {
    for v in [0.5_f32, 1.0, -0.5, 2.0] {
        let r = Float::exp_m1(v);
        let p = v.exp_m1();
        check_transcendental(r, p, &format!("exp_m1({v})"));
    }
}

// [num::Float.7]
#[test]
fn exp_m1_within_tolerance_f64() {
    for v in [0.5_f64, 1.0, -0.5] {
        let r = Float::exp_m1(v);
        let p = v.exp_m1();
        check_transcendental(r, p, &format!("exp_m1({v})"));
    }
}

// [num::Float.7]
#[test]
fn ln_within_tolerance_f32() {
    for v in [2.0_f32, std::f32::consts::E, 10.0, 0.5] {
        let r = Float::ln(v);
        let p = v.ln();
        check_transcendental(r, p, &format!("ln({v})"));
    }
}

// [num::Float.7]
#[test]
fn ln_within_tolerance_f64() {
    for v in [2.0_f64, std::f64::consts::E, 10.0] {
        let r = Float::ln(v);
        let p = v.ln();
        check_transcendental(r, p, &format!("ln({v})"));
    }
}

// [num::Float.7]
#[test]
fn log2_within_tolerance_f32() {
    for v in [3.0_f32, 5.0, 0.5, 10.0] {
        let r = Float::log2(v);
        let p = v.log2();
        check_transcendental(r, p, &format!("log2({v})"));
    }
}

// [num::Float.7]
#[test]
fn log2_within_tolerance_f64() {
    for v in [3.0_f64, 5.0, 0.5] {
        let r = Float::log2(v);
        let p = v.log2();
        check_transcendental(r, p, &format!("log2({v})"));
    }
}

// [num::Float.7]
#[test]
fn log10_within_tolerance_f32() {
    for v in [2.0_f32, 5.0, 3.0] {
        let r = Float::log10(v);
        let p = v.log10();
        check_transcendental(r, p, &format!("log10({v})"));
    }
}

// [num::Float.7]
#[test]
fn log10_within_tolerance_f64() {
    for v in [2.0_f64, 5.0, 3.0] {
        let r = Float::log10(v);
        let p = v.log10();
        check_transcendental(r, p, &format!("log10({v})"));
    }
}

// [num::Float.7]
#[test]
fn ln_1p_within_tolerance_f32() {
    for v in [0.5_f32, 1.0, 2.0, -0.5] {
        let r = Float::ln_1p(v);
        let p = v.ln_1p();
        check_transcendental(r, p, &format!("ln_1p({v})"));
    }
}

// [num::Float.7]
#[test]
fn ln_1p_within_tolerance_f64() {
    for v in [0.5_f64, 1.0, 2.0] {
        let r = Float::ln_1p(v);
        let p = v.ln_1p();
        check_transcendental(r, p, &format!("ln_1p({v})"));
    }
}

// [num::Float.7]
#[test]
fn sin_within_tolerance_f32() {
    for v in [0.5_f32, 1.0, 2.0, -1.0, 3.0] {
        let r = Float::sin(v);
        let p = v.sin();
        check_transcendental(r, p, &format!("sin({v})"));
    }
}

// [num::Float.7]
#[test]
fn sin_within_tolerance_f64() {
    for v in [0.5_f64, 1.0, 2.0, -1.0] {
        let r = Float::sin(v);
        let p = v.sin();
        check_transcendental(r, p, &format!("sin({v})"));
    }
}

// [num::Float.7]
#[test]
fn cos_within_tolerance_f32() {
    for v in [0.5_f32, 1.0, 2.0, -1.0, 3.0] {
        let r = Float::cos(v);
        let p = v.cos();
        check_transcendental(r, p, &format!("cos({v})"));
    }
}

// [num::Float.7]
#[test]
fn cos_within_tolerance_f64() {
    for v in [0.5_f64, 1.0, 2.0, -1.0] {
        let r = Float::cos(v);
        let p = v.cos();
        check_transcendental(r, p, &format!("cos({v})"));
    }
}

// [num::Float.7]
#[test]
fn tan_within_tolerance_f32() {
    for v in [0.5_f32, 1.0, -1.0, 0.25] {
        let r = Float::tan(v);
        let p = v.tan();
        check_transcendental(r, p, &format!("tan({v})"));
    }
}

// [num::Float.7]
#[test]
fn tan_within_tolerance_f64() {
    for v in [0.5_f64, 1.0, -1.0] {
        let r = Float::tan(v);
        let p = v.tan();
        check_transcendental(r, p, &format!("tan({v})"));
    }
}

// [num::Float.7]
#[test]
fn asin_within_tolerance_f32() {
    for v in [0.5_f32, 0.9, -0.5, 0.1] {
        let r = Float::asin(v);
        let p = v.asin();
        check_transcendental(r, p, &format!("asin({v})"));
    }
}

// [num::Float.7]
#[test]
fn asin_within_tolerance_f64() {
    for v in [0.5_f64, 0.9, -0.5] {
        let r = Float::asin(v);
        let p = v.asin();
        check_transcendental(r, p, &format!("asin({v})"));
    }
}

// [num::Float.7]
#[test]
fn acos_within_tolerance_f32() {
    for v in [0.5_f32, 0.9, -0.5, 0.1] {
        let r = Float::acos(v);
        let p = v.acos();
        check_transcendental(r, p, &format!("acos({v})"));
    }
}

// [num::Float.7]
#[test]
fn acos_within_tolerance_f64() {
    for v in [0.5_f64, 0.9, -0.5] {
        let r = Float::acos(v);
        let p = v.acos();
        check_transcendental(r, p, &format!("acos({v})"));
    }
}

// [num::Float.7]
#[test]
fn atan_within_tolerance_f32() {
    for v in [0.5_f32, 1.5, -1.5, 5.0] {
        let r = Float::atan(v);
        let p = v.atan();
        check_transcendental(r, p, &format!("atan({v})"));
    }
}

// [num::Float.7]
#[test]
fn atan_within_tolerance_f64() {
    for v in [0.5_f64, 1.5, -1.5] {
        let r = Float::atan(v);
        let p = v.atan();
        check_transcendental(r, p, &format!("atan({v})"));
    }
}

// [num::Float.7]
#[test]
fn atan2_within_tolerance_f32() {
    let cases: &[(f32, f32)] = &[(1.0, 2.0), (3.0, 4.0), (-1.0, 1.0), (2.0, -1.0)];
    for &(y, x) in cases {
        let r = Float::atan2(y, x);
        let p = y.atan2(x);
        check_transcendental(r, p, &format!("atan2({y}, {x})"));
    }
}

// [num::Float.7]
#[test]
fn atan2_within_tolerance_f64() {
    let cases: &[(f64, f64)] = &[(1.0, 2.0), (3.0, 4.0), (-1.0, 1.0)];
    for &(y, x) in cases {
        let r = Float::atan2(y, x);
        let p = y.atan2(x);
        check_transcendental(r, p, &format!("atan2({y}, {x})"));
    }
}

// [num::Float.7]
#[test]
fn sin_cos_within_tolerance_f32() {
    for v in [0.5_f32, 1.0, 2.0, -1.0] {
        let (rs, rc) = Float::sin_cos(v);
        let (ps, pc) = v.sin_cos();
        check_transcendental(rs, ps, &format!("sin_cos({v}).sin"));
        check_transcendental(rc, pc, &format!("sin_cos({v}).cos"));
    }
}

// [num::Float.7]
#[test]
fn sin_cos_within_tolerance_f64() {
    for v in [0.5_f64, 1.0, -1.0] {
        let (rs, rc) = Float::sin_cos(v);
        let (ps, pc) = v.sin_cos();
        check_transcendental(rs, ps, &format!("sin_cos({v}).sin"));
        check_transcendental(rc, pc, &format!("sin_cos({v}).cos"));
    }
}

// [num::Float.7]
#[test]
fn sinh_within_tolerance_f32() {
    for v in [0.5_f32, 1.5, -1.5, 2.0] {
        let r = Float::sinh(v);
        let p = v.sinh();
        check_transcendental(r, p, &format!("sinh({v})"));
    }
}

// [num::Float.7]
#[test]
fn sinh_within_tolerance_f64() {
    for v in [0.5_f64, 1.5, -1.5] {
        let r = Float::sinh(v);
        let p = v.sinh();
        check_transcendental(r, p, &format!("sinh({v})"));
    }
}

// [num::Float.7]
#[test]
fn cosh_within_tolerance_f32() {
    for v in [0.5_f32, 1.5, -1.5, 2.0] {
        let r = Float::cosh(v);
        let p = v.cosh();
        check_transcendental(r, p, &format!("cosh({v})"));
    }
}

// [num::Float.7]
#[test]
fn cosh_within_tolerance_f64() {
    for v in [0.5_f64, 1.5, -1.5] {
        let r = Float::cosh(v);
        let p = v.cosh();
        check_transcendental(r, p, &format!("cosh({v})"));
    }
}

// [num::Float.7]
#[test]
fn tanh_within_tolerance_f32() {
    for v in [0.5_f32, 1.5, -1.5, 2.0] {
        let r = Float::tanh(v);
        let p = v.tanh();
        check_transcendental(r, p, &format!("tanh({v})"));
    }
}

// [num::Float.7]
#[test]
fn tanh_within_tolerance_f64() {
    for v in [0.5_f64, 1.5, -1.5] {
        let r = Float::tanh(v);
        let p = v.tanh();
        check_transcendental(r, p, &format!("tanh({v})"));
    }
}

// [num::Float.7]
#[test]
fn asinh_within_tolerance_f32() {
    for v in [0.5_f32, 1.5, -1.5, 5.0] {
        let r = Float::asinh(v);
        let p = v.asinh();
        check_transcendental(r, p, &format!("asinh({v})"));
    }
}

// [num::Float.7]
#[test]
fn asinh_within_tolerance_f64() {
    for v in [0.5_f64, 1.5, -1.5] {
        let r = Float::asinh(v);
        let p = v.asinh();
        check_transcendental(r, p, &format!("asinh({v})"));
    }
}

// [num::Float.7]
#[test]
fn acosh_within_tolerance_f32() {
    for v in [1.5_f32, 2.0, 5.0, 10.0] {
        let r = Float::acosh(v);
        let p = v.acosh();
        check_transcendental(r, p, &format!("acosh({v})"));
    }
}

// [num::Float.7]
#[test]
fn acosh_within_tolerance_f64() {
    for v in [1.5_f64, 2.0, 5.0] {
        let r = Float::acosh(v);
        let p = v.acosh();
        check_transcendental(r, p, &format!("acosh({v})"));
    }
}

// [num::Float.7]
#[test]
fn atanh_within_tolerance_f32() {
    for v in [0.5_f32, 0.9, -0.5, 0.1] {
        let r = Float::atanh(v);
        let p = v.atanh();
        check_transcendental(r, p, &format!("atanh({v})"));
    }
}

// [num::Float.7]
#[test]
fn atanh_within_tolerance_f64() {
    for v in [0.5_f64, 0.9, -0.5] {
        let r = Float::atanh(v);
        let p = v.atanh();
        check_transcendental(r, p, &format!("atanh({v})"));
    }
}

// [num::Float.7]
#[test]
fn hypot_within_tolerance_f32() {
    let cases: &[(f32, f32)] = &[(3.0, 4.0), (1.0, 2.0), (5.0, 7.0)];
    for &(a, b) in cases {
        let r = Float::hypot(a, b);
        let p = a.hypot(b);
        check_transcendental(r, p, &format!("hypot({a}, {b})"));
    }
}

// [num::Float.7]
#[test]
fn hypot_within_tolerance_f64() {
    let cases: &[(f64, f64)] = &[(3.0, 4.0), (1.0, 2.0)];
    for &(a, b) in cases {
        let r = Float::hypot(a, b);
        let p = a.hypot(b);
        check_transcendental(r, p, &format!("hypot({a}, {b})"));
    }
}

// ── Float.8 ──────────────────────────────────────────────────────────────────
// Where the primitive returns NaN, zero, or an infinity, a transcendental
// method returns the same.

// [num::Float.8]
#[test]
fn transcendental_nan_input_produces_nan_f32() {
    // NaN input → NaN output for all transcendental methods
    assert!(Float::cbrt(f32::NAN).is_nan(), "cbrt(NaN)");
    assert!(Float::powi(f32::NAN, 2).is_nan(), "powi(NaN,2)");
    assert!(Float::powf(f32::NAN, 2.0_f32).is_nan(), "powf(NaN,2)");
    assert!(Float::exp(f32::NAN).is_nan(), "exp(NaN)");
    assert!(Float::exp2(f32::NAN).is_nan(), "exp2(NaN)");
    assert!(Float::exp_m1(f32::NAN).is_nan(), "exp_m1(NaN)");
    assert!(Float::ln(f32::NAN).is_nan(), "ln(NaN)");
    assert!(Float::log2(f32::NAN).is_nan(), "log2(NaN)");
    assert!(Float::log10(f32::NAN).is_nan(), "log10(NaN)");
    assert!(Float::ln_1p(f32::NAN).is_nan(), "ln_1p(NaN)");
    assert!(Float::sin(f32::NAN).is_nan(), "sin(NaN)");
    assert!(Float::cos(f32::NAN).is_nan(), "cos(NaN)");
    assert!(Float::tan(f32::NAN).is_nan(), "tan(NaN)");
    assert!(Float::asin(f32::NAN).is_nan(), "asin(NaN)");
    assert!(Float::acos(f32::NAN).is_nan(), "acos(NaN)");
    assert!(Float::atan(f32::NAN).is_nan(), "atan(NaN)");
    assert!(Float::atan2(f32::NAN, 1.0_f32).is_nan(), "atan2(NaN,1)");
    assert!(Float::atan2(1.0_f32, f32::NAN).is_nan(), "atan2(1,NaN)");
    let (s, c) = Float::sin_cos(f32::NAN);
    assert!(s.is_nan() && c.is_nan(), "sin_cos(NaN)");
    assert!(Float::sinh(f32::NAN).is_nan(), "sinh(NaN)");
    assert!(Float::cosh(f32::NAN).is_nan(), "cosh(NaN)");
    assert!(Float::tanh(f32::NAN).is_nan(), "tanh(NaN)");
    assert!(Float::asinh(f32::NAN).is_nan(), "asinh(NaN)");
    assert!(Float::acosh(f32::NAN).is_nan(), "acosh(NaN)");
    assert!(Float::atanh(f32::NAN).is_nan(), "atanh(NaN)");
    assert!(Float::hypot(f32::NAN, 1.0_f32).is_nan(), "hypot(NaN,1)");
}

// [num::Float.8]
#[test]
fn transcendental_nan_input_produces_nan_f64() {
    assert!(Float::exp(f64::NAN).is_nan(), "exp(NaN)");
    assert!(Float::sin(f64::NAN).is_nan(), "sin(NaN)");
    assert!(Float::ln(f64::NAN).is_nan(), "ln(NaN)");
    assert!(Float::hypot(f64::NAN, 1.0_f64).is_nan(), "hypot(NaN,1)");
    assert!(Float::cbrt(f64::NAN).is_nan(), "cbrt(NaN)");
}

// [num::Float.8]
#[test]
fn transcendental_domain_nan_f32() {
    // Inputs outside the domain also produce NaN matching the primitive
    assert_eq!(Float::ln(-1.0_f32).is_nan(), (-1.0_f32).ln().is_nan());
    assert_eq!(Float::log2(-1.0_f32).is_nan(), (-1.0_f32).log2().is_nan());
    assert_eq!(Float::log10(-1.0_f32).is_nan(), (-1.0_f32).log10().is_nan());
    assert_eq!(Float::asin(2.0_f32).is_nan(), (2.0_f32).asin().is_nan());
    assert_eq!(Float::acos(2.0_f32).is_nan(), (2.0_f32).acos().is_nan());
}

// [num::Float.8]
#[test]
fn transcendental_zero_output_matches_primitive_f32() {
    // Inputs where primitive returns zero
    let cases: &[f32] = &[0.0, -0.0];
    for &v in cases {
        // cbrt(0) = 0, sin(0) = 0, etc.
        check_transcendental(Float::cbrt(v), v.cbrt(), "cbrt(0)");
        check_transcendental(Float::sin(v), v.sin(), "sin(0)");
        check_transcendental(Float::tan(v), v.tan(), "tan(0)");
        check_transcendental(Float::atan(v), v.atan(), "atan(0)");
        check_transcendental(Float::atan2(v, 1.0_f32), v.atan2(1.0), "atan2(0,1)");
        check_transcendental(Float::sinh(v), v.sinh(), "sinh(0)");
        check_transcendental(Float::tanh(v), v.tanh(), "tanh(0)");
        check_transcendental(Float::asinh(v), v.asinh(), "asinh(0)");
        check_transcendental(Float::exp_m1(v), v.exp_m1(), "exp_m1(0)");
        check_transcendental(Float::ln_1p(v), v.ln_1p(), "ln_1p(0)");
    }
    // ln(1) = 0, log2(1) = 0, log10(1) = 0, acosh(1) = 0, atanh(0) = 0
    check_transcendental(Float::ln(1.0_f32), (1.0_f32).ln(), "ln(1)");
    check_transcendental(Float::log2(1.0_f32), (1.0_f32).log2(), "log2(1)");
    check_transcendental(Float::log10(1.0_f32), (1.0_f32).log10(), "log10(1)");
    check_transcendental(Float::acosh(1.0_f32), (1.0_f32).acosh(), "acosh(1)");
    check_transcendental(Float::atanh(0.0_f32), (0.0_f32).atanh(), "atanh(0)");
    check_transcendental(
        Float::hypot(0.0_f32, 0.0_f32),
        (0.0_f32).hypot(0.0),
        "hypot(0,0)",
    );
}

// [num::Float.8]
#[test]
fn transcendental_zero_output_matches_primitive_f64() {
    check_transcendental(Float::sin(0.0_f64), (0.0_f64).sin(), "sin(0)");
    check_transcendental(Float::ln(1.0_f64), (1.0_f64).ln(), "ln(1)");
    check_transcendental(Float::exp_m1(0.0_f64), (0.0_f64).exp_m1(), "exp_m1(0)");
}

// [num::Float.8]
#[test]
fn transcendental_infinity_output_matches_primitive_f32() {
    // exp(+inf) = +inf
    check_transcendental(Float::exp(f32::INFINITY), f32::INFINITY.exp(), "exp(+inf)");
    // exp2(+inf) = +inf
    check_transcendental(
        Float::exp2(f32::INFINITY),
        f32::INFINITY.exp2(),
        "exp2(+inf)",
    );
    // exp_m1(+inf) = +inf
    check_transcendental(
        Float::exp_m1(f32::INFINITY),
        f32::INFINITY.exp_m1(),
        "exp_m1(+inf)",
    );
    // ln(+inf) = +inf
    check_transcendental(Float::ln(f32::INFINITY), f32::INFINITY.ln(), "ln(+inf)");
    // ln(0) = -inf
    check_transcendental(Float::ln(0.0_f32), (0.0_f32).ln(), "ln(0)");
    // log2(0) = -inf
    check_transcendental(Float::log2(0.0_f32), (0.0_f32).log2(), "log2(0)");
    // log10(0) = -inf
    check_transcendental(Float::log10(0.0_f32), (0.0_f32).log10(), "log10(0)");
    // ln_1p(-1) = -inf
    check_transcendental(Float::ln_1p(-1.0_f32), (-1.0_f32).ln_1p(), "ln_1p(-1)");
    // sinh(+inf) = +inf
    check_transcendental(
        Float::sinh(f32::INFINITY),
        f32::INFINITY.sinh(),
        "sinh(+inf)",
    );
    // cosh(+inf) = +inf
    check_transcendental(
        Float::cosh(f32::INFINITY),
        f32::INFINITY.cosh(),
        "cosh(+inf)",
    );
    // asinh(+inf) = +inf
    check_transcendental(
        Float::asinh(f32::INFINITY),
        f32::INFINITY.asinh(),
        "asinh(+inf)",
    );
    // acosh(+inf) = +inf
    check_transcendental(
        Float::acosh(f32::INFINITY),
        f32::INFINITY.acosh(),
        "acosh(+inf)",
    );
    // atanh(1) = +inf, atanh(-1) = -inf
    check_transcendental(Float::atanh(1.0_f32), (1.0_f32).atanh(), "atanh(1)");
    check_transcendental(Float::atanh(-1.0_f32), (-1.0_f32).atanh(), "atanh(-1)");
    // hypot(+inf, anything) = +inf
    check_transcendental(
        Float::hypot(f32::INFINITY, 0.0_f32),
        f32::INFINITY.hypot(0.0),
        "hypot(+inf,0)",
    );
    // cbrt(+inf) = +inf
    check_transcendental(
        Float::cbrt(f32::INFINITY),
        f32::INFINITY.cbrt(),
        "cbrt(+inf)",
    );
}

// [num::Float.8]
#[test]
fn transcendental_infinity_output_matches_primitive_f64() {
    check_transcendental(Float::ln(0.0_f64), (0.0_f64).ln(), "ln(0)");
    check_transcendental(Float::exp(f64::INFINITY), f64::INFINITY.exp(), "exp(+inf)");
    check_transcendental(
        Float::sinh(f64::INFINITY),
        f64::INFINITY.sinh(),
        "sinh(+inf)",
    );
    check_transcendental(Float::atanh(1.0_f64), (1.0_f64).atanh(), "atanh(1)");
}

// ── Float.4 ──────────────────────────────────────────────────────────────────

// [num::Float.4]
#[test]
fn angles_in_radians_f32() {
    let result = Float::sin(std::f32::consts::FRAC_PI_2);
    let p = std::f32::consts::FRAC_PI_2.sin();
    check_transcendental(result, p, "sin(PI/2)");
    assert!(
        (result - 1.0_f32).abs() < 1e-5_f32,
        "sin(PI/2) ≈ 1, got {result}"
    );
    let result = Float::cos(std::f32::consts::PI);
    let p = std::f32::consts::PI.cos();
    check_transcendental(result, p, "cos(PI)");
    assert!(
        (result + 1.0_f32).abs() < 1e-5_f32,
        "cos(PI) ≈ -1, got {result}"
    );
}

// [num::Float.4]
#[test]
fn angles_in_radians_f64() {
    let result = Float::sin(std::f64::consts::FRAC_PI_2);
    let p = std::f64::consts::FRAC_PI_2.sin();
    check_transcendental(result, p, "sin(PI/2)");
    assert!(
        (result - 1.0_f64).abs() < 1e-14_f64,
        "sin(PI/2) ≈ 1, got {result}"
    );
}

// ── Float.3 special behaviors ─────────────────────────────────────────────────

// [num::Float::round.1]
#[test]
fn round_away_from_zero_for_half_f32() {
    assert_eq!(Float::round(0.5_f32), 1.0_f32);
    assert_eq!(Float::round(-0.5_f32), -1.0_f32);
    assert_eq!(Float::round(1.5_f32), 2.0_f32);
    assert_eq!(Float::round(-1.5_f32), -2.0_f32);
}

// [num::Float::round_even.1]
#[test]
fn round_even_rounds_half_to_even_f32() {
    assert_eq!(Float::round_even(0.5_f32), 0.0_f32);
    assert_eq!(Float::round_even(1.5_f32), 2.0_f32);
    assert_eq!(Float::round_even(2.5_f32), 2.0_f32);
    assert_eq!(Float::round_even(-0.5_f32), 0.0_f32);
    assert_eq!(Float::round_even(-1.5_f32), -2.0_f32);
}

// [num::Float::fract_gl.1]
#[test]
fn fract_gl_equals_self_minus_floor_f32() {
    for v in [1.7_f32, -1.7, 2.0, -2.0, 0.5, -0.5] {
        assert_eq!(Float::fract_gl(v), v - v.floor(), "fract_gl({v})");
    }
}

// [num::Float::modulo.1]
#[test]
fn modulo_equals_self_minus_other_times_floor_f32() {
    let cases: &[(f32, f32)] = &[(5.0, 2.0), (-5.0, 2.0), (5.0, -2.0), (7.5, 2.5)];
    for &(a, b) in cases {
        let expected = a - b * (a / b).floor();
        assert_eq!(Float::modulo(a, b), expected, "modulo({a}, {b})");
    }
}

// [num::Float::inverse_sqrt.1]
#[test]
fn inverse_sqrt_is_one_over_sqrt_f32() {
    for v in [1.0_f32, 4.0, 9.0, 0.25] {
        let expected = 1.0_f32 / v.sqrt();
        assert_eq!(Float::inverse_sqrt(v), expected, "inverse_sqrt({v})");
    }
}

// [num::Float::mix.1]
#[test]
fn mix_formula_f32() {
    let cases: &[(f32, f32, f32)] = &[
        (0.0, 1.0, 0.5),
        (1.0, 3.0, 0.25),
        (2.0, 4.0, 0.0),
        (2.0, 4.0, 1.0),
    ];
    for &(a, b, t) in cases {
        let expected = a * (1.0 - t) + b * t;
        assert_eq!(Float::mix(a, b, t), expected, "mix({a}, {b}, {t})");
    }
}

// [num::Float::step.1]
#[test]
fn step_zero_when_self_less_than_edge_f32() {
    assert_eq!(Float::step(0.3_f32, 0.5_f32), 0.0_f32);
    assert_eq!(Float::step(0.5_f32, 0.5_f32), 1.0_f32);
    assert_eq!(Float::step(0.7_f32, 0.5_f32), 1.0_f32);
    assert_eq!(Float::step(-1.0_f32, 0.0_f32), 0.0_f32);
}

// [num::Float::smoothstep.1]
#[test]
fn smoothstep_formula_f32() {
    let v = 0.5_f32;
    let lo = 0.0_f32;
    let hi = 1.0_f32;
    let t = ((v - lo) / (hi - lo)).clamp(0.0, 1.0);
    let expected = t * t * (3.0 - 2.0 * t);
    assert_eq!(Float::smoothstep(v, lo, hi), expected);
}

// [num::Float::saturate.1]
#[test]
fn saturate_clamps_to_zero_one_f32() {
    assert_eq!(Float::saturate(-0.5_f32), 0.0_f32);
    assert_eq!(Float::saturate(0.5_f32), 0.5_f32);
    assert_eq!(Float::saturate(1.5_f32), 1.0_f32);
    assert_eq!(Float::saturate(0.0_f32), 0.0_f32);
    assert_eq!(Float::saturate(1.0_f32), 1.0_f32);
}
