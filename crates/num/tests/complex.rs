use num::Complex;

fn mk(re: f64, im: f64) -> Complex<f64> {
    Complex { re, im }
}

// [num::Complex.1]
#[test]
fn complex_re_first_im_second_c_layout() {
    assert_eq!(std::mem::offset_of!(Complex<f32>, re), 0);
    assert_eq!(
        std::mem::offset_of!(Complex<f32>, im),
        std::mem::size_of::<f32>()
    );
    assert_eq!(std::mem::offset_of!(Complex<f64>, re), 0);
    assert_eq!(
        std::mem::offset_of!(Complex<f64>, im),
        std::mem::size_of::<f64>()
    );
}

// [num::Complex.8]
#[test]
fn from_scalar_sets_re_to_value_im_to_zero() {
    let z = Complex::from(5.0f64);
    assert_eq!(z.re, 5.0f64);
    assert_eq!(z.im, 0.0f64);

    let z = Complex::from(-3.0f32);
    assert_eq!(z.re, -3.0f32);
    assert_eq!(z.im, 0.0f32);

    let z = Complex::from(0.0f64);
    assert_eq!(z.re, 0.0f64);
    assert_eq!(z.im, 0.0f64);
}

// [num::Complex::ZERO.1]
#[test]
fn zero_has_re_zero_and_im_zero() {
    let z = Complex::<f64>::ZERO;
    assert_eq!(z.re, 0.0f64);
    assert_eq!(z.im, 0.0f64);

    let z = Complex::<f32>::ZERO;
    assert_eq!(z.re, 0.0f32);
    assert_eq!(z.im, 0.0f32);
}

// [num::Complex::ONE.1]
#[test]
fn one_has_re_one_and_im_zero() {
    let z = Complex::<f64>::ONE;
    assert_eq!(z.re, 1.0f64);
    assert_eq!(z.im, 0.0f64);

    let z = Complex::<f32>::ONE;
    assert_eq!(z.re, 1.0f32);
    assert_eq!(z.im, 0.0f32);
}

// [num::Complex::I.1]
#[test]
fn i_has_re_zero_and_im_one() {
    let z = Complex::<f64>::I;
    assert_eq!(z.re, 0.0f64);
    assert_eq!(z.im, 1.0f64);

    let z = Complex::<f32>::I;
    assert_eq!(z.re, 0.0f32);
    assert_eq!(z.im, 1.0f32);
}

// [num::Complex::from_polar.1]
#[test]
fn from_polar_re_is_abs_cos_arg_im_is_abs_sin_arg() {
    let abs = 3.0f64;
    let arg = 1.0f64;
    let z = Complex::from_polar(abs, arg);
    assert_eq!(z.re, abs * arg.cos());
    assert_eq!(z.im, abs * arg.sin());

    let abs = 2.0f32;
    let arg = 0.5f32;
    let z = Complex::from_polar(abs, arg);
    assert_eq!(z.re, abs * arg.cos());
    assert_eq!(z.im, abs * arg.sin());

    let abs = 0.0f64;
    let arg = 1.5f64;
    let z = Complex::from_polar(abs, arg);
    assert_eq!(z.re, abs * arg.cos());
    assert_eq!(z.im, abs * arg.sin());
}

// [num::Complex::to_polar.1]
#[test]
fn to_polar_returns_self_abs_and_self_arg() {
    let z = mk(3.0, 4.0);
    let (abs, arg) = z.to_polar();
    assert_eq!(abs, z.abs());
    assert_eq!(arg, z.arg());

    let z = mk(1.0, 0.0);
    let (abs, arg) = z.to_polar();
    assert_eq!(abs, z.abs());
    assert_eq!(arg, z.arg());
}

// [num::Complex::abs.1]
#[test]
fn abs_is_re_hypot_im() {
    let z = mk(3.0, 4.0);
    assert_eq!(z.abs(), z.re.hypot(z.im));

    let z = mk(-5.0, 12.0);
    assert_eq!(z.abs(), z.re.hypot(z.im));

    let z = mk(0.0, 0.0);
    assert_eq!(z.abs(), z.re.hypot(z.im));

    let z = mk(1.0, 0.0);
    assert_eq!(z.abs(), z.re.hypot(z.im));
}

// [num::Complex::abs_squared.1]
#[test]
fn abs_squared_is_re_sq_plus_im_sq() {
    let z = mk(3.0, 4.0);
    assert_eq!(z.abs_squared(), z.re * z.re + z.im * z.im);

    let z = mk(-2.5, 1.5);
    assert_eq!(z.abs_squared(), z.re * z.re + z.im * z.im);

    let z = mk(0.0, 0.0);
    assert_eq!(z.abs_squared(), 0.0f64);

    let z = mk(1.0, 0.0);
    assert_eq!(z.abs_squared(), 1.0f64);
}

// [num::Complex::arg.1]
#[test]
fn arg_is_im_atan2_re() {
    let z = mk(1.0, 0.0);
    assert_eq!(z.arg(), z.im.atan2(z.re));

    let z = mk(0.0, 1.0);
    assert_eq!(z.arg(), z.im.atan2(z.re));

    let z = mk(-1.0, 1.0);
    assert_eq!(z.arg(), z.im.atan2(z.re));

    let z = mk(3.0, -4.0);
    assert_eq!(z.arg(), z.im.atan2(z.re));
}

// [num::Complex::conj.1]
#[test]
fn conj_keeps_re_and_negates_im() {
    let z = mk(3.0, 4.0);
    let w = z.conj();
    assert_eq!(w.re, z.re);
    assert_eq!(w.im, -z.im);

    let z = mk(-1.0, -2.0);
    let w = z.conj();
    assert_eq!(w.re, z.re);
    assert_eq!(w.im, -z.im);

    let z = mk(0.0, 5.0);
    let w = z.conj();
    assert_eq!(w.re, z.re);
    assert_eq!(w.im, -z.im);
}

// [num::Complex::recip.1]
#[test]
fn recip_re_is_re_over_d_im_is_neg_im_over_d() {
    let z = mk(3.0, 4.0);
    let d = z.abs_squared();
    let r = z.recip();
    assert_eq!(r.re, z.re / d);
    assert_eq!(r.im, -z.im / d);

    let z = mk(2.0, -1.0);
    let d = z.abs_squared();
    let r = z.recip();
    assert_eq!(r.re, z.re / d);
    assert_eq!(r.im, -z.im / d);

    let z = mk(1.0, 0.0);
    let d = z.abs_squared();
    let r = z.recip();
    assert_eq!(r.re, z.re / d);
    assert_eq!(r.im, -z.im / d);
}

// [num::Complex::is_nan.1]
#[test]
fn is_nan_true_iff_re_or_im_is_nan() {
    assert!(!mk(1.0, 2.0).is_nan());
    assert!(!mk(0.0, 0.0).is_nan());
    assert!(
        !Complex {
            re: f64::INFINITY,
            im: 1.0f64
        }
        .is_nan()
    );
    assert!(
        !Complex {
            re: 1.0f64,
            im: f64::NEG_INFINITY
        }
        .is_nan()
    );

    assert!(
        Complex {
            re: f64::NAN,
            im: 1.0f64
        }
        .is_nan()
    );
    assert!(
        Complex {
            re: 1.0f64,
            im: f64::NAN
        }
        .is_nan()
    );
    assert!(
        Complex {
            re: f64::NAN,
            im: f64::NAN
        }
        .is_nan()
    );
}

// [num::Complex::is_finite.1]
#[test]
fn is_finite_true_iff_both_re_and_im_are_finite() {
    assert!(mk(1.0, 2.0).is_finite());
    assert!(mk(0.0, 0.0).is_finite());

    assert!(
        !Complex {
            re: f64::INFINITY,
            im: 1.0f64
        }
        .is_finite()
    );
    assert!(
        !Complex {
            re: 1.0f64,
            im: f64::NEG_INFINITY
        }
        .is_finite()
    );
    assert!(
        !Complex {
            re: f64::NAN,
            im: 1.0f64
        }
        .is_finite()
    );
    assert!(
        !Complex {
            re: 1.0f64,
            im: f64::NAN
        }
        .is_finite()
    );
}
