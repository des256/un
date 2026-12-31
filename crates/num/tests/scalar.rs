use num::Scalar;

fn assert_scalar<T: Scalar>() {}

// [num::Scalar.1]
#[test]
fn all_primitives_implement_scalar() {
    assert_scalar::<u8>();
    assert_scalar::<u16>();
    assert_scalar::<u32>();
    assert_scalar::<u64>();
    assert_scalar::<usize>();
    assert_scalar::<i8>();
    assert_scalar::<i16>();
    assert_scalar::<i32>();
    assert_scalar::<i64>();
    assert_scalar::<isize>();
    assert_scalar::<f32>();
    assert_scalar::<f64>();
}

// [num::Scalar::ZERO.1]
#[test]
fn zero_is_zero() {
    assert_eq!(<u8 as Scalar>::ZERO, 0u8);
    assert_eq!(<u16 as Scalar>::ZERO, 0u16);
    assert_eq!(<u32 as Scalar>::ZERO, 0u32);
    assert_eq!(<u64 as Scalar>::ZERO, 0u64);
    assert_eq!(<usize as Scalar>::ZERO, 0usize);
    assert_eq!(<i8 as Scalar>::ZERO, 0i8);
    assert_eq!(<i16 as Scalar>::ZERO, 0i16);
    assert_eq!(<i32 as Scalar>::ZERO, 0i32);
    assert_eq!(<i64 as Scalar>::ZERO, 0i64);
    assert_eq!(<isize as Scalar>::ZERO, 0isize);
    assert_eq!(<f32 as Scalar>::ZERO, 0.0f32);
    assert_eq!(<f64 as Scalar>::ZERO, 0.0f64);
}

// [num::Scalar::ONE.1]
#[test]
fn one_is_one() {
    assert_eq!(<u8 as Scalar>::ONE, 1u8);
    assert_eq!(<u16 as Scalar>::ONE, 1u16);
    assert_eq!(<u32 as Scalar>::ONE, 1u32);
    assert_eq!(<u64 as Scalar>::ONE, 1u64);
    assert_eq!(<usize as Scalar>::ONE, 1usize);
    assert_eq!(<i8 as Scalar>::ONE, 1i8);
    assert_eq!(<i16 as Scalar>::ONE, 1i16);
    assert_eq!(<i32 as Scalar>::ONE, 1i32);
    assert_eq!(<i64 as Scalar>::ONE, 1i64);
    assert_eq!(<isize as Scalar>::ONE, 1isize);
    assert_eq!(<f32 as Scalar>::ONE, 1.0f32);
    assert_eq!(<f64 as Scalar>::ONE, 1.0f64);
}

// [num::Scalar::TWO.1]
#[test]
fn two_is_two() {
    assert_eq!(<u8 as Scalar>::TWO, 2u8);
    assert_eq!(<u16 as Scalar>::TWO, 2u16);
    assert_eq!(<u32 as Scalar>::TWO, 2u32);
    assert_eq!(<u64 as Scalar>::TWO, 2u64);
    assert_eq!(<usize as Scalar>::TWO, 2usize);
    assert_eq!(<i8 as Scalar>::TWO, 2i8);
    assert_eq!(<i16 as Scalar>::TWO, 2i16);
    assert_eq!(<i32 as Scalar>::TWO, 2i32);
    assert_eq!(<i64 as Scalar>::TWO, 2i64);
    assert_eq!(<isize as Scalar>::TWO, 2isize);
    assert_eq!(<f32 as Scalar>::TWO, 2.0f32);
    assert_eq!(<f64 as Scalar>::TWO, 2.0f64);
}

// [num::Scalar::MIN.1]
#[test]
fn min_const_is_smallest_finite() {
    assert_eq!(<u8 as Scalar>::MIN, u8::MIN);
    assert_eq!(<u16 as Scalar>::MIN, u16::MIN);
    assert_eq!(<u32 as Scalar>::MIN, u32::MIN);
    assert_eq!(<u64 as Scalar>::MIN, u64::MIN);
    assert_eq!(<usize as Scalar>::MIN, usize::MIN);
    assert_eq!(<i8 as Scalar>::MIN, i8::MIN);
    assert_eq!(<i16 as Scalar>::MIN, i16::MIN);
    assert_eq!(<i32 as Scalar>::MIN, i32::MIN);
    assert_eq!(<i64 as Scalar>::MIN, i64::MIN);
    assert_eq!(<isize as Scalar>::MIN, isize::MIN);
    assert_eq!(<f32 as Scalar>::MIN, f32::MIN);
    assert_eq!(<f64 as Scalar>::MIN, f64::MIN);
}

// [num::Scalar::MAX.1]
#[test]
fn max_const_is_largest_finite() {
    assert_eq!(<u8 as Scalar>::MAX, u8::MAX);
    assert_eq!(<u16 as Scalar>::MAX, u16::MAX);
    assert_eq!(<u32 as Scalar>::MAX, u32::MAX);
    assert_eq!(<u64 as Scalar>::MAX, u64::MAX);
    assert_eq!(<usize as Scalar>::MAX, usize::MAX);
    assert_eq!(<i8 as Scalar>::MAX, i8::MAX);
    assert_eq!(<i16 as Scalar>::MAX, i16::MAX);
    assert_eq!(<i32 as Scalar>::MAX, i32::MAX);
    assert_eq!(<i64 as Scalar>::MAX, i64::MAX);
    assert_eq!(<isize as Scalar>::MAX, isize::MAX);
    assert_eq!(<f32 as Scalar>::MAX, f32::MAX);
    assert_eq!(<f64 as Scalar>::MAX, f64::MAX);
}

// [num::Scalar::clamp_gl.1]
#[test]
fn clamp_gl_below_lo_returns_lo() {
    // self < lo: first branch picks lo; then hi >= lo so returns lo
    assert_eq!(0i32.clamp_gl(1, 10), 1i32);
    assert_eq!((-15i32).clamp_gl(-10, -1), -10i32);
    assert_eq!(0u8.clamp_gl(10, 20), 10u8);
    assert_eq!(0.5f32.clamp_gl(1.0, 2.0), 1.0f32);
    assert_eq!(0.5f64.clamp_gl(1.0, 2.0), 1.0f64);
}

// [num::Scalar::clamp_gl.1]
#[test]
fn clamp_gl_in_range_returns_self() {
    // lo <= self <= hi: first branch keeps self; second branch keeps self
    assert_eq!(5i32.clamp_gl(1, 10), 5i32);
    assert_eq!((-5i32).clamp_gl(-10, -1), -5i32);
    assert_eq!(15u8.clamp_gl(10, 20), 15u8);
    assert_eq!(1.5f32.clamp_gl(1.0, 2.0), 1.5f32);
    assert_eq!(1.5f64.clamp_gl(1.0, 2.0), 1.5f64);
}

// [num::Scalar::clamp_gl.1]
#[test]
fn clamp_gl_above_hi_returns_hi() {
    // self > hi: first branch keeps self; second branch picks hi because hi < self
    assert_eq!(15i32.clamp_gl(1, 10), 10i32);
    assert_eq!(0i32.clamp_gl(-10, -1), -1i32);
    assert_eq!(25u8.clamp_gl(10, 20), 20u8);
    assert_eq!(2.5f32.clamp_gl(1.0, 2.0), 2.0f32);
    assert_eq!(2.5f64.clamp_gl(1.0, 2.0), 2.0f64);
}

// [num::Scalar::clamp_gl.1]
#[test]
fn clamp_gl_at_lo_boundary_returns_lo() {
    // self == lo: lo < lo is false, so a = lo; hi < lo is false, returns lo
    assert_eq!(1i32.clamp_gl(1, 10), 1i32);
    assert_eq!(10u8.clamp_gl(10, 20), 10u8);
    assert_eq!(1.0f32.clamp_gl(1.0, 2.0), 1.0f32);
    assert_eq!(1.0f64.clamp_gl(1.0, 2.0), 1.0f64);
}

// [num::Scalar::clamp_gl.1]
#[test]
fn clamp_gl_at_hi_boundary_returns_hi() {
    // self == hi: a = self = hi; hi < hi is false, returns hi
    assert_eq!(10i32.clamp_gl(1, 10), 10i32);
    assert_eq!(20u8.clamp_gl(10, 20), 20u8);
    assert_eq!(2.0f32.clamp_gl(1.0, 2.0), 2.0f32);
    assert_eq!(2.0f64.clamp_gl(1.0, 2.0), 2.0f64);
}

// [num::Scalar::clamp_gl.2]
#[test]
fn clamp_gl_no_panic_when_lo_gt_hi() {
    let _ = 5i32.clamp_gl(10, 1);
    let _ = 5u8.clamp_gl(20, 10);
    let _ = 5.0f32.clamp_gl(10.0, 1.0);
    let _ = 5.0f64.clamp_gl(10.0, 1.0);
    let _ = (-5i32).clamp_gl(0, -10);
}

// [num.2]
#[test]
fn operators_behave_as_primitive_operators() {
    fn check<T: Scalar>(a: T, b: T, add: T, sub: T, mul: T, div: T, rem: T) {
        assert_eq!(a + b, add, "add");
        assert_eq!(a - b, sub, "sub");
        assert_eq!(a * b, mul, "mul");
        assert_eq!(a / b, div, "div");
        assert_eq!(a % b, rem, "rem");

        let mut v = a;
        v += b;
        assert_eq!(v, add, "add_assign");

        let mut v = a;
        v -= b;
        assert_eq!(v, sub, "sub_assign");

        let mut v = a;
        v *= b;
        assert_eq!(v, mul, "mul_assign");

        let mut v = a;
        v /= b;
        assert_eq!(v, div, "div_assign");

        let mut v = a;
        v %= b;
        assert_eq!(v, rem, "rem_assign");
    }

    check::<u32>(10, 3, 13, 7, 30, 3, 1);
    check::<i32>(10, 3, 13, 7, 30, 3, 1);
    // 7.0 / 2.0 = 3.5 and 7.0 % 2.0 = 1.0, both exact in IEEE 754
    check::<f32>(7.0, 2.0, 9.0, 5.0, 14.0, 3.5, 1.0);
    check::<f64>(7.0, 2.0, 9.0, 5.0, 14.0, 3.5, 1.0);

    // Sum and Product (required by Scalar)
    let sum: i32 = [3i32, 4, 5].iter().copied().sum();
    assert_eq!(sum, 12);
    let product: i32 = [2i32, 3, 4].iter().copied().product();
    assert_eq!(product, 24);
    let sum: f64 = [1.0f64, 2.0, 3.0].iter().copied().sum();
    assert_eq!(sum, 6.0);
    let product: f64 = [2.0f64, 3.0, 4.0].iter().copied().product();
    assert_eq!(product, 24.0);
}
