use num::Complex;

fn mk(re: f64, im: f64) -> Complex<f64> {
    Complex { re, im }
}

fn mk32(re: f32, im: f32) -> Complex<f32> {
    Complex { re, im }
}

// [num::Complex.2]
#[test]
fn add_re_is_sum_of_re_im_is_sum_of_im() {
    let a = mk(1.0, 2.0);
    let b = mk(3.0, 4.0);
    let c = a + b;
    assert_eq!(c.re, a.re + b.re);
    assert_eq!(c.im, a.im + b.im);

    let a = mk(-1.5, 2.5);
    let b = mk(0.5, -3.0);
    let c = a + b;
    assert_eq!(c.re, a.re + b.re);
    assert_eq!(c.im, a.im + b.im);

    let a = mk32(1.0, -2.0);
    let b = mk32(-3.0, 4.0);
    let c = a + b;
    assert_eq!(c.re, a.re + b.re);
    assert_eq!(c.im, a.im + b.im);
}

// [num::Complex.2]
#[test]
fn sub_re_is_diff_of_re_im_is_diff_of_im() {
    let a = mk(5.0, 7.0);
    let b = mk(2.0, 3.0);
    let c = a - b;
    assert_eq!(c.re, a.re - b.re);
    assert_eq!(c.im, a.im - b.im);

    let a = mk(-1.5, 2.5);
    let b = mk(0.5, -3.0);
    let c = a - b;
    assert_eq!(c.re, a.re - b.re);
    assert_eq!(c.im, a.im - b.im);

    let a = mk32(1.0, -2.0);
    let b = mk32(-3.0, 4.0);
    let c = a - b;
    assert_eq!(c.re, a.re - b.re);
    assert_eq!(c.im, a.im - b.im);
}

// [num::Complex.3]
#[test]
fn mul_complex_re_is_re_re_minus_im_im() {
    let a = mk(1.0, 2.0);
    let b = mk(3.0, 4.0);
    let c = a * b;
    assert_eq!(c.re, a.re * b.re - a.im * b.im);
    assert_eq!(c.im, a.re * b.im + a.im * b.re);
}

// [num::Complex.3]
#[test]
fn mul_complex_i_times_i_is_neg_one() {
    let i = Complex::<f64>::I;
    let c = i * i;
    // i * i = (0+1i)(0+1i) = (0*0 - 1*1) + (0*1 + 1*0)i = -1 + 0i
    assert_eq!(c.re, i.re * i.re - i.im * i.im);
    assert_eq!(c.im, i.re * i.im + i.im * i.re);
}

// [num::Complex.3]
#[test]
fn mul_complex_conjugate_gives_real() {
    let a = mk(3.0, 4.0);
    let b = mk(3.0, -4.0);
    let c = a * b;
    // (3+4i)(3-4i) = (9+16) + (−12+12)i = 25 + 0i
    assert_eq!(c.re, a.re * b.re - a.im * b.im);
    assert_eq!(c.im, a.re * b.im + a.im * b.re);
}

// [num::Complex.3]
#[test]
fn mul_complex_f32() {
    let a = mk32(1.0, 2.0);
    let b = mk32(-1.0, 3.0);
    let c = a * b;
    assert_eq!(c.re, a.re * b.re - a.im * b.im);
    assert_eq!(c.im, a.re * b.im + a.im * b.re);
}

// [num::Complex.4]
#[test]
fn div_complex_uses_formula_with_abs_squared() {
    let a = mk(1.0, 2.0);
    let b = mk(3.0, 4.0);
    let d = b.abs_squared();
    let c = a / b;
    assert_eq!(c.re, (a.re * b.re + a.im * b.im) / d);
    assert_eq!(c.im, (a.im * b.re - a.re * b.im) / d);
}

// [num::Complex.4]
#[test]
fn div_complex_by_one_returns_same_value() {
    let a = mk(3.0, 4.0);
    let one = Complex::<f64>::ONE;
    let d = one.abs_squared();
    let c = a / one;
    assert_eq!(c.re, (a.re * one.re + a.im * one.im) / d);
    assert_eq!(c.im, (a.im * one.re - a.re * one.im) / d);
}

// [num::Complex.4]
#[test]
fn div_complex_f32() {
    let a = mk32(5.0, 1.0);
    let b = mk32(2.0, -3.0);
    let d = b.abs_squared();
    let c = a / b;
    assert_eq!(c.re, (a.re * b.re + a.im * b.im) / d);
    assert_eq!(c.im, (a.im * b.re - a.re * b.im) / d);
}

// [num::Complex.5]
#[test]
fn mul_scalar_applies_mul_to_re_and_im() {
    let a = mk(2.0, 3.0);
    let k = 4.0f64;
    let c = a * k;
    assert_eq!(c.re, a.re * k);
    assert_eq!(c.im, a.im * k);

    let a = mk(-1.0, 5.0);
    let k = -2.0f64;
    let c = a * k;
    assert_eq!(c.re, a.re * k);
    assert_eq!(c.im, a.im * k);

    let a = mk32(1.5, -2.5);
    let k = 3.0f32;
    let c = a * k;
    assert_eq!(c.re, a.re * k);
    assert_eq!(c.im, a.im * k);
}

// [num::Complex.5]
#[test]
fn div_scalar_applies_div_to_re_and_im() {
    let a = mk(6.0, 9.0);
    let k = 3.0f64;
    let c = a / k;
    assert_eq!(c.re, a.re / k);
    assert_eq!(c.im, a.im / k);

    let a = mk(-4.0, 8.0);
    let k = 2.0f64;
    let c = a / k;
    assert_eq!(c.re, a.re / k);
    assert_eq!(c.im, a.im / k);

    let a = mk32(5.0, -10.0);
    let k = 5.0f32;
    let c = a / k;
    assert_eq!(c.re, a.re / k);
    assert_eq!(c.im, a.im / k);
}

// [num::Complex.6]
#[test]
fn add_assign_matches_add() {
    let a = mk(1.0, 2.0);
    let b = mk(3.0, 4.0);
    let mut c = a;
    c += b;
    assert_eq!(c, a + b);
}

// [num::Complex.6]
#[test]
fn sub_assign_matches_sub() {
    let a = mk(5.0, 7.0);
    let b = mk(2.0, 3.0);
    let mut c = a;
    c -= b;
    assert_eq!(c, a - b);
}

// [num::Complex.6]
#[test]
fn mul_assign_complex_matches_mul() {
    let a = mk(1.0, 2.0);
    let b = mk(3.0, 4.0);
    let mut c = a;
    c *= b;
    assert_eq!(c, a * b);
}

// [num::Complex.6]
#[test]
fn div_assign_complex_matches_div() {
    let a = mk(1.0, 2.0);
    let b = mk(3.0, 4.0);
    let mut c = a;
    c /= b;
    assert_eq!(c, a / b);
}

// [num::Complex.6]
#[test]
fn mul_assign_scalar_matches_mul_scalar() {
    let a = mk(2.0, 3.0);
    let k = 4.0f64;
    let mut c = a;
    c *= k;
    assert_eq!(c, a * k);
}

// [num::Complex.6]
#[test]
fn div_assign_scalar_matches_div_scalar() {
    let a = mk(6.0, 9.0);
    let k = 3.0f64;
    let mut c = a;
    c /= k;
    assert_eq!(c, a / k);
}

// [num::Complex.7]
#[test]
fn neg_negates_re_and_im() {
    let a = mk(3.0, 4.0);
    let c = -a;
    assert_eq!(c.re, -a.re);
    assert_eq!(c.im, -a.im);

    let a = mk(-1.5, 2.5);
    let c = -a;
    assert_eq!(c.re, -a.re);
    assert_eq!(c.im, -a.im);

    let a = mk(0.0, 0.0);
    let c = -a;
    assert_eq!(c.re, -a.re);
    assert_eq!(c.im, -a.im);
}

// [num::Complex.7]
#[test]
fn neg_f32_negates_re_and_im() {
    let a = mk32(5.0, -3.0);
    let c = -a;
    assert_eq!(c.re, -a.re);
    assert_eq!(c.im, -a.im);
}
