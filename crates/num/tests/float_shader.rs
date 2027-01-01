use num::Float;

// [num::Float::round.1]
#[test]
fn round_half_away_from_zero_f32() {
    assert_eq!(Float::round(0.5_f32), 1.0_f32);
    assert_eq!(Float::round(1.5_f32), 2.0_f32);
    assert_eq!(Float::round(2.5_f32), 3.0_f32);
    assert_eq!(Float::round(-0.5_f32), -1.0_f32);
    assert_eq!(Float::round(-1.5_f32), -2.0_f32);
    assert_eq!(Float::round(-2.5_f32), -3.0_f32);
}

#[test]
fn round_half_away_from_zero_f64() {
    assert_eq!(Float::round(0.5_f64), 1.0_f64);
    assert_eq!(Float::round(1.5_f64), 2.0_f64);
    assert_eq!(Float::round(2.5_f64), 3.0_f64);
    assert_eq!(Float::round(-0.5_f64), -1.0_f64);
    assert_eq!(Float::round(-1.5_f64), -2.0_f64);
    assert_eq!(Float::round(-2.5_f64), -3.0_f64);
}

// [num::Float::round_even.1]
#[test]
fn round_even_ties_to_even_f32() {
    // 0.5 halfway between 0 (even) and 1 → 0
    assert_eq!(Float::round_even(0.5_f32), 0.0_f32);
    // 1.5 halfway between 1 and 2 (even) → 2
    assert_eq!(Float::round_even(1.5_f32), 2.0_f32);
    // 2.5 halfway between 2 (even) and 3 → 2
    assert_eq!(Float::round_even(2.5_f32), 2.0_f32);
    // 3.5 halfway between 3 and 4 (even) → 4
    assert_eq!(Float::round_even(3.5_f32), 4.0_f32);
    assert_eq!(Float::round_even(-0.5_f32), 0.0_f32);
    assert_eq!(Float::round_even(-1.5_f32), -2.0_f32);
    assert_eq!(Float::round_even(-2.5_f32), -2.0_f32);
    // Non-halves round to nearest as usual
    assert_eq!(Float::round_even(1.4_f32), 1.0_f32);
    assert_eq!(Float::round_even(1.6_f32), 2.0_f32);
    assert_eq!(Float::round_even(-1.4_f32), -1.0_f32);
}

#[test]
fn round_even_ties_to_even_f64() {
    assert_eq!(Float::round_even(0.5_f64), 0.0_f64);
    assert_eq!(Float::round_even(1.5_f64), 2.0_f64);
    assert_eq!(Float::round_even(2.5_f64), 2.0_f64);
    assert_eq!(Float::round_even(3.5_f64), 4.0_f64);
    assert_eq!(Float::round_even(-0.5_f64), 0.0_f64);
    assert_eq!(Float::round_even(-1.5_f64), -2.0_f64);
    assert_eq!(Float::round_even(-2.5_f64), -2.0_f64);
}

// [num::Float::fract_gl.1]
#[test]
fn fract_gl_self_minus_floor_f32() {
    // fract_gl uses floor, not trunc: for negative values fract_gl(-1.5) = 0.5, not -0.5
    for v in [0.0_f32, 1.5, -1.5, 2.9, -2.9, 1.0, -1.0, 0.1, -0.1] {
        let expected = v - v.floor();
        assert_eq!(Float::fract_gl(v), expected, "fract_gl({v})");
    }
}

#[test]
fn fract_gl_self_minus_floor_f64() {
    for v in [0.0_f64, 1.5, -1.5, 2.9, -2.9, 1.0, -1.0] {
        let expected = v - v.floor();
        assert_eq!(Float::fract_gl(v), expected, "fract_gl({v})");
    }
}

// [num::Float::modulo.1]
#[test]
fn modulo_self_minus_other_times_floor_f32() {
    let cases: &[(f32, f32)] = &[
        (5.0, 3.0),
        (-5.0, 3.0),
        (5.0, -3.0),
        (-5.0, -3.0),
        (0.0, 1.0),
        (1.5, 1.0),
        (-1.5, 1.0),
    ];
    for &(a, b) in cases {
        let expected = a - b * (a / b).floor();
        assert_eq!(Float::modulo(a, b), expected, "modulo({a}, {b})");
    }
}

#[test]
fn modulo_self_minus_other_times_floor_f64() {
    let cases: &[(f64, f64)] = &[
        (5.0, 3.0),
        (-5.0, 3.0),
        (5.0, -3.0),
        (-5.0, -3.0),
        (1.5, 1.0),
        (-1.5, 1.0),
    ];
    for &(a, b) in cases {
        let expected = a - b * (a / b).floor();
        assert_eq!(Float::modulo(a, b), expected, "modulo({a}, {b})");
    }
}

// [num::Float::inverse_sqrt.1]
#[test]
fn inverse_sqrt_one_over_sqrt_f32() {
    for v in [1.0_f32, 4.0, 9.0, 16.0, 0.25, 2.0] {
        let expected = 1.0_f32 / v.sqrt();
        assert_eq!(Float::inverse_sqrt(v), expected, "inverse_sqrt({v})");
    }
}

#[test]
fn inverse_sqrt_one_over_sqrt_f64() {
    for v in [1.0_f64, 4.0, 9.0, 16.0, 0.25, 2.0] {
        let expected = 1.0_f64 / v.sqrt();
        assert_eq!(Float::inverse_sqrt(v), expected, "inverse_sqrt({v})");
    }
}

// [num::Float::powi.1]
#[test]
fn powi_self_raised_to_integer_n_f32() {
    assert_eq!(Float::powi(2.0_f32, 0), 1.0_f32);
    assert_eq!(Float::powi(2.0_f32, 1), 2.0_f32);
    assert_eq!(Float::powi(2.0_f32, 2), 4.0_f32);
    assert_eq!(Float::powi(2.0_f32, 3), 8.0_f32);
    assert_eq!(Float::powi(2.0_f32, -1), 0.5_f32);
    assert_eq!(Float::powi(2.0_f32, -2), 0.25_f32);
    assert_eq!(Float::powi(-2.0_f32, 2), 4.0_f32);
    assert_eq!(Float::powi(-2.0_f32, 3), -8.0_f32);
    assert_eq!(Float::powi(3.0_f32, 2), 9.0_f32);
}

#[test]
fn powi_self_raised_to_integer_n_f64() {
    assert_eq!(Float::powi(2.0_f64, 0), 1.0_f64);
    assert_eq!(Float::powi(2.0_f64, 3), 8.0_f64);
    assert_eq!(Float::powi(2.0_f64, -1), 0.5_f64);
    assert_eq!(Float::powi(-2.0_f64, 3), -8.0_f64);
    assert_eq!(Float::powi(3.0_f64, 2), 9.0_f64);
}

// [num::Float::mix.1]
#[test]
fn mix_self_times_one_minus_t_plus_other_times_t_f32() {
    let cases: &[(f32, f32, f32)] = &[
        (0.0, 1.0, 0.0),
        (0.0, 1.0, 1.0),
        (0.0, 2.0, 0.5),
        (1.0, 3.0, 0.5),
        (0.0, 4.0, 0.25),
    ];
    for &(a, b, t) in cases {
        let expected = a * (1.0_f32 - t) + b * t;
        assert_eq!(Float::mix(a, b, t), expected, "mix({a}, {b}, {t})");
    }
}

#[test]
fn mix_self_times_one_minus_t_plus_other_times_t_f64() {
    let cases: &[(f64, f64, f64)] = &[
        (0.0, 1.0, 0.0),
        (0.0, 1.0, 1.0),
        (0.0, 2.0, 0.5),
        (1.0, 3.0, 0.5),
    ];
    for &(a, b, t) in cases {
        let expected = a * (1.0_f64 - t) + b * t;
        assert_eq!(Float::mix(a, b, t), expected, "mix({a}, {b}, {t})");
    }
}

// [num::Float::mix.2]
#[test]
fn mix_t_not_clamped_f32() {
    // t = 2.0: extrapolates past other; a clamped impl would return other (10.0), not 20.0
    let expected_above = 0.0_f32 * (1.0_f32 - 2.0_f32) + 10.0_f32 * 2.0_f32;
    assert_eq!(Float::mix(0.0_f32, 10.0_f32, 2.0_f32), expected_above);
    // t = -1.0: extrapolates past self; a clamped impl would return self (0.0), not -10.0
    let expected_below = 0.0_f32 * (1.0_f32 - (-1.0_f32)) + 10.0_f32 * (-1.0_f32);
    assert_eq!(Float::mix(0.0_f32, 10.0_f32, -1.0_f32), expected_below);
}

#[test]
fn mix_t_not_clamped_f64() {
    let expected_above = 0.0_f64 * (1.0_f64 - 2.0_f64) + 10.0_f64 * 2.0_f64;
    assert_eq!(Float::mix(0.0_f64, 10.0_f64, 2.0_f64), expected_above);
    let expected_below = 0.0_f64 * (1.0_f64 - (-1.0_f64)) + 10.0_f64 * (-1.0_f64);
    assert_eq!(Float::mix(0.0_f64, 10.0_f64, -1.0_f64), expected_below);
}

// [num::Float::step.1]
#[test]
fn step_zero_below_edge_one_at_or_above_f32() {
    assert_eq!(Float::step(0.9_f32, 1.0_f32), 0.0_f32);
    assert_eq!(Float::step(0.0_f32, 1.0_f32), 0.0_f32);
    assert_eq!(Float::step(-1.0_f32, 0.0_f32), 0.0_f32);
    // equal to edge → 1
    assert_eq!(Float::step(1.0_f32, 1.0_f32), 1.0_f32);
    // above edge → 1
    assert_eq!(Float::step(1.1_f32, 1.0_f32), 1.0_f32);
    assert_eq!(Float::step(0.0_f32, -0.1_f32), 1.0_f32);
}

#[test]
fn step_zero_below_edge_one_at_or_above_f64() {
    assert_eq!(Float::step(0.9_f64, 1.0_f64), 0.0_f64);
    assert_eq!(Float::step(-1.0_f64, 0.0_f64), 0.0_f64);
    assert_eq!(Float::step(1.0_f64, 1.0_f64), 1.0_f64);
    assert_eq!(Float::step(1.1_f64, 1.0_f64), 1.0_f64);
}

// [num::Float::smoothstep.1]
#[test]
fn smoothstep_formula_f32() {
    let compute = |x: f32, lo: f32, hi: f32| -> f32 {
        let t = ((x - lo) / (hi - lo)).max(0.0_f32).min(1.0_f32);
        t * t * (3.0_f32 - 2.0_f32 * t)
    };
    let cases: &[(f32, f32, f32)] = &[
        (0.0, 0.0, 1.0),
        (1.0, 0.0, 1.0),
        (0.5, 0.0, 1.0),
        (0.25, 0.0, 1.0),
        (-1.0, 0.0, 1.0),
        (2.0, 0.0, 1.0),
        (5.0, 2.0, 8.0),
    ];
    for &(x, lo, hi) in cases {
        assert_eq!(
            Float::smoothstep(x, lo, hi),
            compute(x, lo, hi),
            "smoothstep({x}, {lo}, {hi})"
        );
    }
}

#[test]
fn smoothstep_formula_f64() {
    let compute = |x: f64, lo: f64, hi: f64| -> f64 {
        let t = ((x - lo) / (hi - lo)).max(0.0_f64).min(1.0_f64);
        t * t * (3.0_f64 - 2.0_f64 * t)
    };
    let cases: &[(f64, f64, f64)] = &[
        (0.0, 0.0, 1.0),
        (1.0, 0.0, 1.0),
        (0.5, 0.0, 1.0),
        (-1.0, 0.0, 1.0),
        (2.0, 0.0, 1.0),
        (5.0, 2.0, 8.0),
    ];
    for &(x, lo, hi) in cases {
        assert_eq!(
            Float::smoothstep(x, lo, hi),
            compute(x, lo, hi),
            "smoothstep({x}, {lo}, {hi})"
        );
    }
}

// [num::Float::saturate.1]
#[test]
fn saturate_clamp_zero_one_f32() {
    assert_eq!(Float::saturate(-1.0_f32), 0.0_f32);
    assert_eq!(Float::saturate(0.0_f32), 0.0_f32);
    assert_eq!(Float::saturate(0.5_f32), 0.5_f32);
    assert_eq!(Float::saturate(0.75_f32), 0.75_f32);
    assert_eq!(Float::saturate(1.0_f32), 1.0_f32);
    assert_eq!(Float::saturate(2.0_f32), 1.0_f32);
}

#[test]
fn saturate_clamp_zero_one_f64() {
    assert_eq!(Float::saturate(-1.0_f64), 0.0_f64);
    assert_eq!(Float::saturate(0.5_f64), 0.5_f64);
    assert_eq!(Float::saturate(1.0_f64), 1.0_f64);
    assert_eq!(Float::saturate(2.0_f64), 1.0_f64);
}

// [num.7]
#[test]
fn mix_expression_evaluated_as_written_f32() {
    // The spec formula is a*(1-t)+b*t — not e.g. a+t*(b-a).
    // These can yield different f32 results due to rounding order.
    for &(a, b, t) in &[
        (0.1_f32, 0.9, 0.3),
        (3.0, 7.0, 1.0_f32 / 3.0),
        (-1.0, 1.0, 0.7_f32),
    ] {
        assert_eq!(
            Float::mix(a, b, t),
            a * (1.0_f32 - t) + b * t,
            "mix({a},{b},{t})"
        );
    }
}

// [num.7]
#[test]
fn mix_expression_evaluated_as_written_f64() {
    for &(a, b, t) in &[(0.1_f64, 0.9, 0.3), (3.0, 7.0, 1.0_f64 / 3.0)] {
        assert_eq!(
            Float::mix(a, b, t),
            a * (1.0_f64 - t) + b * t,
            "mix({a},{b},{t})"
        );
    }
}

// [num.7]
#[test]
fn smoothstep_expression_uses_clamp_f64() {
    // The spec says t = ((self - lo) / (hi - lo)).clamp(0, 1); result = t*t*(3-2*t).
    for &(x, lo, hi) in &[
        (0.6_f64, 0.0, 1.0),
        (0.3, 0.2, 0.8),
        (-0.5, 0.0, 1.0),
        (1.5, 0.0, 1.0),
    ] {
        let t = ((x - lo) / (hi - lo)).clamp(0.0_f64, 1.0_f64);
        assert_eq!(
            Float::smoothstep(x, lo, hi),
            t * t * (3.0_f64 - 2.0_f64 * t),
            "smoothstep({x},{lo},{hi})"
        );
    }
}
