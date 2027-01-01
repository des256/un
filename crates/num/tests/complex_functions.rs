use num::Complex;

fn mk(re: f64, im: f64) -> Complex<f64> {
    Complex { re, im }
}

fn mk32(re: f32, im: f32) -> Complex<f32> {
    Complex { re, im }
}

// [num::Complex::exp.1]
#[test]
fn exp_returns_from_polar_re_exp_im() {
    let z = mk(1.0, 2.0);
    assert_eq!(z.exp(), Complex::from_polar(z.re.exp(), z.im));

    let z = mk(-1.5, 0.5);
    assert_eq!(z.exp(), Complex::from_polar(z.re.exp(), z.im));

    let z = mk(0.0, 0.0);
    assert_eq!(z.exp(), Complex::from_polar(z.re.exp(), z.im));

    let z = mk(0.0, std::f64::consts::PI);
    assert_eq!(z.exp(), Complex::from_polar(z.re.exp(), z.im));

    let z = mk(3.0, -1.0);
    assert_eq!(z.exp(), Complex::from_polar(z.re.exp(), z.im));

    let z = mk32(1.0, 1.5);
    assert_eq!(z.exp(), Complex::from_polar(z.re.exp(), z.im));

    let z = mk32(-2.0, 0.0);
    assert_eq!(z.exp(), Complex::from_polar(z.re.exp(), z.im));
}

// [num::Complex::exp.1]
#[test]
fn exp_re_part_is_re_exp_times_cos_im() {
    let z = mk(2.0, 1.0);
    let result = z.exp();
    let expected = Complex::from_polar(z.re.exp(), z.im);
    assert_eq!(result.re, expected.re);
    assert_eq!(result.im, expected.im);
}

// [num::Complex::ln.1]
#[test]
fn ln_re_is_abs_ln_im_is_arg() {
    let z = mk(1.0, 0.0);
    let w = z.ln();
    assert_eq!(w.re, z.abs().ln());
    assert_eq!(w.im, z.arg());

    let z = mk(0.0, 1.0);
    let w = z.ln();
    assert_eq!(w.re, z.abs().ln());
    assert_eq!(w.im, z.arg());

    let z = mk(3.0, 4.0);
    let w = z.ln();
    assert_eq!(w.re, z.abs().ln());
    assert_eq!(w.im, z.arg());

    let z = mk(-1.0, 0.0);
    let w = z.ln();
    assert_eq!(w.re, z.abs().ln());
    assert_eq!(w.im, z.arg());

    let z = mk(2.5, -2.5);
    let w = z.ln();
    assert_eq!(w.re, z.abs().ln());
    assert_eq!(w.im, z.arg());

    let z = mk32(3.0, 4.0);
    let w = z.ln();
    assert_eq!(w.re, z.abs().ln());
    assert_eq!(w.im, z.arg());
}

// [num::Complex::sqrt.1]
#[test]
fn sqrt_returns_from_polar_abs_sqrt_arg_half() {
    let z = mk(4.0, 0.0);
    assert_eq!(z.sqrt(), Complex::from_polar(z.abs().sqrt(), z.arg() / 2.0));

    let z = mk(3.0, 4.0);
    assert_eq!(z.sqrt(), Complex::from_polar(z.abs().sqrt(), z.arg() / 2.0));

    let z = mk(-1.0, 0.0);
    assert_eq!(z.sqrt(), Complex::from_polar(z.abs().sqrt(), z.arg() / 2.0));

    let z = mk(0.0, 4.0);
    assert_eq!(z.sqrt(), Complex::from_polar(z.abs().sqrt(), z.arg() / 2.0));

    let z = mk(-3.0, -4.0);
    assert_eq!(z.sqrt(), Complex::from_polar(z.abs().sqrt(), z.arg() / 2.0));

    let z = mk32(3.0, 4.0);
    assert_eq!(z.sqrt(), Complex::from_polar(z.abs().sqrt(), z.arg() / 2.0));

    let z = mk32(-9.0, 0.0);
    assert_eq!(z.sqrt(), Complex::from_polar(z.abs().sqrt(), z.arg() / 2.0));
}

// [num::Complex::powf.1]
#[test]
fn powf_returns_from_polar_abs_powf_n_arg_times_n() {
    let z = mk(3.0, 4.0);
    let n = 2.0f64;
    assert_eq!(z.powf(n), Complex::from_polar(z.abs().powf(n), z.arg() * n));

    let z = mk(1.0, 1.0);
    let n = 0.5f64;
    assert_eq!(z.powf(n), Complex::from_polar(z.abs().powf(n), z.arg() * n));

    let z = mk(2.0, 0.0);
    let n = 3.0f64;
    assert_eq!(z.powf(n), Complex::from_polar(z.abs().powf(n), z.arg() * n));

    let z = mk(3.0, 4.0);
    let n = 0.0f64;
    assert_eq!(z.powf(n), Complex::from_polar(z.abs().powf(n), z.arg() * n));

    let z = mk(3.0, 4.0);
    let n = 1.0f64;
    assert_eq!(z.powf(n), Complex::from_polar(z.abs().powf(n), z.arg() * n));

    let z = mk(-1.0, 0.0);
    let n = 2.0f64;
    assert_eq!(z.powf(n), Complex::from_polar(z.abs().powf(n), z.arg() * n));

    let z = mk32(3.0, 4.0);
    let n = 2.0f32;
    assert_eq!(z.powf(n), Complex::from_polar(z.abs().powf(n), z.arg() * n));

    let z = mk(1.5, -2.5);
    let n = -1.0f64;
    assert_eq!(z.powf(n), Complex::from_polar(z.abs().powf(n), z.arg() * n));
}
