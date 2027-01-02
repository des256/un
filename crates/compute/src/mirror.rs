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

use crate::{
    Element, Layout,
    ir::{BinaryOp, Intrinsic, Literal, Op, UnaryOp},
};

// ─── helper: map method/constructor name → Intrinsic ─────────────────────────

macro_rules! intr {
    (abs) => {
        Intrinsic::Abs
    };
    (abs_squared) => {
        Intrinsic::AbsSquared
    };
    (acos) => {
        Intrinsic::Acos
    };
    (acosh) => {
        Intrinsic::Acosh
    };
    (angle_between) => {
        Intrinsic::AngleBetween
    };
    (arg) => {
        Intrinsic::Arg
    };
    (asin) => {
        Intrinsic::Asin
    };
    (asinh) => {
        Intrinsic::Asinh
    };
    (atan) => {
        Intrinsic::Atan
    };
    (atan2) => {
        Intrinsic::Atan2
    };
    (atanh) => {
        Intrinsic::Atanh
    };
    (cbrt) => {
        Intrinsic::Cbrt
    };
    (ceil) => {
        Intrinsic::Ceil
    };
    (clamp) => {
        Intrinsic::Clamp
    };
    (clamp_gl) => {
        Intrinsic::ClampGl
    };
    (conj) => {
        Intrinsic::Conj
    };
    (copysign) => {
        Intrinsic::Copysign
    };
    (cos) => {
        Intrinsic::Cos
    };
    (cosh) => {
        Intrinsic::Cosh
    };
    (count_ones) => {
        Intrinsic::CountOnes
    };
    (cross) => {
        Intrinsic::Cross
    };
    (determinant) => {
        Intrinsic::Determinant
    };
    (diagonal) => {
        Intrinsic::Diagonal
    };
    (distance) => {
        Intrinsic::Distance
    };
    (distance_squared) => {
        Intrinsic::DistanceSquared
    };
    (div_euclid) => {
        Intrinsic::DivEuclid
    };
    (dot) => {
        Intrinsic::Dot
    };
    (element_product) => {
        Intrinsic::ElementProduct
    };
    (element_sum) => {
        Intrinsic::ElementSum
    };
    (eq_mask) => {
        Intrinsic::EqMask
    };
    (exp) => {
        Intrinsic::Exp
    };
    (exp2) => {
        Intrinsic::Exp2
    };
    (exp_m1) => {
        Intrinsic::ExpM1
    };
    (extend) => {
        Intrinsic::Extend
    };
    (extract_bits) => {
        Intrinsic::ExtractBits
    };
    (face_forward) => {
        Intrinsic::FaceForward
    };
    (floor) => {
        Intrinsic::Floor
    };
    (fract) => {
        Intrinsic::Fract
    };
    (fract_gl) => {
        Intrinsic::FractGl
    };
    (from_angle) => {
        Intrinsic::FromAngle
    };
    (from_axis_angle) => {
        Intrinsic::FromAxisAngle
    };
    (from_bits) => {
        Intrinsic::FromBits
    };
    (from_diagonal) => {
        Intrinsic::FromDiagonal
    };
    (from_mat2x2) => {
        Intrinsic::FromMat2x2
    };
    (from_mat3x3) => {
        Intrinsic::FromMat3x3
    };
    (from_polar) => {
        Intrinsic::FromPolar
    };
    (from_quat) => {
        Intrinsic::FromQuat
    };
    (from_rotation_x) => {
        Intrinsic::FromRotationX
    };
    (from_rotation_y) => {
        Intrinsic::FromRotationY
    };
    (from_rotation_z) => {
        Intrinsic::FromRotationZ
    };
    (from_scale) => {
        Intrinsic::FromScale
    };
    (from_translation) => {
        Intrinsic::FromTranslation
    };
    (from_vec4) => {
        Intrinsic::FromVec4
    };
    (ge_mask) => {
        Intrinsic::GeMask
    };
    (gt_mask) => {
        Intrinsic::GtMask
    };
    (hypot) => {
        Intrinsic::Hypot
    };
    (ilog2) => {
        Intrinsic::Ilog2
    };
    (insert_bits) => {
        Intrinsic::InsertBits
    };
    (inverse) => {
        Intrinsic::Inverse
    };
    (inverse_sqrt) => {
        Intrinsic::InverseSqrt
    };
    (is_finite) => {
        Intrinsic::IsFinite
    };
    (is_infinite) => {
        Intrinsic::IsInfinite
    };
    (is_nan) => {
        Intrinsic::IsNan
    };
    (is_negative) => {
        Intrinsic::IsNegative
    };
    (isqrt) => {
        Intrinsic::Isqrt
    };
    (le_mask) => {
        Intrinsic::LeMask
    };
    (leading_zeros) => {
        Intrinsic::LeadingZeros
    };
    (length) => {
        Intrinsic::Length
    };
    (length_squared) => {
        Intrinsic::LengthSquared
    };
    (lerp) => {
        Intrinsic::Lerp
    };
    (ln) => {
        Intrinsic::Ln
    };
    (ln_1p) => {
        Intrinsic::Ln1p
    };
    (log10) => {
        Intrinsic::Log10
    };
    (log2) => {
        Intrinsic::Log2
    };
    (look_at) => {
        Intrinsic::LookAt
    };
    (lt_mask) => {
        Intrinsic::LtMask
    };
    (max) => {
        Intrinsic::Max
    };
    (max_element) => {
        Intrinsic::MaxElement
    };
    (min) => {
        Intrinsic::Min
    };
    (min_element) => {
        Intrinsic::MinElement
    };
    (mix) => {
        Intrinsic::Mix
    };
    (modulo) => {
        Intrinsic::Modulo
    };
    (mul_add) => {
        Intrinsic::MulAdd
    };
    (mul_elements) => {
        Intrinsic::MulElements
    };
    (ne_mask) => {
        Intrinsic::NeMask
    };
    (normalize) => {
        Intrinsic::Normalize
    };
    (orthographic) => {
        Intrinsic::Orthographic
    };
    (outer) => {
        Intrinsic::Outer
    };
    (overflowing_add) => {
        Intrinsic::OverflowingAdd
    };
    (overflowing_mul) => {
        Intrinsic::OverflowingMul
    };
    (overflowing_sub) => {
        Intrinsic::OverflowingSub
    };
    (perspective) => {
        Intrinsic::Perspective
    };
    (pow) => {
        Intrinsic::Pow
    };
    (powf) => {
        Intrinsic::Powf
    };
    (powi) => {
        Intrinsic::Powi
    };
    (project_onto) => {
        Intrinsic::ProjectOnto
    };
    (recip) => {
        Intrinsic::Recip
    };
    (reflect) => {
        Intrinsic::Reflect
    };
    (refract) => {
        Intrinsic::Refract
    };
    (reject_from) => {
        Intrinsic::RejectFrom
    };
    (rem_euclid) => {
        Intrinsic::RemEuclid
    };
    (reverse_bits) => {
        Intrinsic::ReverseBits
    };
    (rotate_left) => {
        Intrinsic::RotateLeft
    };
    (rotate_right) => {
        Intrinsic::RotateRight
    };
    (round) => {
        Intrinsic::Round
    };
    (round_even) => {
        Intrinsic::RoundEven
    };
    (saturate) => {
        Intrinsic::Saturate
    };
    (saturating_add) => {
        Intrinsic::SaturatingAdd
    };
    (saturating_mul) => {
        Intrinsic::SaturatingMul
    };
    (saturating_sub) => {
        Intrinsic::SaturatingSub
    };
    (select) => {
        Intrinsic::Select
    };
    (sign) => {
        Intrinsic::Sign
    };
    (sin) => {
        Intrinsic::Sin
    };
    (sin_cos) => {
        Intrinsic::SinCos
    };
    (sinh) => {
        Intrinsic::Sinh
    };
    (slerp) => {
        Intrinsic::Slerp
    };
    (smoothstep) => {
        Intrinsic::Smoothstep
    };
    (splat) => {
        Intrinsic::Splat
    };
    (sqrt) => {
        Intrinsic::Sqrt
    };
    (step) => {
        Intrinsic::Step
    };
    (swap_bytes) => {
        Intrinsic::SwapBytes
    };
    (tan) => {
        Intrinsic::Tan
    };
    (tanh) => {
        Intrinsic::Tanh
    };
    (to_axis_angle) => {
        Intrinsic::ToAxisAngle
    };
    (to_bits) => {
        Intrinsic::ToBits
    };
    (to_degrees) => {
        Intrinsic::ToDegrees
    };
    (to_mat2x2) => {
        Intrinsic::ToMat2x2
    };
    (to_mat3x3) => {
        Intrinsic::ToMat3x3
    };
    (to_mat4x4) => {
        Intrinsic::ToMat4x4
    };
    (to_polar) => {
        Intrinsic::ToPolar
    };
    (to_quat) => {
        Intrinsic::ToQuat
    };
    (to_radians) => {
        Intrinsic::ToRadians
    };
    (to_vec4) => {
        Intrinsic::ToVec4
    };
    (trace) => {
        Intrinsic::Trace
    };
    (trailing_zeros) => {
        Intrinsic::TrailingZeros
    };
    (transpose) => {
        Intrinsic::Transpose
    };
    (truncate) => {
        Intrinsic::Truncate
    };
    (trunc) => {
        Intrinsic::Trunc
    };
    (try_normalize) => {
        Intrinsic::TryNormalize
    };
    (checked_add) => {
        Intrinsic::CheckedAdd
    };
    (checked_sub) => {
        Intrinsic::CheckedSub
    };
    (checked_mul) => {
        Intrinsic::CheckedMul
    };
    (checked_div) => {
        Intrinsic::CheckedDiv
    };
    (checked_rem) => {
        Intrinsic::CheckedRem
    };
    (wrapping_add) => {
        Intrinsic::WrappingAdd
    };
    (wrapping_mul) => {
        Intrinsic::WrappingMul
    };
    (wrapping_sub) => {
        Intrinsic::WrappingSub
    };
}

// ─── helper: map arithmetic/bit trait name → BinaryOp ────────────────────────

macro_rules! binary_trait_op {
    (Add) => {
        BinaryOp::Add
    };
    (Sub) => {
        BinaryOp::Sub
    };
    (Mul) => {
        BinaryOp::Mul
    };
    (Div) => {
        BinaryOp::Div
    };
    (Rem) => {
        BinaryOp::Rem
    };
    (BitAnd) => {
        BinaryOp::BitAnd
    };
    (BitOr) => {
        BinaryOp::BitOr
    };
    (BitXor) => {
        BinaryOp::BitXor
    };
}

// ─── helper: map comparison/bool method name → Op ────────────────────────────

macro_rules! method_op {
    (equals) => {
        Op::Binary(BinaryOp::Eq)
    };
    (differs) => {
        Op::Binary(BinaryOp::Ne)
    };
    (less) => {
        Op::Binary(BinaryOp::Lt)
    };
    (less_or_equal) => {
        Op::Binary(BinaryOp::Le)
    };
    (greater) => {
        Op::Binary(BinaryOp::Gt)
    };
    (greater_or_equal) => {
        Op::Binary(BinaryOp::Ge)
    };
    (and) => {
        Op::Binary(BinaryOp::And)
    };
    (or) => {
        Op::Binary(BinaryOp::Or)
    };
    ($name:ident) => {
        Op::Intrinsic(intr!($name))
    };
}

// ─── helper: map field name → index ──────────────────────────────────────────

macro_rules! field_index {
    (x) => {
        0
    };
    (y) => {
        1
    };
    (z) => {
        2
    };
    (w) => {
        3
    };
    (re) => {
        0
    };
    (im) => {
        1
    };
}

// ─── main macros ──────────────────────────────────────────────────────────────

// `name(argument: Type, ...) -> Type;` is a method that takes `self` and the arguments,
// each as a symbolic value or as a host value, and returns a symbolic value.
macro_rules! methods {
    ($($name:ident($($arg:ident: $at:ty),*) -> $ret:ty;)*) => {$(
        pub fn $name(self $(, $arg: impl Operand<'k, $at>)*) -> Sym<'k, $ret> {
            let builder = self.builder();
            $(let $arg = $arg.sym(builder);)*
            builder.step(method_op!($name), &[self.place(), $($arg.place()),*])
        }
    )*};
}

// As `methods!`, for a method that returns two values.
macro_rules! pairs {
    ($($name:ident($($arg:ident: $at:ty),*) -> ($a:ty, $b:ty);)*) => {$(
        pub fn $name(self $(, $arg: impl Operand<'k, $at>)*) -> (Sym<'k, $a>, Sym<'k, $b>) {
            let builder = self.builder();
            $(let $arg = $arg.sym(builder);)*
            builder.step_pair(Op::Intrinsic(intr!($name)), &[self.place(), $($arg.place()),*])
        }
    )*};
}

// As `methods!`, for a method of `num` that returns an `Option`.
macro_rules! checks {
    ($($name:ident($($arg:ident: $at:ty),*) -> $ret:ty;)*) => {$(
        pub fn $name(self $(, $arg: impl Operand<'k, $at>)*) -> SymOption<'k, $ret> {
            let builder = self.builder();
            $(let $arg = $arg.sym(builder);)*
            let (some, value) = builder.step_pair(
                Op::Intrinsic(intr!($name)),
                &[self.place(), $($arg.place()),*],
            );
            SymOption::new(some, value)
        }
    )*};
}

// `name(first: Type, argument: Type, ...);` is an associated function that returns `Self`.
// Its first argument is a symbolic value; the others are symbolic or host values.
macro_rules! constructors {
    ($($name:ident($first:ident: $ft:ty $(, $arg:ident: $at:ty)*);)*) => {$(
        pub fn $name($first: Sym<'k, $ft> $(, $arg: impl Operand<'k, $at>)*) -> Self {
            let builder = $first.builder();
            $(let $arg = $arg.sym(builder);)*
            builder.step(Op::Intrinsic(intr!($name)), &[$first.place(), $($arg.place()),*])
        }
    )*};
}

// `name => Type;` is a method that returns the field, component or column of that name.
macro_rules! fields {
    ($($name:ident => $ret:ty;)*) => {$(
        pub fn $name(self) -> Sym<'k, $ret> {
            self.field::<$ret>(field_index!($name))
        }
    )*};
}

// `Bound; Left, Right => Output; Trait method ...` implements each operator for a symbolic
// left operand with a symbolic right operand and with a host right operand.
macro_rules! operators {
    ($bound:path; $lhs:ty, $rhs:ty => $out:ty; $($op:ident $f:ident)*) => {$(
        impl<'k, T: $bound + ScalarElement> $op<Sym<'k, $rhs>> for Sym<'k, $lhs> {
            type Output = Sym<'k, $out>;

            fn $f(self, other: Sym<'k, $rhs>) -> Sym<'k, $out> {
                let builder = self.builder();
                let other = other.sym(builder);
                builder.step(Op::Binary(binary_trait_op!($op)), &[self.place(), other.place()])
            }
        }

        impl<'k, T: $bound + ScalarElement> $op<$rhs> for Sym<'k, $lhs> {
            type Output = Sym<'k, $out>;

            fn $f(self, other: $rhs) -> Sym<'k, $out> {
                let builder = self.builder();
                let other = other.sym(builder);
                builder.step(Op::Binary(binary_trait_op!($op)), &[self.place(), other.place()])
            }
        }
    )*};
}

macro_rules! negation {
    ($bound:path; $($t:ty)*) => {$(
        impl<'k, T: $bound + ScalarElement> Neg for Sym<'k, $t> {
            type Output = Self;

            fn neg(self) -> Self {
                self.builder().step(Op::Unary(UnaryOp::Neg), &[self.place()])
            }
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

            fn $f(self, other: R) -> Self {
                let builder = self.builder();
                let other = other.sym(builder);
                builder.step(Op::Binary(binary_trait_op!($op)), &[self.place(), other.place()])
            }
        }
    )*};
}

bit_operators!(BitAnd bitand BitOr bitor BitXor bitxor);

impl<T: Bits> Not for Sym<'_, T> {
    type Output = Self;

    fn not(self) -> Self {
        self.builder()
            .step(Op::Unary(UnaryOp::Not), &[self.place()])
    }
}

impl<'k, T: Integer + ScalarElement, R: Operand<'k, u32>> Shl<R> for Sym<'k, T> {
    type Output = Self;

    fn shl(self, other: R) -> Self {
        let builder = self.builder();
        let other = other.sym(builder);
        builder.step(Op::Binary(BinaryOp::Shl), &[self.place(), other.place()])
    }
}

impl<'k, T: Integer + ScalarElement, R: Operand<'k, u32>> Shr<R> for Sym<'k, T> {
    type Output = Self;

    fn shr(self, other: R) -> Self {
        let builder = self.builder();
        let other = other.sym(builder);
        builder.step(Op::Binary(BinaryOp::Shr), &[self.place(), other.place()])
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

            fn $f(self, other: Sym<'k, $t>) -> Sym<'k, $t> {
                let builder = other.builder();
                let lhs = self.sym(builder);
                builder.step(Op::Binary(binary_trait_op!($op)), &[lhs.place(), other.place()])
            }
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
                let dim = match <$m<T> as Element>::LAYOUT {
                    Layout::Matrix(_, d) => d,
                    _ => unreachable!(),
                };
                assert!(n < dim, "column index {n} out of bounds for dimension {dim}");
                self.builder().step(Op::Field(n), &[self.place()])
            }

            pub fn row(self, n: usize) -> Sym<'k, $v<T>> {
                let dim = match <$m<T> as Element>::LAYOUT {
                    Layout::Matrix(_, d) => d,
                    _ => unreachable!(),
                };
                assert!(n < dim, "row index {n} out of bounds for dimension {dim}");
                let builder = self.builder();
                let lit: Sym<'k, u32> =
                    builder.step(Op::Literal(Literal::Uint(n as u64)), &[]);
                builder.step(Op::Intrinsic(Intrinsic::Row), &[self.place(), lit.place()])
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
