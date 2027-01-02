use crate::{
    Element, Layout, ScalarKind,
    ir::{BinaryOp, Intrinsic, UnaryOp},
};
use num::{Float, Integer, Scalar, Signed};

fn wr<T: Element>(v: T) -> Vec<u8> {
    let mut b = vec![0u8; T::LAYOUT.size()];
    v.write(&mut b);
    b
}

pub(crate) fn unary(op: UnaryOp, input: &[u8], layout: &Layout) -> Option<Vec<u8>> {
    let kind = match layout {
        Layout::Scalar(k) => *k,
        _ => return None,
    };
    Some(match (op, kind) {
        (UnaryOp::Neg, ScalarKind::I8) => wr(-(i8::read(input))),
        (UnaryOp::Neg, ScalarKind::I16) => wr(-(i16::read(input))),
        (UnaryOp::Neg, ScalarKind::I32) => wr(-(i32::read(input))),
        (UnaryOp::Neg, ScalarKind::I64) => wr(-(i64::read(input))),
        (UnaryOp::Neg, ScalarKind::F32) => wr(-(f32::read(input))),
        (UnaryOp::Neg, ScalarKind::F64) => wr(-(f64::read(input))),
        (UnaryOp::Not, ScalarKind::Bool) => wr(!bool::read(input)),
        (UnaryOp::Not, ScalarKind::U8) => wr(!u8::read(input)),
        (UnaryOp::Not, ScalarKind::U16) => wr(!u16::read(input)),
        (UnaryOp::Not, ScalarKind::U32) => wr(!u32::read(input)),
        (UnaryOp::Not, ScalarKind::U64) => wr(!u64::read(input)),
        (UnaryOp::Not, ScalarKind::I8) => wr(!i8::read(input)),
        (UnaryOp::Not, ScalarKind::I16) => wr(!i16::read(input)),
        (UnaryOp::Not, ScalarKind::I32) => wr(!i32::read(input)),
        (UnaryOp::Not, ScalarKind::I64) => wr(!i64::read(input)),
        _ => return None,
    })
}

pub(crate) fn binary(op: BinaryOp, inputs: [&[u8]; 2], layouts: [&Layout; 2]) -> Option<Vec<u8>> {
    let kind = match layouts[0] {
        Layout::Scalar(k) => *k,
        _ => return None,
    };

    macro_rules! bin_int {
        ($t:ty) => {
            match op {
                BinaryOp::Add => wr(<$t>::read(inputs[0]) + <$t>::read(inputs[1])),
                BinaryOp::Sub => wr(<$t>::read(inputs[0]) - <$t>::read(inputs[1])),
                BinaryOp::Mul => wr(<$t>::read(inputs[0]) * <$t>::read(inputs[1])),
                BinaryOp::Div => wr(<$t>::read(inputs[0]) / <$t>::read(inputs[1])),
                BinaryOp::Rem => wr(<$t>::read(inputs[0]) % <$t>::read(inputs[1])),
                BinaryOp::Eq => wr(<$t>::read(inputs[0]) == <$t>::read(inputs[1])),
                BinaryOp::Ne => wr(<$t>::read(inputs[0]) != <$t>::read(inputs[1])),
                BinaryOp::Lt => wr(<$t>::read(inputs[0]) < <$t>::read(inputs[1])),
                BinaryOp::Le => wr(<$t>::read(inputs[0]) <= <$t>::read(inputs[1])),
                BinaryOp::Gt => wr(<$t>::read(inputs[0]) > <$t>::read(inputs[1])),
                BinaryOp::Ge => wr(<$t>::read(inputs[0]) >= <$t>::read(inputs[1])),
                BinaryOp::BitAnd => wr(<$t>::read(inputs[0]) & <$t>::read(inputs[1])),
                BinaryOp::BitOr => wr(<$t>::read(inputs[0]) | <$t>::read(inputs[1])),
                BinaryOp::BitXor => wr(<$t>::read(inputs[0]) ^ <$t>::read(inputs[1])),
                BinaryOp::Shl => wr(<$t>::read(inputs[0]) << u32::read(inputs[1])),
                BinaryOp::Shr => wr(<$t>::read(inputs[0]) >> u32::read(inputs[1])),
                _ => return None,
            }
        };
    }

    macro_rules! bin_float {
        ($t:ty) => {
            match op {
                BinaryOp::Add => wr(<$t>::read(inputs[0]) + <$t>::read(inputs[1])),
                BinaryOp::Sub => wr(<$t>::read(inputs[0]) - <$t>::read(inputs[1])),
                BinaryOp::Mul => wr(<$t>::read(inputs[0]) * <$t>::read(inputs[1])),
                BinaryOp::Div => wr(<$t>::read(inputs[0]) / <$t>::read(inputs[1])),
                BinaryOp::Rem => wr(<$t>::read(inputs[0]) % <$t>::read(inputs[1])),
                BinaryOp::Eq => wr(<$t>::read(inputs[0]) == <$t>::read(inputs[1])),
                BinaryOp::Ne => wr(<$t>::read(inputs[0]) != <$t>::read(inputs[1])),
                BinaryOp::Lt => wr(<$t>::read(inputs[0]) < <$t>::read(inputs[1])),
                BinaryOp::Le => wr(<$t>::read(inputs[0]) <= <$t>::read(inputs[1])),
                BinaryOp::Gt => wr(<$t>::read(inputs[0]) > <$t>::read(inputs[1])),
                BinaryOp::Ge => wr(<$t>::read(inputs[0]) >= <$t>::read(inputs[1])),
                _ => return None,
            }
        };
    }

    Some(match kind {
        ScalarKind::Bool => match op {
            BinaryOp::Eq => wr(bool::read(inputs[0]) == bool::read(inputs[1])),
            BinaryOp::Ne => wr(bool::read(inputs[0]) != bool::read(inputs[1])),
            BinaryOp::And => wr(bool::read(inputs[0]) && bool::read(inputs[1])),
            BinaryOp::Or => wr(bool::read(inputs[0]) || bool::read(inputs[1])),
            BinaryOp::BitAnd => wr(bool::read(inputs[0]) & bool::read(inputs[1])),
            BinaryOp::BitOr => wr(bool::read(inputs[0]) | bool::read(inputs[1])),
            BinaryOp::BitXor => wr(bool::read(inputs[0]) ^ bool::read(inputs[1])),
            _ => return None,
        },
        ScalarKind::U8 => bin_int!(u8),
        ScalarKind::U16 => bin_int!(u16),
        ScalarKind::U32 => bin_int!(u32),
        ScalarKind::U64 => bin_int!(u64),
        ScalarKind::I8 => bin_int!(i8),
        ScalarKind::I16 => bin_int!(i16),
        ScalarKind::I32 => bin_int!(i32),
        ScalarKind::I64 => bin_int!(i64),
        ScalarKind::F32 => bin_float!(f32),
        ScalarKind::F64 => bin_float!(f64),
    })
}

pub(crate) fn intrinsic(
    intr: Intrinsic,
    inputs: &[&[u8]],
    input_layouts: &[Layout],
    output_layouts: &[Layout],
) -> Option<Vec<Vec<u8>>> {
    // FromBits is a constructor: route by first output layout.
    if matches!(intr, Intrinsic::FromBits) {
        return match output_layouts.first() {
            Some(Layout::Scalar(ScalarKind::F32)) => {
                Some(vec![wr(f32::from_bits(u32::read(inputs[0])))])
            }
            Some(Layout::Scalar(ScalarKind::F64)) => {
                Some(vec![wr(f64::from_bits(u64::read(inputs[0])))])
            }
            _ => None,
        };
    }

    // All other scalar intrinsics are methods: route by first input layout.
    let kind = match input_layouts.first() {
        Some(Layout::Scalar(k)) => *k,
        _ => return None,
    };

    // Local macros for conciseness.
    macro_rules! u0 {
        ($t:ty, $m:ident) => {
            vec![wr(<$t>::read(inputs[0]).$m())]
        };
    }
    macro_rules! u1 {
        ($t:ty, $m:ident, $a:ty) => {
            vec![wr(<$t>::read(inputs[0]).$m(<$a>::read(inputs[1])))]
        };
    }
    macro_rules! u2 {
        ($t:ty, $m:ident) => {
            vec![wr(
                <$t>::read(inputs[0]).$m(<$t>::read(inputs[1]), <$t>::read(inputs[2]))
            )]
        };
    }
    // method that returns u32 (e.g. count_ones)
    macro_rules! to_u32 {
        ($t:ty, $m:ident) => {
            vec![wr(<$t>::read(inputs[0]).$m())]
        };
    }
    // checked method: returns (bool, T) per Intrinsic.3
    macro_rules! checked {
        ($t:ty, $checked:ident, $fallback:ident) => {{
            let a = <$t>::read(inputs[0]);
            let b = <$t>::read(inputs[1]);
            match a.$checked(b) {
                Some(v) => vec![wr(true), wr(v)],
                None => vec![wr(false), wr(a.$fallback(b))],
            }
        }};
    }
    // checked_div/rem fallback is zero
    macro_rules! checked_divrem {
        ($t:ty, $checked:ident) => {{
            let a = <$t>::read(inputs[0]);
            let b = <$t>::read(inputs[1]);
            match a.$checked(b) {
                Some(v) => vec![wr(true), wr(v)],
                None => vec![wr(false), wr(<$t>::ZERO)],
            }
        }};
    }
    // overflowing method: returns (T, bool)
    macro_rules! overflowing {
        ($t:ty, $m:ident) => {{
            let (v, ov) = <$t>::read(inputs[0]).$m(<$t>::read(inputs[1]));
            vec![wr(v), wr(ov)]
        }};
    }
    // float pair method: returns (T, T)
    macro_rules! float_pair {
        ($t:ty, $m:ident) => {{
            let (a, b) = <$t>::read(inputs[0]).$m();
            vec![wr(a), wr(b)]
        }};
    }

    macro_rules! signed_u0 {
        ($m:ident) => {
            match kind {
                ScalarKind::I8 => u0!(i8, $m),
                ScalarKind::I16 => u0!(i16, $m),
                ScalarKind::I32 => u0!(i32, $m),
                ScalarKind::I64 => u0!(i64, $m),
                ScalarKind::F32 => u0!(f32, $m),
                ScalarKind::F64 => u0!(f64, $m),
                _ => return None,
            }
        };
    }
    macro_rules! signed_u1 {
        ($m:ident, $a:ty) => {
            match kind {
                ScalarKind::I8 => u1!(i8, $m, $a),
                ScalarKind::I16 => u1!(i16, $m, $a),
                ScalarKind::I32 => u1!(i32, $m, $a),
                ScalarKind::I64 => u1!(i64, $m, $a),
                ScalarKind::F32 => u1!(f32, $m, $a),
                ScalarKind::F64 => u1!(f64, $m, $a),
                _ => return None,
            }
        };
    }
    macro_rules! integer_u0 {
        ($m:ident) => {
            match kind {
                ScalarKind::U8 => u0!(u8, $m),
                ScalarKind::U16 => u0!(u16, $m),
                ScalarKind::U32 => u0!(u32, $m),
                ScalarKind::U64 => u0!(u64, $m),
                ScalarKind::I8 => u0!(i8, $m),
                ScalarKind::I16 => u0!(i16, $m),
                ScalarKind::I32 => u0!(i32, $m),
                ScalarKind::I64 => u0!(i64, $m),
                _ => return None,
            }
        };
    }
    macro_rules! integer_u0_to_u32 {
        ($m:ident) => {
            match kind {
                ScalarKind::U8 => to_u32!(u8, $m),
                ScalarKind::U16 => to_u32!(u16, $m),
                ScalarKind::U32 => to_u32!(u32, $m),
                ScalarKind::U64 => to_u32!(u64, $m),
                ScalarKind::I8 => to_u32!(i8, $m),
                ScalarKind::I16 => to_u32!(i16, $m),
                ScalarKind::I32 => to_u32!(i32, $m),
                ScalarKind::I64 => to_u32!(i64, $m),
                _ => return None,
            }
        };
    }
    macro_rules! integer_u1_u32 {
        ($m:ident) => {
            match kind {
                ScalarKind::U8 => u1!(u8, $m, u32),
                ScalarKind::U16 => u1!(u16, $m, u32),
                ScalarKind::U32 => u1!(u32, $m, u32),
                ScalarKind::U64 => u1!(u64, $m, u32),
                ScalarKind::I8 => u1!(i8, $m, u32),
                ScalarKind::I16 => u1!(i16, $m, u32),
                ScalarKind::I32 => u1!(i32, $m, u32),
                ScalarKind::I64 => u1!(i64, $m, u32),
                _ => return None,
            }
        };
    }
    macro_rules! integer_u1_self {
        ($m:ident) => {
            match kind {
                ScalarKind::U8 => u1!(u8, $m, u8),
                ScalarKind::U16 => u1!(u16, $m, u16),
                ScalarKind::U32 => u1!(u32, $m, u32),
                ScalarKind::U64 => u1!(u64, $m, u64),
                ScalarKind::I8 => u1!(i8, $m, i8),
                ScalarKind::I16 => u1!(i16, $m, i16),
                ScalarKind::I32 => u1!(i32, $m, i32),
                ScalarKind::I64 => u1!(i64, $m, i64),
                _ => return None,
            }
        };
    }
    macro_rules! integer_checked {
        ($checked:ident, $fallback:ident) => {
            match kind {
                ScalarKind::U8 => checked!(u8, $checked, $fallback),
                ScalarKind::U16 => checked!(u16, $checked, $fallback),
                ScalarKind::U32 => checked!(u32, $checked, $fallback),
                ScalarKind::U64 => checked!(u64, $checked, $fallback),
                ScalarKind::I8 => checked!(i8, $checked, $fallback),
                ScalarKind::I16 => checked!(i16, $checked, $fallback),
                ScalarKind::I32 => checked!(i32, $checked, $fallback),
                ScalarKind::I64 => checked!(i64, $checked, $fallback),
                _ => return None,
            }
        };
    }
    macro_rules! integer_checked_divrem {
        ($checked:ident) => {
            match kind {
                ScalarKind::U8 => checked_divrem!(u8, $checked),
                ScalarKind::U16 => checked_divrem!(u16, $checked),
                ScalarKind::U32 => checked_divrem!(u32, $checked),
                ScalarKind::U64 => checked_divrem!(u64, $checked),
                ScalarKind::I8 => checked_divrem!(i8, $checked),
                ScalarKind::I16 => checked_divrem!(i16, $checked),
                ScalarKind::I32 => checked_divrem!(i32, $checked),
                ScalarKind::I64 => checked_divrem!(i64, $checked),
                _ => return None,
            }
        };
    }
    macro_rules! integer_overflowing {
        ($m:ident) => {
            match kind {
                ScalarKind::U8 => overflowing!(u8, $m),
                ScalarKind::U16 => overflowing!(u16, $m),
                ScalarKind::U32 => overflowing!(u32, $m),
                ScalarKind::U64 => overflowing!(u64, $m),
                ScalarKind::I8 => overflowing!(i8, $m),
                ScalarKind::I16 => overflowing!(i16, $m),
                ScalarKind::I32 => overflowing!(i32, $m),
                ScalarKind::I64 => overflowing!(i64, $m),
                _ => return None,
            }
        };
    }
    macro_rules! float_u0 {
        ($m:ident) => {
            match kind {
                ScalarKind::F32 => u0!(f32, $m),
                ScalarKind::F64 => u0!(f64, $m),
                _ => return None,
            }
        };
    }
    macro_rules! float_u1 {
        ($m:ident) => {
            match kind {
                ScalarKind::F32 => u1!(f32, $m, f32),
                ScalarKind::F64 => u1!(f64, $m, f64),
                _ => return None,
            }
        };
    }
    macro_rules! float_u2 {
        ($m:ident) => {
            match kind {
                ScalarKind::F32 => u2!(f32, $m),
                ScalarKind::F64 => u2!(f64, $m),
                _ => return None,
            }
        };
    }
    macro_rules! float_bool {
        ($m:ident) => {
            match kind {
                ScalarKind::F32 => vec![wr(f32::read(inputs[0]).$m())],
                ScalarKind::F64 => vec![wr(f64::read(inputs[0]).$m())],
                _ => return None,
            }
        };
    }
    macro_rules! float_pair_match {
        ($m:ident) => {
            match kind {
                ScalarKind::F32 => float_pair!(f32, $m),
                ScalarKind::F64 => float_pair!(f64, $m),
                _ => return None,
            }
        };
    }
    macro_rules! scalar_u2 {
        ($m:ident) => {
            match kind {
                ScalarKind::U8 => u2!(u8, $m),
                ScalarKind::U16 => u2!(u16, $m),
                ScalarKind::U32 => u2!(u32, $m),
                ScalarKind::U64 => u2!(u64, $m),
                ScalarKind::I8 => u2!(i8, $m),
                ScalarKind::I16 => u2!(i16, $m),
                ScalarKind::I32 => u2!(i32, $m),
                ScalarKind::I64 => u2!(i64, $m),
                ScalarKind::F32 => u2!(f32, $m),
                ScalarKind::F64 => u2!(f64, $m),
                _ => return None,
            }
        };
    }

    Some(match intr {
        // ── Scalar ──────────────────────────────────────────────────────────
        Intrinsic::ClampGl => scalar_u2!(clamp_gl),

        // ── Signed ──────────────────────────────────────────────────────────
        Intrinsic::Abs => signed_u0!(abs),
        Intrinsic::Sign => signed_u0!(sign),
        Intrinsic::IsNegative => signed_u0!(is_negative),
        Intrinsic::Copysign => signed_u1!(copysign, _),

        // ── Integer ──────────────────────────────────────────────────────────
        Intrinsic::CountOnes => integer_u0_to_u32!(count_ones),
        Intrinsic::LeadingZeros => integer_u0_to_u32!(leading_zeros),
        Intrinsic::TrailingZeros => integer_u0_to_u32!(trailing_zeros),
        Intrinsic::ReverseBits => integer_u0!(reverse_bits),
        Intrinsic::SwapBytes => integer_u0!(swap_bytes),
        Intrinsic::RotateLeft => integer_u1_u32!(rotate_left),
        Intrinsic::RotateRight => integer_u1_u32!(rotate_right),
        Intrinsic::ExtractBits => match kind {
            ScalarKind::U8 => vec![wr(
                u8::read(inputs[0]).extract_bits(u32::read(inputs[1]), u32::read(inputs[2]))
            )],
            ScalarKind::U16 => vec![wr(
                u16::read(inputs[0]).extract_bits(u32::read(inputs[1]), u32::read(inputs[2]))
            )],
            ScalarKind::U32 => vec![wr(
                u32::read(inputs[0]).extract_bits(u32::read(inputs[1]), u32::read(inputs[2]))
            )],
            ScalarKind::U64 => vec![wr(
                u64::read(inputs[0]).extract_bits(u32::read(inputs[1]), u32::read(inputs[2]))
            )],
            ScalarKind::I8 => vec![wr(
                i8::read(inputs[0]).extract_bits(u32::read(inputs[1]), u32::read(inputs[2]))
            )],
            ScalarKind::I16 => vec![wr(
                i16::read(inputs[0]).extract_bits(u32::read(inputs[1]), u32::read(inputs[2]))
            )],
            ScalarKind::I32 => vec![wr(
                i32::read(inputs[0]).extract_bits(u32::read(inputs[1]), u32::read(inputs[2]))
            )],
            ScalarKind::I64 => vec![wr(
                i64::read(inputs[0]).extract_bits(u32::read(inputs[1]), u32::read(inputs[2]))
            )],
            _ => return None,
        },
        Intrinsic::InsertBits => match kind {
            ScalarKind::U8 => vec![wr(u8::read(inputs[0]).insert_bits(
                u8::read(inputs[1]),
                u32::read(inputs[2]),
                u32::read(inputs[3]),
            ))],
            ScalarKind::U16 => vec![wr(u16::read(inputs[0]).insert_bits(
                u16::read(inputs[1]),
                u32::read(inputs[2]),
                u32::read(inputs[3]),
            ))],
            ScalarKind::U32 => vec![wr(u32::read(inputs[0]).insert_bits(
                u32::read(inputs[1]),
                u32::read(inputs[2]),
                u32::read(inputs[3]),
            ))],
            ScalarKind::U64 => vec![wr(u64::read(inputs[0]).insert_bits(
                u64::read(inputs[1]),
                u32::read(inputs[2]),
                u32::read(inputs[3]),
            ))],
            ScalarKind::I8 => vec![wr(i8::read(inputs[0]).insert_bits(
                i8::read(inputs[1]),
                u32::read(inputs[2]),
                u32::read(inputs[3]),
            ))],
            ScalarKind::I16 => vec![wr(i16::read(inputs[0]).insert_bits(
                i16::read(inputs[1]),
                u32::read(inputs[2]),
                u32::read(inputs[3]),
            ))],
            ScalarKind::I32 => vec![wr(i32::read(inputs[0]).insert_bits(
                i32::read(inputs[1]),
                u32::read(inputs[2]),
                u32::read(inputs[3]),
            ))],
            ScalarKind::I64 => vec![wr(i64::read(inputs[0]).insert_bits(
                i64::read(inputs[1]),
                u32::read(inputs[2]),
                u32::read(inputs[3]),
            ))],
            _ => return None,
        },
        Intrinsic::CheckedAdd => integer_checked!(checked_add, wrapping_add),
        Intrinsic::CheckedSub => integer_checked!(checked_sub, wrapping_sub),
        Intrinsic::CheckedMul => integer_checked!(checked_mul, wrapping_mul),
        Intrinsic::CheckedDiv => integer_checked_divrem!(checked_div),
        Intrinsic::CheckedRem => integer_checked_divrem!(checked_rem),
        Intrinsic::WrappingAdd => integer_u1_self!(wrapping_add),
        Intrinsic::WrappingSub => integer_u1_self!(wrapping_sub),
        Intrinsic::WrappingMul => integer_u1_self!(wrapping_mul),
        Intrinsic::SaturatingAdd => integer_u1_self!(saturating_add),
        Intrinsic::SaturatingSub => integer_u1_self!(saturating_sub),
        Intrinsic::SaturatingMul => integer_u1_self!(saturating_mul),
        Intrinsic::OverflowingAdd => integer_overflowing!(overflowing_add),
        Intrinsic::OverflowingSub => integer_overflowing!(overflowing_sub),
        Intrinsic::OverflowingMul => integer_overflowing!(overflowing_mul),
        Intrinsic::Pow => integer_u1_u32!(pow),
        Intrinsic::DivEuclid => integer_u1_self!(div_euclid),
        Intrinsic::RemEuclid => integer_u1_self!(rem_euclid),
        Intrinsic::Ilog2 => integer_u0_to_u32!(ilog2),
        Intrinsic::Isqrt => integer_u0!(isqrt),

        // ── Float ────────────────────────────────────────────────────────────
        Intrinsic::Min => float_u1!(min),
        Intrinsic::Max => float_u1!(max),
        Intrinsic::Clamp => float_u2!(clamp),
        Intrinsic::IsNan => float_bool!(is_nan),
        Intrinsic::IsInfinite => float_bool!(is_infinite),
        Intrinsic::IsFinite => float_bool!(is_finite),
        Intrinsic::ToBits => match kind {
            ScalarKind::F32 => vec![wr(f32::read(inputs[0]).to_bits())],
            ScalarKind::F64 => vec![wr(f64::read(inputs[0]).to_bits())],
            _ => return None,
        },
        Intrinsic::Floor => float_u0!(floor),
        Intrinsic::Ceil => float_u0!(ceil),
        Intrinsic::Round => float_u0!(round),
        Intrinsic::RoundEven => float_u0!(round_even),
        Intrinsic::Trunc => float_u0!(trunc),
        Intrinsic::Fract => float_u0!(fract),
        Intrinsic::FractGl => float_u0!(fract_gl),
        Intrinsic::Modulo => float_u1!(modulo),
        Intrinsic::Sqrt => float_u0!(sqrt),
        Intrinsic::InverseSqrt => float_u0!(inverse_sqrt),
        Intrinsic::Cbrt => float_u0!(cbrt),
        Intrinsic::Recip => float_u0!(recip),
        Intrinsic::Powi => match kind {
            ScalarKind::F32 => vec![wr(f32::read(inputs[0]).powi(i32::read(inputs[1])))],
            ScalarKind::F64 => vec![wr(f64::read(inputs[0]).powi(i32::read(inputs[1])))],
            _ => return None,
        },
        Intrinsic::Powf => float_u1!(powf),
        Intrinsic::Exp => float_u0!(exp),
        Intrinsic::Exp2 => float_u0!(exp2),
        Intrinsic::ExpM1 => float_u0!(exp_m1),
        Intrinsic::Ln => float_u0!(ln),
        Intrinsic::Log2 => float_u0!(log2),
        Intrinsic::Log10 => float_u0!(log10),
        Intrinsic::Ln1p => float_u0!(ln_1p),
        Intrinsic::Sin => float_u0!(sin),
        Intrinsic::Cos => float_u0!(cos),
        Intrinsic::Tan => float_u0!(tan),
        Intrinsic::Asin => float_u0!(asin),
        Intrinsic::Acos => float_u0!(acos),
        Intrinsic::Atan => float_u0!(atan),
        Intrinsic::Atan2 => float_u1!(atan2),
        Intrinsic::SinCos => float_pair_match!(sin_cos),
        Intrinsic::Sinh => float_u0!(sinh),
        Intrinsic::Cosh => float_u0!(cosh),
        Intrinsic::Tanh => float_u0!(tanh),
        Intrinsic::Asinh => float_u0!(asinh),
        Intrinsic::Acosh => float_u0!(acosh),
        Intrinsic::Atanh => float_u0!(atanh),
        Intrinsic::ToRadians => float_u0!(to_radians),
        Intrinsic::ToDegrees => float_u0!(to_degrees),
        Intrinsic::MulAdd => match kind {
            ScalarKind::F32 => vec![wr(
                f32::read(inputs[0]).mul_add(f32::read(inputs[1]), f32::read(inputs[2]))
            )],
            ScalarKind::F64 => vec![wr(
                f64::read(inputs[0]).mul_add(f64::read(inputs[1]), f64::read(inputs[2]))
            )],
            _ => return None,
        },
        Intrinsic::Hypot => float_u1!(hypot),
        Intrinsic::Mix => float_u2!(mix),
        Intrinsic::Step => float_u1!(step),
        Intrinsic::Smoothstep => float_u2!(smoothstep),
        Intrinsic::Saturate => float_u0!(saturate),

        // Not scalar intrinsics.
        _ => return None,
    })
}
