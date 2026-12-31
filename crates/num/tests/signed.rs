use num::Signed;

fn assert_signed<T: Signed>() {}

// [num::Signed.1]
#[test]
fn signed_types_implement_signed() {
    assert_signed::<i8>();
    assert_signed::<i16>();
    assert_signed::<i32>();
    assert_signed::<i64>();
    assert_signed::<isize>();
    assert_signed::<f32>();
    assert_signed::<f64>();
}

// [num::Signed::NEG_ONE.1]
#[test]
fn neg_one_is_negative_one() {
    assert_eq!(<i8 as Signed>::NEG_ONE, -1i8);
    assert_eq!(<i16 as Signed>::NEG_ONE, -1i16);
    assert_eq!(<i32 as Signed>::NEG_ONE, -1i32);
    assert_eq!(<i64 as Signed>::NEG_ONE, -1i64);
    assert_eq!(<isize as Signed>::NEG_ONE, -1isize);
    assert_eq!(<f32 as Signed>::NEG_ONE, -1.0f32);
    assert_eq!(<f64 as Signed>::NEG_ONE, -1.0f64);
}

// [num::Signed::abs.1]
#[test]
fn abs_matches_primitive() {
    assert_eq!(Signed::abs(-5i8), (-5i8).abs());
    assert_eq!(Signed::abs(5i8), 5i8.abs());
    assert_eq!(Signed::abs(0i8), 0i8.abs());
    assert_eq!(Signed::abs(-100i16), (-100i16).abs());
    assert_eq!(Signed::abs(100i16), 100i16.abs());
    assert_eq!(Signed::abs(-1000i32), (-1000i32).abs());
    assert_eq!(Signed::abs(1000i32), 1000i32.abs());
    assert_eq!(Signed::abs(0i32), 0i32.abs());
    assert_eq!(Signed::abs(-1_000_000i64), (-1_000_000i64).abs());
    assert_eq!(Signed::abs(1_000_000i64), 1_000_000i64.abs());
    assert_eq!(Signed::abs(-42isize), (-42isize).abs());
    assert_eq!(Signed::abs(42isize), 42isize.abs());

    assert_eq!(Signed::abs(-3.5f32), (-3.5f32).abs());
    assert_eq!(Signed::abs(3.5f32), 3.5f32.abs());
    assert_eq!(Signed::abs(-0.0f32), (-0.0f32).abs());
    assert_eq!(Signed::abs(0.0f32), 0.0f32.abs());
    assert_eq!(Signed::abs(-3.5f64), (-3.5f64).abs());
    assert_eq!(Signed::abs(3.5f64), 3.5f64.abs());
    assert_eq!(Signed::abs(-0.0f64), (-0.0f64).abs());
    assert_eq!(Signed::abs(0.0f64), 0.0f64.abs());

    assert!(Signed::abs(f32::NAN).is_nan());
    assert!(Signed::abs(f64::NAN).is_nan());
}

// [num::Signed::sign.1]
#[test]
fn sign_returns_neg_one_zero_or_one_for_integers() {
    assert_eq!(Signed::sign(-5i32), -1i32);
    assert_eq!(Signed::sign(-1i32), -1i32);
    assert_eq!(Signed::sign(0i32), 0i32);
    assert_eq!(Signed::sign(1i32), 1i32);
    assert_eq!(Signed::sign(5i32), 1i32);

    assert_eq!(Signed::sign(-1i8), -1i8);
    assert_eq!(Signed::sign(0i8), 0i8);
    assert_eq!(Signed::sign(1i8), 1i8);

    assert_eq!(Signed::sign(-1i16), -1i16);
    assert_eq!(Signed::sign(0i16), 0i16);
    assert_eq!(Signed::sign(1i16), 1i16);

    assert_eq!(Signed::sign(-1i64), -1i64);
    assert_eq!(Signed::sign(0i64), 0i64);
    assert_eq!(Signed::sign(1i64), 1i64);

    assert_eq!(Signed::sign(-1isize), -1isize);
    assert_eq!(Signed::sign(0isize), 0isize);
    assert_eq!(Signed::sign(1isize), 1isize);
}

// [num::Signed::sign.1]
#[test]
fn sign_returns_neg_one_zero_or_one_for_floats() {
    assert_eq!(Signed::sign(-2.5f32), -1.0f32);
    assert_eq!(Signed::sign(-0.001f32), -1.0f32);
    assert_eq!(Signed::sign(0.001f32), 1.0f32);
    assert_eq!(Signed::sign(2.5f32), 1.0f32);

    assert_eq!(Signed::sign(-2.5f64), -1.0f64);
    assert_eq!(Signed::sign(-0.001f64), -1.0f64);
    assert_eq!(Signed::sign(0.001f64), 1.0f64);
    assert_eq!(Signed::sign(2.5f64), 1.0f64);
}

// [num::Signed::sign.2]
#[test]
fn sign_returns_zero_for_float_zeros() {
    assert_eq!(Signed::sign(0.0f32), 0.0f32);
    assert_eq!(Signed::sign(-0.0f32), 0.0f32);
    assert_eq!(Signed::sign(0.0f64), 0.0f64);
    assert_eq!(Signed::sign(-0.0f64), 0.0f64);
}

// [num::Signed::sign.3]
#[test]
fn sign_returns_nan_for_float_nan() {
    assert!(Signed::sign(f32::NAN).is_nan());
    assert!(Signed::sign(f64::NAN).is_nan());
}

// [num::Signed::is_negative.1]
#[test]
fn is_negative_returns_true_only_when_less_than_zero() {
    assert!(Signed::is_negative(-1i32));
    assert!(Signed::is_negative(-100i32));
    assert!(!Signed::is_negative(0i32));
    assert!(!Signed::is_negative(1i32));

    assert!(Signed::is_negative(-1i8));
    assert!(!Signed::is_negative(0i8));
    assert!(!Signed::is_negative(1i8));

    assert!(Signed::is_negative(-1i16));
    assert!(!Signed::is_negative(0i16));
    assert!(!Signed::is_negative(1i16));

    assert!(Signed::is_negative(-1i64));
    assert!(!Signed::is_negative(0i64));
    assert!(!Signed::is_negative(1i64));

    assert!(Signed::is_negative(-1isize));
    assert!(!Signed::is_negative(0isize));
    assert!(!Signed::is_negative(1isize));

    assert!(Signed::is_negative(-1.0f32));
    assert!(!Signed::is_negative(0.0f32));
    assert!(!Signed::is_negative(-0.0f32));
    assert!(!Signed::is_negative(1.0f32));

    assert!(Signed::is_negative(-1.0f64));
    assert!(!Signed::is_negative(0.0f64));
    assert!(!Signed::is_negative(-0.0f64));
    assert!(!Signed::is_negative(1.0f64));
}

// [num::Signed::copysign.1]
#[test]
fn copysign_float_matches_primitive() {
    assert_eq!(Signed::copysign(3.0f32, 1.0f32), (3.0f32).copysign(1.0f32));
    assert_eq!(
        Signed::copysign(3.0f32, -1.0f32),
        (3.0f32).copysign(-1.0f32)
    );
    assert_eq!(
        Signed::copysign(-3.0f32, 1.0f32),
        (-3.0f32).copysign(1.0f32)
    );
    assert_eq!(
        Signed::copysign(-3.0f32, -1.0f32),
        (-3.0f32).copysign(-1.0f32)
    );
    assert_eq!(Signed::copysign(3.0f32, 0.0f32), (3.0f32).copysign(0.0f32));
    assert_eq!(
        Signed::copysign(3.0f32, -0.0f32),
        (3.0f32).copysign(-0.0f32)
    );

    assert_eq!(Signed::copysign(3.0f64, 1.0f64), (3.0f64).copysign(1.0f64));
    assert_eq!(
        Signed::copysign(3.0f64, -1.0f64),
        (3.0f64).copysign(-1.0f64)
    );
    assert_eq!(
        Signed::copysign(-3.0f64, 1.0f64),
        (-3.0f64).copysign(1.0f64)
    );
    assert_eq!(
        Signed::copysign(-3.0f64, -1.0f64),
        (-3.0f64).copysign(-1.0f64)
    );

    assert!(Signed::copysign(f32::NAN, 1.0f32).is_nan());
    assert!(Signed::copysign(f32::NAN, -1.0f32).is_nan());
    assert!(Signed::copysign(f64::NAN, 1.0f64).is_nan());
    assert!(Signed::copysign(f64::NAN, -1.0f64).is_nan());
}

// [num::Signed::copysign.2]
#[test]
fn copysign_integer_returns_abs_with_sign_of_other() {
    // other < 0: returns -self.abs()
    assert_eq!(Signed::copysign(5i32, -1i32), -5i32);
    assert_eq!(Signed::copysign(-5i32, -1i32), -5i32);
    assert_eq!(Signed::copysign(0i32, -1i32), 0i32);

    // other >= 0: returns self.abs()
    assert_eq!(Signed::copysign(5i32, 1i32), 5i32);
    assert_eq!(Signed::copysign(-5i32, 1i32), 5i32);
    assert_eq!(Signed::copysign(0i32, 0i32), 0i32);
    assert_eq!(Signed::copysign(-5i32, 0i32), 5i32);

    // Other integer types
    assert_eq!(Signed::copysign(10i8, -1i8), -10i8);
    assert_eq!(Signed::copysign(-10i8, -1i8), -10i8);
    assert_eq!(Signed::copysign(10i8, 1i8), 10i8);
    assert_eq!(Signed::copysign(-10i8, 1i8), 10i8);

    assert_eq!(Signed::copysign(100i16, -1i16), -100i16);
    assert_eq!(Signed::copysign(-100i16, 1i16), 100i16);

    assert_eq!(Signed::copysign(1_000i64, -1i64), -1_000i64);
    assert_eq!(Signed::copysign(-1_000i64, 1i64), 1_000i64);
    assert_eq!(Signed::copysign(-1_000i64, 0i64), 1_000i64);

    assert_eq!(Signed::copysign(42isize, -1isize), -42isize);
    assert_eq!(Signed::copysign(-42isize, 1isize), 42isize);
    assert_eq!(Signed::copysign(-42isize, 0isize), 42isize);
}
