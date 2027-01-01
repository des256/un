//! The methods and operators of `num` on symbolic values. Every entry adds one step
//! with the operator or intrinsic of the same name; nothing here computes.

use {
    crate::{
        ScalarElement,
        kernel::{Operand, Sym, SymOption},
    },
    num::{
        Complex, Float, Integer, Mat2x2, Mat3x3, Mat4x4, Quat, Scalar, Signed, Vec2, Vec3, Vec4,
    },
    std::ops::{Add, BitAnd, BitOr, BitXor, Div, Mul, Neg, Not, Rem, Shl, Shr, Sub},
};

// `name(argument: Type, ...) -> Type;` is a method that takes `self` and the arguments,
// each as a symbolic value or as a host value, and returns a symbolic value.
macro_rules! methods {
    ($($name:ident($($arg:ident: $at:ty),*) -> $ret:ty;)*) => {$(
        pub fn $name(self $(, $arg: impl Operand<'k, $at>)*) -> Sym<'k, $ret> { todo!() }
    )*};
}

// As `methods!`, for a method that returns two values.
macro_rules! pairs {
    ($($name:ident($($arg:ident: $at:ty),*) -> ($a:ty, $b:ty);)*) => {$(
        pub fn $name(self $(, $arg: impl Operand<'k, $at>)*) -> (Sym<'k, $a>, Sym<'k, $b>) {
            todo!()
        }
    )*};
}

// As `methods!`, for a method of `num` that returns an `Option`.
macro_rules! checks {
    ($($name:ident($($arg:ident: $at:ty),*) -> $ret:ty;)*) => {$(
        pub fn $name(self $(, $arg: impl Operand<'k, $at>)*) -> SymOption<'k, $ret> { todo!() }
    )*};
}

// `name(first: Type, argument: Type, ...);` is an associated function that returns `Self`.
// Its first argument is a symbolic value; the others are symbolic or host values.
macro_rules! constructors {
    ($($name:ident($first:ident: $ft:ty $(, $arg:ident: $at:ty)*);)*) => {$(
        pub fn $name($first: Sym<'k, $ft> $(, $arg: impl Operand<'k, $at>)*) -> Self { todo!() }
    )*};
}

// `name => Type;` is a method that returns the field, component or column of that name.
macro_rules! fields {
    ($($name:ident => $ret:ty;)*) => {$(
        pub fn $name(self) -> Sym<'k, $ret> { todo!() }
    )*};
}

// `Bound; Left, Right => Output; Trait method ...` implements each operator for a symbolic
// left operand with a symbolic right operand and with a host right operand.
macro_rules! operators {
    ($bound:path; $lhs:ty, $rhs:ty => $out:ty; $($op:ident $f:ident)*) => {$(
        impl<'k, T: $bound + ScalarElement> $op<Sym<'k, $rhs>> for Sym<'k, $lhs> {
            type Output = Sym<'k, $out>;

            fn $f(self, other: Sym<'k, $rhs>) -> Sym<'k, $out> { todo!() }
        }

        impl<'k, T: $bound + ScalarElement> $op<$rhs> for Sym<'k, $lhs> {
            type Output = Sym<'k, $out>;

            fn $f(self, other: $rhs) -> Sym<'k, $out> { todo!() }
        }
    )*};
}

macro_rules! negation {
    ($bound:path; $($t:ty)*) => {$(
        impl<'k, T: $bound + ScalarElement> Neg for Sym<'k, $t> {
            type Output = Self;

            fn neg(self) -> Self { todo!() }
        }
    )*};
}

// Scalars

impl<'k, T: Scalar + ScalarElement> Sym<'k, T> {
    methods! {
        clamp_gl(lo: T, hi: T) -> T;
        equals(other: T) -> bool;
        differs(other: T) -> bool;
        less(other: T) -> bool;
        less_or_equal(other: T) -> bool;
        greater(other: T) -> bool;
        greater_or_equal(other: T) -> bool;
    }
}

impl<'k, T: Signed + ScalarElement> Sym<'k, T> {
    methods! {
        abs() -> T;
        sign() -> T;
        is_negative() -> bool;
        copysign(other: T) -> T;
    }
}

impl<'k, T: Integer + ScalarElement> Sym<'k, T> {
    methods! {
        count_ones() -> u32;
        leading_zeros() -> u32;
        trailing_zeros() -> u32;
        reverse_bits() -> T;
        swap_bytes() -> T;
        rotate_left(n: u32) -> T;
        rotate_right(n: u32) -> T;
        extract_bits(offset: u32, count: u32) -> T;
        insert_bits(other: T, offset: u32, count: u32) -> T;
        wrapping_add(other: T) -> T;
        wrapping_sub(other: T) -> T;
        wrapping_mul(other: T) -> T;
        saturating_add(other: T) -> T;
        saturating_sub(other: T) -> T;
        saturating_mul(other: T) -> T;
        pow(n: u32) -> T;
        div_euclid(other: T) -> T;
        rem_euclid(other: T) -> T;
        ilog2() -> u32;
        isqrt() -> T;
    }

    checks! {
        checked_add(other: T) -> T;
        checked_sub(other: T) -> T;
        checked_mul(other: T) -> T;
        checked_div(other: T) -> T;
        checked_rem(other: T) -> T;
    }

    pairs! {
        overflowing_add(other: T) -> (T, bool);
        overflowing_sub(other: T) -> (T, bool);
        overflowing_mul(other: T) -> (T, bool);
    }
}

impl<'k, T: Float + ScalarElement> Sym<'k, T> {
    methods! {
        min(other: T) -> T;
        max(other: T) -> T;
        clamp(lo: T, hi: T) -> T;
        is_nan() -> bool;
        is_infinite() -> bool;
        is_finite() -> bool;
        floor() -> T;
        ceil() -> T;
        round() -> T;
        round_even() -> T;
        trunc() -> T;
        fract() -> T;
        fract_gl() -> T;
        modulo(other: T) -> T;
        sqrt() -> T;
        inverse_sqrt() -> T;
        cbrt() -> T;
        recip() -> T;
        powi(n: i32) -> T;
        powf(other: T) -> T;
        exp() -> T;
        exp2() -> T;
        exp_m1() -> T;
        ln() -> T;
        log2() -> T;
        log10() -> T;
        ln_1p() -> T;
        sin() -> T;
        cos() -> T;
        tan() -> T;
        asin() -> T;
        acos() -> T;
        atan() -> T;
        atan2(other: T) -> T;
        sinh() -> T;
        cosh() -> T;
        tanh() -> T;
        asinh() -> T;
        acosh() -> T;
        atanh() -> T;
        to_radians() -> T;
        to_degrees() -> T;
        mul_add(a: T, b: T) -> T;
        hypot(other: T) -> T;
        mix(other: T, t: T) -> T;
        step(edge: T) -> T;
        smoothstep(lo: T, hi: T) -> T;
        saturate() -> T;
    }

    pairs! {
        sin_cos() -> (T, T);
    }
}

impl<'k, T: Float + ScalarElement> Sym<'k, T>
where
    T::Bits: ScalarElement,
{
    methods! {
        to_bits() -> T::Bits;
    }

    constructors! {
        from_bits(n: T::Bits);
    }
}

impl<'k> Sym<'k, bool> {
    methods! {
        and(other: bool) -> bool;
        or(other: bool) -> bool;
    }
}

operators!(Scalar; T, T => T; Add add Sub sub Mul mul Div div Rem rem);
negation!(Signed; T);

/// The scalars that have the bit operators: `bool` and the integers.
pub trait Bits: ScalarElement {}

macro_rules! bits {
    ($($t:ty)*) => {$(
        impl Bits for $t {}
    )*};
}

bits!(bool u8 u16 u32 u64 i8 i16 i32 i64);

macro_rules! bit_operators {
    ($($op:ident $f:ident)*) => {$(
        impl<'k, T: Bits, R: Operand<'k, T>> $op<R> for Sym<'k, T> {
            type Output = Self;

            fn $f(self, other: R) -> Self { todo!() }
        }
    )*};
}

bit_operators!(BitAnd bitand BitOr bitor BitXor bitxor);

impl<T: Bits> Not for Sym<'_, T> {
    type Output = Self;

    fn not(self) -> Self {
        todo!()
    }
}

impl<'k, T: Integer + ScalarElement, R: Operand<'k, u32>> Shl<R> for Sym<'k, T> {
    type Output = Self;

    fn shl(self, other: R) -> Self {
        todo!()
    }
}

impl<'k, T: Integer + ScalarElement, R: Operand<'k, u32>> Shr<R> for Sym<'k, T> {
    type Output = Self;

    fn shr(self, other: R) -> Self {
        todo!()
    }
}

// A host scalar as the left operand of a symbolic scalar.
macro_rules! host_left {
    ($($t:ty)*) => {$(
        host_left!(@ $t; Add add Sub sub Mul mul Div div Rem rem);
    )*};
    (@ $t:ty; $($op:ident $f:ident)*) => {$(
        impl<'k> $op<Sym<'k, $t>> for $t {
            type Output = Sym<'k, $t>;

            fn $f(self, other: Sym<'k, $t>) -> Sym<'k, $t> { todo!() }
        }
    )*};
}

host_left!(u8 u16 u32 u64 i8 i16 i32 i64 f32 f64);

// Vectors

macro_rules! vector {
    ($($v:ident)*) => {$(
        impl<'k, T: Scalar + ScalarElement> Sym<'k, $v<T>> {
            constructors! {
                splat(n: T);
                select(mask: $v<bool>, a: $v<T>, b: $v<T>);
            }

            methods! {
                dot(other: $v<T>) -> T;
                length_squared() -> T;
                distance_squared(other: $v<T>) -> T;
                min(other: $v<T>) -> $v<T>;
                max(other: $v<T>) -> $v<T>;
                clamp(lo: $v<T>, hi: $v<T>) -> $v<T>;
                clamp_gl(lo: $v<T>, hi: $v<T>) -> $v<T>;
                min_element() -> T;
                max_element() -> T;
                element_sum() -> T;
                element_product() -> T;
                eq_mask(other: $v<T>) -> $v<bool>;
                ne_mask(other: $v<T>) -> $v<bool>;
                lt_mask(other: $v<T>) -> $v<bool>;
                le_mask(other: $v<T>) -> $v<bool>;
                gt_mask(other: $v<T>) -> $v<bool>;
                ge_mask(other: $v<T>) -> $v<bool>;
            }
        }

        impl<'k, T: Signed + ScalarElement> Sym<'k, $v<T>> {
            methods! {
                abs() -> $v<T>;
                sign() -> $v<T>;
                copysign(other: $v<T>) -> $v<T>;
            }
        }

        impl<'k, T: Float + ScalarElement> Sym<'k, $v<T>> {
            methods! {
                fract_gl() -> $v<T>;
                length() -> T;
                distance(other: $v<T>) -> T;
                normalize() -> $v<T>;
                reflect(normal: $v<T>) -> $v<T>;
                refract(normal: $v<T>, eta: T) -> $v<T>;
                face_forward(incident: $v<T>, reference: $v<T>) -> $v<T>;
                project_onto(other: $v<T>) -> $v<T>;
                reject_from(other: $v<T>) -> $v<T>;
                angle_between(other: $v<T>) -> T;
                mix(other: $v<T>, t: T) -> $v<T>;
                step(edge: $v<T>) -> $v<T>;
                smoothstep(lo: $v<T>, hi: $v<T>) -> $v<T>;
                saturate() -> $v<T>;
                floor() -> $v<T>;
                ceil() -> $v<T>;
                round() -> $v<T>;
                round_even() -> $v<T>;
                trunc() -> $v<T>;
                fract() -> $v<T>;
                modulo(other: $v<T>) -> $v<T>;
                sqrt() -> $v<T>;
                inverse_sqrt() -> $v<T>;
                recip() -> $v<T>;
                powf(other: $v<T>) -> $v<T>;
                exp() -> $v<T>;
                exp2() -> $v<T>;
                exp_m1() -> $v<T>;
                ln() -> $v<T>;
                log2() -> $v<T>;
                sin() -> $v<T>;
                cos() -> $v<T>;
                tan() -> $v<T>;
                asin() -> $v<T>;
                acos() -> $v<T>;
                atan() -> $v<T>;
                atan2(other: $v<T>) -> $v<T>;
                sinh() -> $v<T>;
                cosh() -> $v<T>;
                tanh() -> $v<T>;
                asinh() -> $v<T>;
                acosh() -> $v<T>;
                atanh() -> $v<T>;
                to_radians() -> $v<T>;
                to_degrees() -> $v<T>;
                mul_add(a: $v<T>, b: $v<T>) -> $v<T>;
                is_nan() -> $v<bool>;
                is_finite() -> $v<bool>;
            }

            checks! {
                try_normalize() -> $v<T>;
            }
        }

        operators!(Scalar; $v<T>, $v<T> => $v<T>; Add add Sub sub Mul mul Div div Rem rem);
        operators!(Scalar; $v<T>, T => $v<T>; Mul mul Div div Rem rem);
        negation!(Signed; $v<T>);
    )*};
}

vector!(Vec2 Vec3 Vec4);

impl<'k, T: ScalarElement> Sym<'k, Vec2<T>> {
    fields! {
        x => T;
        y => T;
    }
}

impl<'k, T: ScalarElement> Sym<'k, Vec3<T>> {
    fields! {
        x => T;
        y => T;
        z => T;
    }
}

impl<'k, T: ScalarElement> Sym<'k, Vec4<T>> {
    fields! {
        x => T;
        y => T;
        z => T;
        w => T;
    }
}

impl<'k, T: Scalar + ScalarElement> Sym<'k, Vec2<T>> {
    methods! {
        extend(z: T) -> Vec3<T>;
    }
}

impl<'k, T: Scalar + ScalarElement> Sym<'k, Vec3<T>> {
    methods! {
        extend(w: T) -> Vec4<T>;
        truncate() -> Vec2<T>;
    }
}

impl<'k, T: Signed + ScalarElement> Sym<'k, Vec3<T>> {
    methods! {
        cross(other: Vec3<T>) -> Vec3<T>;
    }
}

impl<'k, T: Scalar + ScalarElement> Sym<'k, Vec4<T>> {
    methods! {
        truncate() -> Vec3<T>;
    }
}

// Matrices

macro_rules! matrix {
    ($($m:ident $v:ident;)*) => {$(
        impl<'k, T: Scalar + ScalarElement> Sym<'k, $m<T>> {
            constructors! {
                from_diagonal(d: $v<T>);
                outer(column: $v<T>, row: $v<T>);
            }

            methods! {
                transpose() -> $m<T>;
                determinant() -> T;
                diagonal() -> $v<T>;
                trace() -> T;
                mul_elements(other: $m<T>) -> $m<T>;
            }

            pub fn column(self, n: usize) -> Sym<'k, $v<T>> {
                todo!()
            }

            pub fn row(self, n: usize) -> Sym<'k, $v<T>> {
                todo!()
            }
        }

        impl<'k, T: Float + ScalarElement> Sym<'k, $m<T>> {
            checks! {
                inverse() -> $m<T>;
            }
        }

        operators!(Scalar; $m<T>, $m<T> => $m<T>; Add add Sub sub Mul mul);
        operators!(Scalar; $m<T>, $v<T> => $v<T>; Mul mul);
        operators!(Scalar; $m<T>, T => $m<T>; Mul mul Div div Rem rem);
        negation!(Signed; $m<T>);
    )*};
}

matrix! {
    Mat2x2 Vec2;
    Mat3x3 Vec3;
    Mat4x4 Vec4;
}

impl<'k, T: ScalarElement> Sym<'k, Mat2x2<T>> {
    fields! {
        x => Vec2<T>;
        y => Vec2<T>;
    }
}

impl<'k, T: ScalarElement> Sym<'k, Mat3x3<T>> {
    fields! {
        x => Vec3<T>;
        y => Vec3<T>;
        z => Vec3<T>;
    }
}

impl<'k, T: ScalarElement> Sym<'k, Mat4x4<T>> {
    fields! {
        x => Vec4<T>;
        y => Vec4<T>;
        z => Vec4<T>;
        w => Vec4<T>;
    }
}

impl<'k, T: Float + ScalarElement> Sym<'k, Mat2x2<T>> {
    constructors! {
        from_angle(radians: T);
    }
}

impl<'k, T: Scalar + ScalarElement> Sym<'k, Mat3x3<T>> {
    constructors! {
        from_mat2x2(m: Mat2x2<T>);
    }

    methods! {
        to_mat2x2() -> Mat2x2<T>;
    }
}

impl<'k, T: Float + ScalarElement> Sym<'k, Mat3x3<T>> {
    constructors! {
        from_rotation_x(radians: T);
        from_rotation_y(radians: T);
        from_rotation_z(radians: T);
        from_axis_angle(axis: Vec3<T>, radians: T);
        from_quat(q: Quat<T>);
    }

    methods! {
        to_quat() -> Quat<T>;
    }
}

impl<'k, T: Scalar + ScalarElement> Sym<'k, Mat4x4<T>> {
    constructors! {
        from_mat3x3(m: Mat3x3<T>);
        from_translation(translation: Vec3<T>);
        from_scale(scale: Vec3<T>);
    }

    methods! {
        to_mat3x3() -> Mat3x3<T>;
    }
}

impl<'k, T: Float + ScalarElement> Sym<'k, Mat4x4<T>> {
    constructors! {
        from_rotation_x(radians: T);
        from_rotation_y(radians: T);
        from_rotation_z(radians: T);
        from_axis_angle(axis: Vec3<T>, radians: T);
        from_quat(q: Quat<T>);
        look_at(eye: Vec3<T>, target: Vec3<T>, up: Vec3<T>);
        perspective(fov_y: T, aspect: T, near: T, far: T);
        orthographic(left: T, right: T, bottom: T, top: T, near: T, far: T);
    }
}

// Quaternions

impl<'k, T: ScalarElement> Sym<'k, Quat<T>> {
    fields! {
        x => T;
        y => T;
        z => T;
        w => T;
    }
}

impl<'k, T: Float + ScalarElement> Sym<'k, Quat<T>> {
    constructors! {
        from_vec4(v: Vec4<T>);
        from_axis_angle(axis: Vec3<T>, radians: T);
        from_rotation_x(radians: T);
        from_rotation_y(radians: T);
        from_rotation_z(radians: T);
        from_mat3x3(m: Mat3x3<T>);
    }

    methods! {
        to_vec4() -> Vec4<T>;
        to_mat3x3() -> Mat3x3<T>;
        to_mat4x4() -> Mat4x4<T>;
        dot(other: Quat<T>) -> T;
        length() -> T;
        length_squared() -> T;
        normalize() -> Quat<T>;
        conj() -> Quat<T>;
        inverse() -> Quat<T>;
        lerp(other: Quat<T>, t: T) -> Quat<T>;
        slerp(other: Quat<T>, t: T) -> Quat<T>;
        is_nan() -> bool;
        is_finite() -> bool;
    }

    pairs! {
        to_axis_angle() -> (Vec3<T>, T);
    }
}

operators!(Float; Quat<T>, Quat<T> => Quat<T>; Add add Sub sub Mul mul);
operators!(Float; Quat<T>, Vec3<T> => Vec3<T>; Mul mul);
operators!(Float; Quat<T>, T => Quat<T>; Mul mul Div div);
negation!(Float; Quat<T>);

// Complex numbers

impl<'k, T: ScalarElement> Sym<'k, Complex<T>> {
    fields! {
        re => T;
        im => T;
    }
}

impl<'k, T: Float + ScalarElement> Sym<'k, Complex<T>> {
    constructors! {
        from_polar(abs: T, arg: T);
    }

    methods! {
        abs() -> T;
        abs_squared() -> T;
        arg() -> T;
        conj() -> Complex<T>;
        recip() -> Complex<T>;
        exp() -> Complex<T>;
        ln() -> Complex<T>;
        sqrt() -> Complex<T>;
        powf(n: T) -> Complex<T>;
        is_nan() -> bool;
        is_finite() -> bool;
    }

    pairs! {
        to_polar() -> (T, T);
    }
}

operators!(Float; Complex<T>, Complex<T> => Complex<T>; Add add Sub sub Mul mul Div div);
operators!(Float; Complex<T>, T => Complex<T>; Mul mul Div div);
negation!(Float; Complex<T>);
